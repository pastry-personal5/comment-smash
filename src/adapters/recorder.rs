//! Writes recordings on a thread of its own, so that a slow disk never holds back a session.

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::os::unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use jiff::{Unit, Zoned};
use tokio::sync::watch;

use super::pcm;
use super::recordings::{AUDIO, CAPTIONS, METADATA, Metadata, write_captions, write_metadata};
use crate::app::recordings::{About, Index, Recorder, Recording, Row, Step, Trouble};
use crate::domain::audio::{Audio, Interval, SAMPLE_RATE};
use crate::domain::recording::{Line, folder_name, lines};

/// A crash loses at most this much.
const SAVE_EVERY: Duration = Duration::from_secs(10);
/// Samples that can wait to be written. This is a minute, or about 2 MB.
const MOST_WAITING: u64 = 60 * SAMPLE_RATE;
/// How long quitting waits for the files.
const QUIT_AFTER: Duration = Duration::from_secs(5);

enum Work {
    Step(Step),
    /// Finishes every recording, and then answers.
    Finish(mpsc::Sender<()>),
}

/// What the session's side and the thread both know.
struct Shared {
    /// Samples passed on and not written yet.
    waiting: AtomicU64,
    /// The number of the newest recording that failed. They count from 1.
    failed: AtomicU64,
    state: watch::Sender<Recording>,
}

pub struct FileRecorder {
    shared: Arc<Shared>,
    /// Recordings begun so far.
    begun: AtomicU64,
    work: mpsc::Sender<Work>,
}

impl FileRecorder {
    /// Keeps each recording in a folder of its own in `root`.
    pub fn new(root: PathBuf, index: Arc<dyn Index>) -> Self {
        let shared = Arc::new(Shared {
            waiting: AtomicU64::new(0),
            failed: AtomicU64::new(0),
            state: watch::channel(Recording::default()).0,
        });
        let (sender, work) = mpsc::channel();
        let writer = Writer {
            root,
            index,
            shared: shared.clone(),
            begun: 0,
            open: Vec::new(),
            saved: Instant::now(),
        };
        let thread = thread::Builder::new().name("recorder".into());
        if thread.spawn(move || writer.run(&work)).is_err() {
            tracing::error!("recorder not started");
        }
        Self {
            shared,
            begun: AtomicU64::new(0),
            work: sender,
        }
    }

    /// Finishes the files before the app quits.
    pub fn finish(&self) {
        let (done, finished) = mpsc::channel();
        let is_sent = self.work.send(Work::Finish(done)).is_ok();
        if is_sent && finished.recv_timeout(QUIT_AFTER).is_err() {
            tracing::error!("recording not finished in time");
        }
    }
}

impl Recorder for FileRecorder {
    fn take(&self, step: Step) -> bool {
        match &step {
            Step::Begin { .. } => {
                self.begun.fetch_add(1, Ordering::Relaxed);
            }
            Step::Audio(audio) => {
                let newest = self.begun.load(Ordering::Relaxed);
                if self.shared.failed.load(Ordering::Relaxed) == newest {
                    return false;
                }
                let samples = audio.interval().samples();
                let waiting = self.shared.waiting.fetch_add(samples, Ordering::Relaxed);
                if waiting > MOST_WAITING {
                    self.shared.waiting.fetch_sub(samples, Ordering::Relaxed);
                    tracing::error!("recording stopped, because writing is too slow");
                    self.shared
                        .state
                        .send_modify(|state| state.trouble = Some(Trouble::TooSlow));
                    return false;
                }
            }
            _ => {}
        }
        self.work.send(Work::Step(step)).is_ok()
    }

    fn state(&self) -> watch::Receiver<Recording> {
        self.shared.state.subscribe()
    }
}

/// A recording whose files can still change.
struct Open {
    session: u64,
    folder: String,
    path: PathBuf,
    about: Arc<About>,
    started: Zoned,
    audio: BufWriter<File>,
    /// The session's position of the first sample, once there is one.
    zero: Option<u64>,
    /// Captions from before the first sample belong to the recording too.
    is_first: bool,
    /// Samples written.
    written: u64,
    /// Whether the audio is over.
    has_ended: bool,
    lines: Vec<Line>,
}

impl Open {
    fn begin(root: &PathBuf, session: u64, about: Arc<About>, is_first: bool) -> io::Result<Self> {
        let started = Zoned::now();
        let started = started.round(Unit::Second).unwrap_or(started);
        let clubs = about.game.as_ref().map(|game| [&*game.home, &*game.away]);
        let name = folder_name(&started.strftime("%Y-%m-%d-%H%M").to_string(), clubs);
        let mut private = fs::DirBuilder::new();
        private.mode(0o700);
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(root)?;
        let mut folder = name.clone();
        let mut next = 2;
        while let Err(error) = private.create(root.join(&folder)) {
            if error.kind() != io::ErrorKind::AlreadyExists {
                return Err(error);
            }
            folder = format!("{name}-{next}");
            next += 1;
        }
        let path = root.join(&folder);
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path.join(AUDIO))?;
        let mut audio = BufWriter::new(file);
        audio.write_all(&pcm::header(0))?;
        Ok(Self {
            session,
            folder,
            path,
            about,
            started,
            audio,
            zero: None,
            is_first,
            written: 0,
            has_ended: false,
            lines: Vec::new(),
        })
    }

    /// Silence takes the place of audio that was missed.
    fn add(&mut self, audio: &Audio) -> io::Result<()> {
        let Audio::Frame { start, samples } = audio else {
            return Ok(());
        };
        let zero = *self.zero.get_or_insert(*start);
        let mut missed = start.saturating_sub(zero + self.written);
        self.written += missed + samples.len() as u64;
        while missed > 0 {
            let some = missed.min(SAMPLE_RATE);
            self.audio.write_all(&vec![0; some as usize * 2])?;
            missed -= some;
        }
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        self.audio.write_all(&bytes)
    }

    /// The part of the session it covers.
    fn part(&self) -> Interval {
        let zero = self.zero.unwrap_or(0);
        let start = if self.is_first { 0 } else { zero };
        let end = if self.has_ended {
            zero + self.written
        } else {
            u64::MAX
        };
        Interval::new(start, end)
    }

    fn length_ms(&self) -> u64 {
        Interval::new(0, self.written).millis()
    }

    fn save(&mut self) -> io::Result<()> {
        // Writing would bring a deleted folder back, without its audio.
        if !self.path.is_dir() {
            return Err(io::ErrorKind::NotFound.into());
        }
        self.audio.flush()?;
        // A WAV file cannot be longer. This is after 37 hours.
        let bytes = u32::try_from(self.written * 2).ok();
        let bytes = bytes.filter(|bytes| *bytes <= u32::MAX - pcm::HEADER as u32);
        let header = pcm::header(bytes.ok_or(io::ErrorKind::FileTooLarge)?);
        self.audio.get_ref().write_all_at(&header, 0)?;
        write_captions(&self.path.join(CAPTIONS), &self.lines)?;
        let metadata = Metadata::new(self.started.clone(), self.length_ms(), &self.about);
        write_metadata(&self.path.join(METADATA), &metadata)
    }

    fn row(&self) -> Row {
        let game = self.about.game.as_ref();
        Row {
            folder: self.folder.clone(),
            started: self.started.clone(),
            clubs: game.map(|game| [game.home.clone(), game.away.clone()]),
            length_ms: self.has_ended.then(|| self.length_ms()),
        }
    }
}

struct Writer {
    root: PathBuf,
    index: Arc<dyn Index>,
    shared: Arc<Shared>,
    begun: u64,
    /// Only the last one can still get audio.
    open: Vec<Open>,
    saved: Instant,
}

impl Writer {
    fn run(mut self, work: &mpsc::Receiver<Work>) {
        loop {
            match work.recv_timeout(SAVE_EVERY) {
                Ok(Work::Step(step)) => self.take(step),
                Ok(Work::Finish(done)) => {
                    self.end();
                    self.save();
                    let _ = done.send(());
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    self.end();
                    self.save();
                    return;
                }
            }
            if self.saved.elapsed() >= SAVE_EVERY {
                self.save();
            }
        }
    }

    fn take(&mut self, step: Step) {
        match step {
            Step::Begin {
                session,
                about,
                is_first,
            } => {
                self.begun += 1;
                match Open::begin(&self.root, session, about, is_first) {
                    Ok(open) => {
                        tracing::info!(session_id = session, "recording began");
                        self.index(&open);
                        self.open.push(open);
                        self.shared.state.send_modify(|state| state.trouble = None);
                        // So that even a crash right away leaves files that can be read.
                        self.save();
                    }
                    Err(error) => self.fail(&error),
                }
            }
            Step::About(about) => {
                if let Some(open) = self.recording() {
                    open.about = about;
                }
            }
            Step::Audio(audio) => {
                let samples = audio.interval().samples();
                let added = self.recording().map_or(Ok(()), |open| open.add(&audio));
                self.shared.waiting.fetch_sub(samples, Ordering::Relaxed);
                if let Err(error) = added {
                    self.fail(&error);
                }
            }
            Step::End => {
                self.end();
                self.save();
            }
            Step::Captions { session, snapshot } => {
                let open = self.open.iter_mut();
                for open in open.filter(|open| open.session == session) {
                    open.lines = lines(&snapshot, open.part(), open.zero.unwrap_or(0));
                }
            }
            Step::Close { session } => {
                self.end();
                self.save();
                self.open.retain(|open| open.session != session);
            }
        }
        self.publish();
    }

    /// The one that gets audio.
    fn recording(&mut self) -> Option<&mut Open> {
        self.open.last_mut().filter(|open| !open.has_ended)
    }

    fn end(&mut self) {
        let Some(open) = self.recording() else {
            return;
        };
        open.has_ended = true;
        // Until now, its end was open.
        let end = Interval::new(0, open.written).millis();
        open.lines.retain(|line| line.start_ms < end);
        tracing::info!(length_ms = end, "recording ended");
        if let Some(open) = self.open.last() {
            self.index(open);
        }
    }

    fn index(&self, open: &Open) {
        // The list finds the folder without it.
        if let Err(error) = self.index.put(&open.row()) {
            tracing::warn!(kind = ?error.kind(), "recording not in the index");
        }
    }

    fn save(&mut self) {
        self.saved = Instant::now();
        let mut saved: Vec<_> = self.open.iter_mut().map(Open::save).collect();
        let newest = saved.pop();
        // An earlier one must not stop the one in progress.
        for error in saved.into_iter().filter_map(Result::err) {
            tracing::warn!(kind = ?error.kind(), "earlier recording not saved");
        }
        if let Some(Err(error)) = newest {
            self.fail(&error);
        }
    }

    /// Stops the recording in progress. What was written stays.
    fn fail(&mut self, error: &io::Error) {
        tracing::error!(kind = ?error.kind(), "recording failed");
        self.shared.failed.store(self.begun, Ordering::Relaxed);
        self.end();
        let trouble = match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Trouble::DiskFull,
            _ => Trouble::NotWritten,
        };
        self.shared
            .state
            .send_modify(|state| state.trouble = Some(trouble));
        self.publish();
    }

    /// Tells the UI, if something changed.
    fn publish(&mut self) {
        let folder = self.recording().map(|open| open.folder.clone());
        let open: Vec<_> = self.open.iter().map(|open| open.folder.clone()).collect();
        self.shared.state.send_if_modified(|state| {
            let is_new = (&state.folder, &state.open) != (&folder, &open);
            (state.folder, state.open) = (folder, open);
            is_new
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::guardian::tests::Log;
    use crate::adapters::recordings::tests::{Folder, Rows};
    use crate::adapters::recordings::{read_captions, read_metadata};
    use crate::app::recordings::{Game, tests::about};
    use crate::domain::captions::Caption;
    use crate::domain::names::Corrected;
    use crate::domain::session::{AudioSource, Snapshot, State, Translation, Translations};
    use std::os::unix::fs::PermissionsExt;

    fn begin(session: u64, is_first: bool, home: &str) -> Step {
        let mut about = about();
        about.game = Some(Game {
            home: home.into(),
            away: "Liverpool".into(),
            sheet: None,
        });
        Step::Begin {
            session,
            about: Arc::new(about),
            is_first,
        }
    }

    fn audio(start: u64, samples: Vec<i16>) -> Step {
        Step::Audio(Audio::Frame { start, samples })
    }

    fn captions(starts: &[u64], korean: Option<&str>) -> Step {
        let caption = |start: &u64| Caption {
            start: *start,
            text: format!("at {start}").into(),
            confirmed: true,
            gap_before: None,
        };
        let translated = korean.map_or(Translation::Waiting, |text| {
            Translation::Korean(Corrected {
                text: text.into(),
                names: [].into(),
            })
        });
        let snapshot = Snapshot {
            session: 1,
            state: State::Listening,
            source: AudioSource::SystemAudio,
            captions: starts.iter().map(caption).collect(),
            tail: None,
            checks: None,
            translations: Some(Translations {
                list: vec![translated; starts.len()],
                model_missing: false,
            }),
        };
        Step::Captions {
            session: 1,
            snapshot,
        }
    }

    fn samples(path: &std::path::Path) -> Vec<i16> {
        let wav = fs::read(path.join(AUDIO)).unwrap();
        let data: Vec<i16> = wav[pcm::HEADER..]
            .chunks(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        assert_eq!(wav, pcm::wav(&data), "the header fits");
        data
    }

    fn starts(path: &std::path::Path) -> Vec<(u64, String)> {
        let lines = read_captions(&path.join(CAPTIONS)).unwrap();
        let lines = lines.into_iter();
        lines.map(|line| (line.start_ms, line.english)).collect()
    }

    #[test]
    fn two_recordings_of_a_session_keep_their_own_audio_and_captions() {
        let root = Folder::new("recorder");
        let rows = Arc::new(Rows::default());
        let recorder = FileRecorder::new(root.0.clone(), rows.clone());
        // The sound began 32,000 samples after the session, and a part of it was missed.
        assert!(recorder.take(begin(1, true, "Hull City")));
        recorder.take(audio(32_000, vec![1; 1600]));
        recorder.take(Step::Audio(Audio::Gap(Interval::new(33_600, 33_610))));
        recorder.take(audio(33_610, vec![2; 1590]));
        recorder.take(Step::End);
        recorder.take(begin(1, false, "Hull City"));
        recorder.take(audio(48_000, vec![3; 1600]));
        // A first word can be placed a little too early.
        let all = [31_000, 33_600, 40_000, 47_000, 48_160];
        recorder.take(captions(&all, None));
        // The translations arrive after the first recording is over.
        recorder.take(captions(&all, Some("골")));
        recorder.take(Step::Close { session: 1 });
        recorder.finish();

        let list = rows.0.lock().unwrap().clone();
        let [first, second] = &list[..] else {
            panic!("{list:?}");
        };
        assert_eq!(second.folder, format!("{}-2", first.folder));
        assert_eq!((first.length_ms, second.length_ms), (Some(200), Some(100)));
        let [first, second] = [first, second].map(|row| root.0.join(&row.folder));
        let expected = [vec![1; 1600], vec![0; 10], vec![2; 1590]].concat();
        assert_eq!(samples(&first), expected);
        assert_eq!(samples(&second), [3; 1600]);
        let line = |ms, at: &str| (ms, format!("at {at}"));
        assert_eq!(starts(&first), [line(0, "31000"), line(100, "33600")]);
        assert_eq!(starts(&second), [line(10, "48160")]);
        for path in [&first, &second] {
            let lines = read_captions(&path.join(CAPTIONS)).unwrap();
            assert!(
                lines
                    .iter()
                    .all(|line| line.korean.as_deref() == Some("골"))
            );
            let mode = |path: &std::path::Path| {
                let mode = fs::metadata(path).unwrap().permissions().mode();
                mode & 0o777
            };
            assert_eq!(mode(path), 0o700);
            for file in [AUDIO, CAPTIONS, METADATA] {
                assert_eq!(mode(&path.join(file)), 0o600);
            }
        }
        let metadata = read_metadata(&first.join(METADATA)).unwrap();
        assert_eq!(metadata.length_ms, 200);
        assert_eq!(metadata.session.game.unwrap().home, "Hull City");
        assert_eq!(*recorder.state().borrow(), Recording::default());
    }

    #[test]
    fn logs_hold_no_folder_match_or_caption() {
        use tracing_subscriber::prelude::*;
        let root = Folder::new("recorder-logs");
        let log = Log::default();
        let output = log.clone();
        let layer = tracing_subscriber::fmt::layer().with_writer(move || output.clone());
        // With only one subscriber, another test that reaches a log call first turns it off for all.
        let _second = tracing::Dispatch::new(tracing_subscriber::registry());
        let _logging = tracing::subscriber::set_default(tracing_subscriber::registry().with(layer));
        // On this thread, because a logger of a test belongs to its thread.
        let mut writer = Writer {
            root: root.0.clone(),
            index: Arc::new(Rows::default()),
            shared: Arc::new(Shared {
                waiting: AtomicU64::new(0),
                failed: AtomicU64::new(0),
                state: watch::channel(Recording::default()).0,
            }),
            begun: 0,
            open: Vec::new(),
            saved: Instant::now(),
        };
        writer.take(begin(1, true, "Hull City"));
        writer.take(audio(0, vec![1; 1600]));
        writer.take(captions(&[0], Some("골")));
        // The next save has no folder to write to.
        fs::remove_dir_all(&root.0).unwrap();
        fs::write(&root.0, "").unwrap();
        writer.take(Step::End);
        fs::remove_file(&root.0).unwrap();
        let log = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
        for expected in ["recording began", "recording ended", "recording failed"] {
            assert!(log.contains(expected), "{log}");
        }
        for hidden in ["ull", "iverpool", "at 0", "골", "recorder-logs", "-vs-"] {
            assert!(!log.contains(hidden), "{hidden}: {log}");
        }
    }

    #[test]
    fn quitting_finishes_the_files() {
        let root = Folder::new("recorder-quit");
        let rows = Arc::new(Rows::default());
        let recorder = FileRecorder::new(root.0.clone(), rows.clone());
        recorder.take(begin(1, true, "../Hull"));
        recorder.take(audio(0, vec![5; 3200]));
        recorder.take(captions(&[0, 1600], None));
        recorder.finish();
        recorder.finish();
        let row = rows.0.lock().unwrap()[0].clone();
        assert_eq!(row.length_ms, Some(200));
        let path = root.0.join(&row.folder);
        assert!(row.folder.ends_with("-hull-vs-liverpool"));
        assert_eq!(samples(&path), [5; 3200]);
        assert_eq!(starts(&path).len(), 2);
    }

    #[test]
    fn a_failed_recording_says_so_and_another_can_begin() {
        let root = Folder::new("recorder-fails");
        let place = root.0.join("recordings");
        fs::write(&place, "a file is in the way").unwrap();
        let recorder = FileRecorder::new(place.clone(), Arc::new(Rows::default()));
        recorder.take(begin(1, true, "Hull City"));
        recorder.finish();
        assert_eq!(recorder.state().borrow().trouble, Some(Trouble::NotWritten));
        assert!(!recorder.take(audio(0, vec![1; 10])));
        fs::remove_file(&place).unwrap();
        recorder.take(Step::End);
        recorder.take(begin(1, false, "Hull City"));
        assert!(recorder.take(audio(10, vec![1; 10])));
        recorder.finish();
        assert_eq!(recorder.state().borrow().trouble, None);
    }

    #[test]
    fn a_removed_recording_stays_away_and_does_not_stop_the_next_one() {
        let root = Folder::new("recorder-removed");
        let recorder = FileRecorder::new(root.0.clone(), Arc::new(Rows::default()));
        let only = || {
            let folders: Vec<_> = fs::read_dir(&root.0).unwrap().collect();
            assert_eq!(folders.len(), 1);
            folders[0].as_ref().unwrap().path()
        };
        recorder.take(begin(1, true, "Hull City"));
        recorder.take(audio(0, vec![1; 1600]));
        recorder.take(Step::End);
        recorder.finish();
        fs::remove_dir_all(only()).unwrap();
        recorder.take(begin(1, false, "Everton"));
        recorder.take(audio(1600, vec![2; 1600]));
        recorder.finish();
        assert_eq!(recorder.state().borrow().trouble, None);
        assert_eq!(samples(&only()), [2; 1600]);
        // The one in progress says so.
        recorder.take(begin(1, false, "Arsenal"));
        let is_arsenal = |folder: &String| folder.contains("arsenal");
        while !recorder
            .state()
            .borrow()
            .folder
            .as_ref()
            .is_some_and(is_arsenal)
        {
            thread::yield_now();
        }
        fs::remove_dir_all(&root.0).unwrap();
        recorder.finish();
        assert_eq!(recorder.state().borrow().trouble, Some(Trouble::NotWritten));
        assert!(!root.0.exists());
    }

    #[test]
    fn a_slow_disk_ends_the_recording_but_never_waits() {
        /// The first row takes until the test allows it.
        struct Slow(std::sync::Mutex<mpsc::Receiver<()>>);
        impl Index for Slow {
            fn rows(&self) -> io::Result<Vec<Row>> {
                Ok(Vec::new())
            }
            fn put(&self, _: &Row) -> io::Result<()> {
                let _ = self.0.lock().unwrap().recv();
                Ok(())
            }
            fn remove(&self, _: &str) -> io::Result<()> {
                Ok(())
            }
        }
        let root = Folder::new("recorder-slow");
        let (go, wait) = mpsc::channel();
        let recorder = FileRecorder::new(root.0.clone(), Arc::new(Slow(wait.into())));
        recorder.take(begin(1, true, "Hull City"));
        let second = |at: u64| audio(at * SAMPLE_RATE, vec![1; SAMPLE_RATE as usize]);
        let taken = (0..100).take_while(|at| recorder.take(second(*at))).count();
        assert!((60..=62).contains(&taken), "{taken}");
        assert_eq!(recorder.state().borrow().trouble, Some(Trouble::TooSlow));
        recorder.take(Step::End);
        drop(go);
        recorder.finish();
        let folder = fs::read_dir(&root.0).unwrap().next().unwrap().unwrap();
        assert_eq!(samples(&folder.path()).len(), taken * SAMPLE_RATE as usize);
    }
}
