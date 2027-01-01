//! Recording sessions, and what the viewer can do with the recordings.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use jiff::Zoned;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use tokio::time::Instant;

use super::settings::{KoreanMode, Transcription, Translation};
use crate::domain::audio::Audio;
use crate::domain::corrections::Entries;
use crate::domain::recording::Line;
use crate::domain::roster::ClubRoster;
use crate::domain::session::{AudioSource, Snapshot};

/// How often the recorder gets the captions. It writes them less often.
const CAPTIONS_EVERY: Duration = Duration::from_secs(1);

/// What a session works with. Never holds keys, Guardian posts or Match info.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct About {
    pub app_version: String,
    /// `None` without a match.
    pub game: Option<Game>,
    pub audio_source: AudioSource,
    /// Whether the audio came from a file, with `--replay`.
    pub is_replay: bool,
    pub transcription: Transcription,
    /// The model, if names were checked.
    pub name_checking: Option<String>,
    pub translation: Option<Translating>,
    /// The full squads, if they were loaded. Never the matchday lineups, which are Match info.
    pub squads: Option<[ClubRoster; 2]>,
    /// The viewer's entries of both teams.
    pub auto_correction: BTreeMap<String, Entries>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub home: String,
    pub away: String,
    /// The name of the match sheet, if the clubs came from one.
    pub sheet: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Translating {
    pub model: String,
    pub mode: KoreanMode,
    pub settings: Translation,
}

/// What happens in a session, for the recorder. Only the newest recording gets audio.
#[derive(Debug)]
pub enum Step {
    /// The next audio is the first of a new recording. `is_first` is whether the session had no
    /// audio before it.
    Begin {
        session: u64,
        about: Arc<About>,
        is_first: bool,
    },
    /// Squads arrived, for example.
    About(Arc<About>),
    Audio(Audio),
    /// The audio of the recording is over. Its captions can still change.
    End,
    Captions {
        session: u64,
        snapshot: Snapshot,
    },
    /// The session is over, and so are its recordings.
    Close {
        session: u64,
    },
}

pub trait Recorder: Send + Sync {
    /// Passes a step on without waiting. `false` if it was audio that cannot be recorded, because
    /// the recording failed or writing fell too far behind.
    fn take(&self, step: Step) -> bool;

    /// What the recorder does now.
    fn state(&self) -> watch::Receiver<Recording>;
}

/// Why a recording stopped early.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    DiskFull,
    NotWritten,
    TooSlow,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recording {
    /// The folder that gets audio now.
    pub folder: Option<String>,
    /// The folders that can still change.
    pub open: Vec<String>,
    /// Why the newest recording stopped early.
    pub trouble: Option<Trouble>,
}

/// The switch: what to record with while it is on.
pub type Switch = Option<Arc<About>>;

/// Follows the switch during one session and passes on what belongs to its recordings.
pub struct Tape {
    recorder: Arc<dyn Recorder>,
    switch: watch::Receiver<Switch>,
    session: u64,
    /// What the recording in progress was told.
    about: Switch,
    /// Whether this session made a recording.
    has_recorded: bool,
    has_heard: bool,
    /// The recording failed, so nothing is recorded until the switch was off.
    has_failed: bool,
    captions_sent: Option<Instant>,
}

impl Tape {
    pub fn new(recorder: Arc<dyn Recorder>, switch: watch::Receiver<Switch>, session: u64) -> Self {
        Self {
            recorder,
            switch,
            session,
            about: None,
            has_recorded: false,
            has_heard: false,
            has_failed: false,
            captions_sent: None,
        }
    }

    pub fn audio(&mut self, audio: &Audio) {
        let session = self.session;
        let wanted = self.switch.borrow_and_update().clone();
        // A gap is no audio to begin with.
        let begins = self.about.is_none() && matches!(audio, Audio::Frame { .. });
        match wanted {
            None => {
                self.has_failed = false;
                if self.about.take().is_some() {
                    self.recorder.take(Step::End);
                }
            }
            Some(_) if self.has_failed => {}
            Some(about) if begins => {
                self.recorder.take(Step::Begin {
                    session,
                    about: about.clone(),
                    is_first: !self.has_heard,
                });
                self.has_recorded = true;
                self.about = Some(about);
            }
            Some(about) => {
                if let Some(known) = &mut self.about
                    && !Arc::ptr_eq(known, &about)
                {
                    *known = about.clone();
                    self.recorder.take(Step::About(about));
                }
            }
        }
        self.has_heard = true;
        if self.about.is_some() {
            let audio = audio.clone();
            if !self.recorder.take(Step::Audio(audio)) {
                self.has_failed = true;
                self.about = None;
                self.recorder.take(Step::End);
            }
        }
    }

    /// Passes the captions on from time to time.
    pub fn captions(&mut self, snapshot: &Snapshot) {
        let is_soon = |sent: Instant| sent.elapsed() < CAPTIONS_EVERY;
        if self.has_recorded && !self.captions_sent.is_some_and(is_soon) {
            self.captions_sent = Some(Instant::now());
            self.send_captions(snapshot);
        }
    }

    /// Call it with the last captions.
    pub fn finish(&mut self, snapshot: &Snapshot) {
        if self.has_recorded {
            self.send_captions(snapshot);
            let session = self.session;
            self.recorder.take(Step::Close { session });
        }
    }

    fn send_captions(&self, snapshot: &Snapshot) {
        self.recorder.take(Step::Captions {
            session: self.session,
            snapshot: snapshot.clone(),
        });
    }
}

/// A line of the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub folder: String,
    pub started: Zoned,
    /// Home and away.
    pub clubs: Option<[String; 2]>,
    /// `None` until the recording is finished.
    pub length_ms: Option<u64>,
}

/// Keeps the list of recordings, also of those whose files are gone.
pub trait Index: Send + Sync {
    fn rows(&self) -> io::Result<Vec<Row>>;

    /// Adds a row, or replaces the one of the same folder.
    fn put(&self, row: &Row) -> io::Result<()>;

    fn remove(&self, folder: &str) -> io::Result<()>;
}

/// A recording in the list, with what is on the disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub row: Row,
    /// Of all its files.
    pub bytes: u64,
    pub has_folder: bool,
    pub has_audio: bool,
}

/// What the files of a recording say.
#[derive(Debug, Clone, PartialEq)]
pub struct Contents {
    /// `None` if the file is missing or unreadable.
    pub about: Option<About>,
    pub lines: Option<Vec<Line>>,
}

/// The recordings on the disk. Every call can take a while.
pub trait Library: Send + Sync {
    /// The newest first. Also adds folders to the index that it does not hold.
    fn list(&self) -> Vec<Entry>;

    fn read(&self, folder: &str) -> Contents;

    fn audio(&self, folder: &str) -> Option<PathBuf>;

    fn show(&self, folder: &str);

    /// Moves the folder to the Trash, if it is there, and removes it from the index.
    fn delete(&self, folder: &str) -> io::Result<()>;
}

/// Plays one file at a time. Call it on the main thread.
pub trait Player {
    /// Opens a file at its start, and returns its length, or `None` if it cannot be played.
    fn open(&self, path: &Path) -> Option<Duration>;

    fn play(&self) -> bool;

    fn pause(&self);

    fn seek(&self, to: Duration);

    fn position(&self) -> Duration;

    /// `false` also at the end of the file.
    fn is_playing(&self) -> bool;

    fn close(&self);
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::domain::audio::Interval;
    use crate::domain::session::State;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    pub fn about() -> About {
        About {
            app_version: "0".into(),
            game: None,
            audio_source: AudioSource::SystemAudio,
            is_replay: false,
            transcription: Transcription::default(),
            name_checking: None,
            translation: None,
            squads: None,
            auto_correction: BTreeMap::new(),
        }
    }

    /// Notes the steps in short.
    #[derive(Default)]
    pub struct Notes {
        pub steps: Mutex<Vec<String>>,
        pub refuses: AtomicBool,
    }

    impl Recorder for Notes {
        fn take(&self, step: Step) -> bool {
            let is_audio = matches!(step, Step::Audio(_));
            let note = match step {
                Step::Begin { is_first, .. } => format!("begin {is_first}"),
                Step::About(_) => "about".into(),
                Step::Audio(audio) => format!("audio {}", audio.interval().start),
                Step::End => "end".into(),
                Step::Captions { snapshot, .. } => format!("captions {}", snapshot.captions.len()),
                Step::Close { .. } => "close".into(),
            };
            self.steps.lock().unwrap().push(note);
            !(is_audio && self.refuses.load(Ordering::Relaxed))
        }

        fn state(&self) -> watch::Receiver<Recording> {
            watch::channel(Recording::default()).1
        }
    }

    fn frame(start: u64) -> Audio {
        Audio::Frame {
            start,
            samples: vec![0; 10],
        }
    }

    fn snapshot() -> Snapshot {
        Snapshot {
            session: 1,
            state: State::Listening,
            source: AudioSource::SystemAudio,
            captions: Vec::new(),
            tail: None,
            checks: None,
            translations: None,
        }
    }

    fn tape(on: bool) -> (Arc<Notes>, watch::Sender<Switch>, Tape) {
        let notes = Arc::new(Notes::default());
        let (switch, receiver) = watch::channel(on.then(|| Arc::new(about())));
        let tape = Tape::new(notes.clone(), receiver, 1);
        (notes, switch, tape)
    }

    #[tokio::test]
    async fn each_time_the_switch_goes_on_a_recording_begins() {
        let (notes, switch, mut tape) = tape(false);
        tape.audio(&frame(0));
        tape.captions(&snapshot());
        switch.send_replace(Some(Arc::new(about())));
        tape.audio(&Audio::Gap(Interval::new(10, 20)));
        tape.audio(&frame(20));
        switch.send_replace(Some(Arc::new(about())));
        tape.audio(&frame(30));
        switch.send_replace(None);
        tape.audio(&frame(40));
        tape.captions(&snapshot());
        switch.send_replace(Some(Arc::new(about())));
        tape.audio(&frame(50));
        tape.finish(&snapshot());
        let expected = [
            "begin false",
            "audio 20",
            "about",
            "audio 30",
            "end",
            "captions 0",
            "begin false",
            "audio 50",
            "captions 0",
            "close",
        ];
        assert_eq!(*notes.steps.lock().unwrap(), expected);
    }

    #[tokio::test]
    async fn after_a_failure_only_the_switch_begins_another() {
        let (notes, switch, mut tape) = tape(true);
        tape.audio(&frame(0));
        notes.refuses.store(true, Ordering::Relaxed);
        tape.audio(&frame(10));
        notes.refuses.store(false, Ordering::Relaxed);
        tape.audio(&frame(20));
        switch.send_replace(None);
        tape.audio(&frame(30));
        switch.send_replace(Some(Arc::new(about())));
        tape.audio(&frame(40));
        let expected = [
            "begin true",
            "audio 0",
            "audio 10",
            "end",
            "begin false",
            "audio 40",
        ];
        assert_eq!(*notes.steps.lock().unwrap(), expected);
    }

    #[tokio::test]
    async fn a_session_without_a_recording_tells_the_recorder_nothing() {
        let (notes, _switch, mut tape) = tape(false);
        tape.audio(&frame(0));
        tape.captions(&snapshot());
        tape.finish(&snapshot());
        assert!(notes.steps.lock().unwrap().is_empty());
    }
}
