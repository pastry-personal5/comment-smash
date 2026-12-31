//! Writes traces and logs to hourly files in `~/Library/Logs/Comment Smash/` for about one day.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};
use std::{env, fs, thread};

use tracing::level_filters::LevelFilter;
use tracing_appender::non_blocking::{ErrorCounter, NonBlocking, NonBlockingBuilder, WorkerGuard};
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::fmt::{MakeWriter, format::FmtSpan};
use tracing_subscriber::{Layer, layer::SubscriberExt};

const PREFIX: &str = "comment-smash";
const SUFFIX: &str = "jsonl";
const QUEUE: usize = 8_192;
const KEEP: Duration = Duration::from_secs(24 * 60 * 60);
const CLEAN_EVERY: Duration = Duration::from_secs(60 * 60);

static OPEN: Mutex<Option<(WorkerGuard, ErrorCounter)>> = Mutex::new(None);

/// `None` without a home folder.
pub fn folder() -> Option<PathBuf> {
    Some(env::home_dir()?.join("Library/Logs/Comment Smash"))
}

/// Starts logging. If it cannot, says so once and the app runs without log files.
///
/// `debug` adds per-window detail.
pub fn start(debug: bool) {
    let opened = folder()
        .ok_or(io::Error::from(io::ErrorKind::NotFound))
        .and_then(|folder| Ok((open(&folder)?, folder)));
    let (file, folder) = match opened {
        Ok(opened) => opened,
        Err(error) => {
            eprintln!("Running without log files: {}", error.kind());
            return;
        }
    };
    let (writer, guard) = queue(file);
    if let Ok(mut open) = OPEN.lock() {
        *open = Some((guard, writer.error_counter()));
    }
    // Only fails if logging has already started.
    let _ = tracing::subscriber::set_global_default(subscriber(writer, debug));
    clean_up_hourly(folder);
}

/// Records the quit and writes everything still queued. Only the first call does anything.
pub fn finish() {
    let open = OPEN.lock().ok().and_then(|mut open| open.take());
    if let Some((guard, dropped)) = open {
        let dropped_records = dropped.dropped_lines();
        if dropped_records > 0 {
            tracing::warn!(dropped_records, "log queue was full");
        }
        tracing::info!("quit");
        drop(guard);
    }
}

fn open(folder: &Path) -> io::Result<RollingFileAppender> {
    fs::create_dir_all(folder)?;
    RollingFileAppender::builder()
        .rotation(Rotation::HOURLY)
        .filename_prefix(PREFIX)
        .filename_suffix(SUFFIX)
        .build(folder)
        .map_err(io::Error::other)
}

/// A full queue drops new records instead of making the app wait.
fn queue(writer: impl Write + Send + 'static) -> (NonBlocking, WorkerGuard) {
    NonBlockingBuilder::default()
        .buffered_lines_limit(QUEUE)
        .lossy(true)
        .thread_name("log writer")
        .finish(writer)
}

/// Other libraries are left out, because their messages can hold text that must not be logged.
fn subscriber<W>(writer: W, debug: bool) -> impl tracing::Subscriber + Send + Sync
where
    W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    let level = if debug {
        LevelFilter::DEBUG
    } else {
        LevelFilter::INFO
    };
    let ours = Targets::new().with_target(env!("CARGO_CRATE_NAME"), level);
    tracing_subscriber::registry().with(
        tracing_subscriber::fmt::layer()
            .json()
            .flatten_event(true)
            // The list of open spans leaves out a span that is closing, so keep the current one too.
            .with_current_span(true)
            .with_span_events(FmtSpan::CLOSE)
            .with_writer(writer)
            .with_filter(ours),
    )
}

fn clean_up_hourly(folder: PathBuf) {
    let cleaner = thread::Builder::new().name("log cleanup".into());
    let started = cleaner.spawn(move || {
        loop {
            if let Err(error) = remove_expired(&folder, SystemTime::now()) {
                tracing::warn!(kind = ?error.kind(), "old logs not removed");
            }
            thread::sleep(CLEAN_EVERY);
        }
    });
    if let Err(error) = started {
        tracing::warn!(kind = ?error.kind(), "old logs will not be removed");
    }
}

/// Deletes the app's own log files last written more than a day before `now`.
fn remove_expired(folder: &Path, now: SystemTime) -> io::Result<()> {
    let mut result = Ok(());
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if !entry.file_name().to_str().is_some_and(is_log_name) {
            continue;
        }
        // This describes a link itself, not the file it points to.
        let details = entry.metadata()?;
        let expired = now
            .duration_since(details.modified()?)
            .is_ok_and(|age| age > KEEP);
        if details.is_file() && expired {
            result = result.and(fs::remove_file(entry.path()));
        }
    }
    result
}

/// Matches `comment-smash.2026-12-31-05.jsonl`.
fn is_log_name(name: &str) -> bool {
    name.strip_prefix(PREFIX)
        .and_then(|rest| rest.strip_suffix(SUFFIX))
        .is_some_and(|hour| {
            let shape = ".0000-00-00-00.";
            hour.len() == shape.len()
                && hour.bytes().zip(shape.bytes()).all(|(byte, expected)| {
                    byte == expected || (expected == b'0' && byte.is_ascii_digit())
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::settings::{Saver, Settings, SettingsStore};
    use std::sync::{Arc, mpsc};

    fn test_folder(name: &str) -> PathBuf {
        let folder = env::temp_dir().join(format!("comment-smash-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[derive(Clone, Default)]
    struct Memory(Arc<Mutex<Vec<u8>>>);

    impl Write for Memory {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn logged(work: impl FnOnce()) -> Vec<String> {
        let memory = Memory::default();
        let writer = memory.clone();
        tracing::subscriber::with_default(subscriber(move || writer.clone(), false), work);
        let bytes = memory.0.lock().unwrap().clone();
        let text = String::from_utf8(bytes).unwrap();
        text.lines().map(String::from).collect()
    }

    #[test]
    fn only_expired_log_files_are_removed() {
        let folder = test_folder("cleanup");
        let now = SystemTime::now();
        let write = |name: &str, age: Duration| {
            let file = fs::File::create(folder.join(name)).unwrap();
            file.set_modified(now - age).unwrap();
        };
        let minute = Duration::from_secs(60);
        write("comment-smash.2026-12-30-05.jsonl", KEEP + minute);
        write("comment-smash.2026-12-30-06.jsonl", KEEP - minute);
        write("comment-smash.2026-12-30-05.jsonl.bak", KEEP * 2);
        write("comment-smash.notes.jsonl", KEEP * 2);
        write("target", KEEP * 2);
        fs::create_dir(folder.join("comment-smash.2026-12-30-07.jsonl")).unwrap();
        let link = folder.join("comment-smash.2026-12-30-08.jsonl");
        std::os::unix::fs::symlink(folder.join("target"), link).unwrap();

        // The link and folder are new, so look from two days later as well.
        remove_expired(&folder, now).unwrap();
        assert!(!folder.join("comment-smash.2026-12-30-05.jsonl").exists());
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 6);
        remove_expired(&folder, now + KEEP * 2).unwrap();
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 5);
        assert!(folder.join("target").exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn records_are_json_lines_that_keep_the_session_id() {
        let lines = logged(|| {
            let _session = tracing::info_span!("session", session_id = 7).entered();
            tracing::info!(gap_ms = 1200, "gap");
            tracing::debug!("per-window detail");
        });
        assert_eq!(lines.len(), 2, "{lines:?}");
        for part in [
            r#""timestamp":"2"#,
            r#""level":"INFO""#,
            r#""target":"comment_smash::adapters::logging::tests""#,
            r#""message":"gap""#,
            r#""gap_ms":1200"#,
            r#""session_id":7"#,
        ] {
            assert!(lines[0].contains(part), "{part} in {}", lines[0]);
        }
        assert!(lines[0].contains(r#"Z","level""#), "UTC in {}", lines[0]);
        assert!(lines[1].contains(r#""message":"close""#), "{}", lines[1]);
        assert!(lines[1].contains(r#""session_id":7"#), "{}", lines[1]);
        assert!(lines[1].contains("time.busy"), "{}", lines[1]);
    }

    #[test]
    fn other_libraries_are_not_logged() {
        let lines = logged(|| tracing::error!(target: "hyper::client", "http://127.0.0.1"));
        assert_eq!(lines, [""; 0]);
    }

    #[test]
    fn a_failed_save_does_not_log_the_text_of_the_error() {
        struct Broken;
        impl SettingsStore for Broken {
            fn load(&self) -> Settings {
                Settings::default()
            }

            fn save(&self, _: &Settings) -> io::Result<()> {
                Err(io::Error::other("/Users/someone/settings.yaml"))
            }
        }
        let lines = logged(|| {
            let saver = Saver::new(Arc::new(Broken));
            saver.set(Settings::default());
            saver.flush();
        });
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains(r#""kind":"Other""#), "{}", lines[0]);
        assert!(!lines[0].contains("someone"), "{}", lines[0]);
    }

    #[test]
    fn a_folder_that_cannot_be_written_is_an_error() {
        let folder = test_folder("blocked");
        let file = folder.join("file");
        fs::write(&file, "").unwrap();
        assert!(open(&file.join("logs")).is_err());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_full_queue_drops_records_without_waiting() {
        struct Stuck(mpsc::Receiver<()>);
        impl Write for Stuck {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                let _ = self.0.recv();
                Ok(bytes.len())
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let (release, stuck) = mpsc::channel();
        let (mut writer, guard) = queue(Stuck(stuck));
        for _ in 0..QUEUE + 10 {
            writer.write_all(b"record\n").unwrap();
        }
        // The writer thread may have taken one record out of the queue.
        assert!((9..=10).contains(&writer.error_counter().dropped_lines()));
        drop(release);
        drop(guard);
    }
}
