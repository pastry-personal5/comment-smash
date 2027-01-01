//! The folders of recordings in `data/recordings`: their files, and the list of them.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use jiff::Zoned;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use super::{pcm, settings_file};
use crate::app::recordings::{About, Contents, Entry, Index, Library, Recording, Row};
use crate::domain::audio::Interval;
use crate::domain::recording::Line;

pub const AUDIO: &str = "audio.wav";
pub const CAPTIONS: &str = "captions.yaml";
pub const METADATA: &str = "metadata.yaml";

const SCHEMA_VERSION: u32 = 1;

pub fn root() -> PathBuf {
    concat!(env!("CARGO_MANIFEST_DIR"), "/data/recordings").into()
}

#[derive(Serialize, Deserialize)]
pub struct Metadata {
    schema_version: u32,
    /// When its first audio came, with the time zone of this Mac.
    pub started: Zoned,
    pub length_ms: u64,
    pub session: About,
}

impl Metadata {
    pub fn new(started: Zoned, length_ms: u64, about: &About) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            started,
            length_ms,
            session: about.clone(),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Captions<L> {
    schema_version: u32,
    captions: L,
}

fn write(path: &Path, file: &impl Serialize) -> io::Result<()> {
    let yaml = serde_saphyr::to_string(file).map_err(io::Error::other)?;
    settings_file::write(Some(path), &yaml)
}

pub fn write_metadata(path: &Path, metadata: &Metadata) -> io::Result<()> {
    write(path, metadata)
}

pub fn write_captions(path: &Path, captions: &[Line]) -> io::Result<()> {
    let file = Captions {
        schema_version: SCHEMA_VERSION,
        captions,
    };
    write(path, &file)
}

pub fn read_metadata(path: &Path) -> Option<Metadata> {
    let yaml = fs::read_to_string(path).ok()?;
    let file: Metadata = serde_saphyr::from_str(&yaml).ok()?;
    (file.schema_version == SCHEMA_VERSION).then_some(file)
}

pub fn read_captions(path: &Path) -> Option<Vec<Line>> {
    let yaml = fs::read_to_string(path).ok()?;
    let file: Captions<Vec<Line>> = serde_saphyr::from_str(&yaml).ok()?;
    (file.schema_version == SCHEMA_VERSION).then_some(file.captions)
}

pub struct Recordings {
    root: PathBuf,
    index: Arc<dyn Index>,
    /// Knows the folders that can still change.
    recorder: watch::Receiver<Recording>,
    trash: fn(&Path) -> io::Result<()>,
}

impl Recordings {
    pub fn new(root: PathBuf, index: Arc<dyn Index>, recorder: watch::Receiver<Recording>) -> Self {
        Self {
            root,
            index,
            recorder,
            trash,
        }
    }

    /// `None` unless it can only be a folder directly in the root.
    fn path(&self, folder: &str) -> Option<PathBuf> {
        let mut parts = Path::new(folder).components();
        let is_name = matches!(
            (parts.next(), parts.next()),
            (Some(Component::Normal(part)), None) if part == folder
        );
        (is_name && !folder.starts_with('.')).then(|| self.root.join(folder))
    }

    /// The real folders on the disk. A link could lead anywhere.
    fn folders(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(&self.root) else {
            return Vec::new();
        };
        let folders = entries
            .flatten()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()));
        let names = folders.filter_map(|entry| entry.file_name().into_string().ok());
        names.filter(|name| self.path(name).is_some()).collect()
    }

    fn row(&self, folder: String) -> Option<Row> {
        let metadata = read_metadata(&self.path(&folder)?.join(METADATA))?;
        Some(Row {
            folder,
            started: metadata.started,
            clubs: metadata.session.game.map(|game| [game.home, game.away]),
            length_ms: Some(metadata.length_ms),
        })
    }

    fn entry(&self, mut row: Row) -> Entry {
        let path = self.path(&row.folder);
        let files = path.and_then(|path| fs::read_dir(path).ok());
        let has_folder = files.is_some();
        let (mut bytes, mut audio) = (0, None);
        for file in files.into_iter().flatten().flatten() {
            let Ok(about) = file.metadata() else {
                continue;
            };
            bytes += about.len();
            if file.file_name() == AUDIO {
                audio = Some(about.len());
            }
        }
        if let Some(audio) = audio {
            // After a crash, the index does not know it.
            let samples = audio.saturating_sub(pcm::HEADER as u64) / 2;
            row.length_ms = Some(Interval::new(0, samples).millis());
        }
        Entry {
            row,
            bytes,
            has_folder,
            has_audio: audio.is_some(),
        }
    }
}

impl Library for Recordings {
    fn list(&self) -> Vec<Entry> {
        let mut rows = self.index.rows().unwrap_or_default();
        let known: HashSet<_> = rows.iter().map(|row| row.folder.clone()).collect();
        let unknown = self.folders().into_iter().filter(|f| !known.contains(f));
        for row in unknown.filter_map(|folder| self.row(folder)) {
            if self.index.put(&row).is_ok() {
                tracing::info!("recording added to the index");
            }
            rows.push(row);
        }
        rows.sort_by(|a, b| (&b.started, &b.folder).cmp(&(&a.started, &a.folder)));
        rows.into_iter().map(|row| self.entry(row)).collect()
    }

    fn read(&self, folder: &str) -> Contents {
        let path = self.path(folder);
        let file = |name| path.as_ref().map(|path| path.join(name));
        let metadata = file(METADATA).and_then(|path| read_metadata(&path));
        Contents {
            about: metadata.map(|metadata| metadata.session),
            lines: file(CAPTIONS).and_then(|path| read_captions(&path)),
        }
    }

    fn audio(&self, folder: &str) -> Option<PathBuf> {
        Some(self.path(folder)?.join(AUDIO))
    }

    fn show(&self, folder: &str) {
        let path = self.path(folder);
        let opened = path.and_then(|path| Command::new("/usr/bin/open").arg(path).status().ok());
        if !opened.is_some_and(|status| status.success()) {
            tracing::warn!("recording not shown");
        }
    }

    fn delete(&self, folder: &str) -> io::Result<()> {
        if self
            .recorder
            .borrow()
            .open
            .iter()
            .any(|open| open == folder)
        {
            return Err(io::ErrorKind::ResourceBusy.into());
        }
        // A row with an impossible name has no folder to delete.
        if let Some(path) = self.path(folder) {
            match fs::symlink_metadata(&path) {
                Ok(about) if about.is_dir() => (self.trash)(&path)?,
                Ok(_) => return Err(io::ErrorKind::NotADirectory.into()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        self.index.remove(folder)
    }
}

fn trash(path: &Path) -> io::Result<()> {
    let output = Command::new("/usr/bin/trash").arg(path).output()?;
    if !output.status.success() || path.exists() {
        tracing::warn!("recording not moved to the Trash");
        return Err(io::ErrorKind::Other.into());
    }
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::app::recordings::{Game, tests::about};
    use std::sync::Mutex;

    /// Deleted at the end, also when the test fails.
    pub struct Folder(pub PathBuf);

    impl Folder {
        pub fn new(name: &str) -> Self {
            let name = format!("comment-smash-{name}-{}", std::process::id());
            let folder = std::env::temp_dir().join(name);
            fs::create_dir_all(&folder).unwrap();
            Self(folder)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[derive(Default)]
    pub struct Rows(pub Mutex<Vec<Row>>);

    impl Index for Rows {
        fn rows(&self) -> io::Result<Vec<Row>> {
            Ok(self.0.lock().unwrap().clone())
        }

        fn put(&self, row: &Row) -> io::Result<()> {
            let mut rows = self.0.lock().unwrap();
            match rows.iter_mut().find(|known| known.folder == row.folder) {
                Some(known) => *known = row.clone(),
                None => rows.push(row.clone()),
            }
            Ok(())
        }

        fn remove(&self, folder: &str) -> io::Result<()> {
            self.0.lock().unwrap().retain(|row| row.folder != folder);
            Ok(())
        }
    }

    fn library(root: &Folder) -> (Arc<Rows>, watch::Sender<Recording>, Recordings) {
        let rows = Arc::new(Rows::default());
        let (state, recorder) = watch::channel(Recording::default());
        let mut library = Recordings::new(root.0.clone(), rows.clone(), recorder);
        library.trash = |path| fs::remove_dir_all(path);
        (rows, state, library)
    }

    fn put(root: &Folder, folder: &str, started: &str) {
        let path = root.0.join(folder);
        fs::create_dir(&path).unwrap();
        let mut about = about();
        about.game = Some(Game {
            home: "Real: \"Madrid\"".into(),
            away: "수원 #1".into(),
            sheet: None,
        });
        let metadata = Metadata::new(started.parse().unwrap(), 5, &about);
        write_metadata(&path.join(METADATA), &metadata).unwrap();
        fs::write(path.join(AUDIO), pcm::wav(&[0; 32_000])).unwrap();
    }

    const EARLY: &str = "2027-01-01T20:05:00+09:00[Asia/Seoul]";
    const LATE: &str = "2027-01-01T12:05:00+00:00[Europe/London]";

    #[test]
    fn folders_that_are_not_in_the_index_are_added() {
        let root = Folder::new("library");
        let (rows, _state, library) = library(&root);
        assert!(library.list().is_empty());
        put(&root, "early", EARLY);
        put(&root, "late", LATE);
        fs::create_dir(root.0.join("something else")).unwrap();
        fs::write(root.0.join("file"), "").unwrap();
        std::os::unix::fs::symlink(root.0.join("late"), root.0.join("link")).unwrap();
        let list = library.list();
        let names: Vec<_> = list.iter().map(|entry| &*entry.row.folder).collect();
        assert_eq!(names, ["late", "early"]);
        assert_eq!(list[0].row.length_ms, Some(2000), "what the file holds");
        assert_eq!(list[0].row.clubs.as_ref().unwrap()[1], "수원 #1");
        assert!(list[0].has_audio && list[0].bytes > 64_000);
        assert_eq!(rows.0.lock().unwrap().len(), 2);
    }

    #[test]
    fn a_recording_without_its_files_stays_until_it_is_deleted() {
        let root = Folder::new("library-missing");
        let (rows, _state, library) = library(&root);
        put(&root, "one", EARLY);
        library.list();
        fs::remove_file(root.0.join("one").join(AUDIO)).unwrap();
        let entry = library.list().remove(0);
        assert!(entry.has_folder && !entry.has_audio);
        fs::remove_dir_all(root.0.join("one")).unwrap();
        let entry = library.list().remove(0);
        assert!(!entry.has_folder && entry.row.length_ms == Some(5));
        assert_eq!(library.read("one").lines, None);
        library.delete("one").unwrap();
        assert!(rows.0.lock().unwrap().is_empty());
    }

    #[test]
    fn delete_never_reaches_outside_the_recordings() {
        let root = Folder::new("library-delete");
        let outside = Folder::new("library-outside");
        fs::write(outside.0.join("keep"), "").unwrap();
        let (_rows, state, library) = library(&root);
        put(&root, "one", EARLY);
        put(&root, "busy", EARLY);
        let relative = format!("../{}", outside.0.file_name().unwrap().display());
        for folder in ["", ".", "..", "one/", "./one", "one/..", &relative] {
            assert_eq!(library.path(folder), None, "{folder}");
            let _ = library.delete(folder);
        }
        assert_eq!(library.path(outside.0.to_str().unwrap()), None);
        std::os::unix::fs::symlink(&outside.0, root.0.join("link")).unwrap();
        assert!(library.delete("link").is_err());
        assert!(outside.0.join("keep").exists() && root.0.join("one").exists());
        state.send_modify(|state| state.open.push("busy".into()));
        assert!(library.delete("busy").is_err() && root.0.join("busy").exists());
        library.delete("one").unwrap();
        assert!(!root.0.join("one").exists());
    }

    #[test]
    fn a_long_match_loads_again() {
        let root = Folder::new("library-long");
        let path = root.0.join(CAPTIONS);
        let line = |index: u64| Line {
            start_ms: index * 1000,
            english: "yes: \"no\" # - 1".into(),
            corrected: Some("null".into()),
            korean: Some("골: 살라".into()),
            missed_before_ms: Some(1),
            ..Line::default()
        };
        // Far more than a match has.
        let lines: Vec<_> = (0..20_000).map(line).collect();
        write_captions(&path, &lines).unwrap();
        assert!(read_captions(&path) == Some(lines));
    }
}
