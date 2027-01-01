//! Keeps the settings, the auto-correction entries and the fetched squads in
//! `~/Library/Application Support/Comment Smash/comment-smash.sqlite3`.

use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use std::{fs, io};

use jiff::Zoned;
use rusqlite::{Connection, ErrorCode, Transaction, TransactionBehavior, params};

use super::{correction_file, roster_files, settings_file};
use crate::app::corrections::{CorrectionStore, Teams, Unreadable};
use crate::app::recordings::{Index, Row};
use crate::app::rosters::RosterStore;
use crate::app::settings::{Settings, SettingsStore};
use crate::app::storage::{Lost, SetAside};
use crate::domain::clubs::{CLUBS, Club};
use crate::domain::corrections::{Entries, Entry, List};
use crate::domain::roster::ClubRoster;

const FILE: &str = "comment-smash.sqlite3";

/// Each step brings a database from the version of its index to the next one. Only add steps,
/// because a released one has already run on someone's data.
const UPGRADES: [&str; 2] = [
    "
    CREATE TABLE settings (
        path TEXT PRIMARY KEY,
        value TEXT NOT NULL
    ) STRICT;
    CREATE TABLE corrections (
        team TEXT NOT NULL,
        list TEXT NOT NULL CHECK (list IN ('english', 'korean')),
        position INTEGER NOT NULL,
        heard TEXT NOT NULL,
        written TEXT NOT NULL,
        PRIMARY KEY (team, list, position)
    ) STRICT;
    CREATE TABLE rosters (
        club_id TEXT PRIMARY KEY,
        roster TEXT NOT NULL
    ) STRICT;
    CREATE TABLE imports (
        file TEXT PRIMARY KEY
    ) STRICT;
",
    "
    CREATE TABLE recordings (
        folder TEXT PRIMARY KEY,
        started TEXT NOT NULL,
        home TEXT,
        away TEXT,
        length_ms INTEGER
    ) STRICT;
",
];

/// Why a database cannot be used.
#[derive(Debug)]
enum Trouble {
    Damaged,
    /// Saved by a newer app.
    Newer,
    /// Locked or not permitted, for example. The file itself can be fine.
    Unavailable,
}

impl From<rusqlite::Error> for Trouble {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => Self::Damaged,
            _ => Self::Unavailable,
        }
    }
}

impl From<io::Error> for Trouble {
    fn from(_: io::Error) -> Self {
        Self::Unavailable
    }
}

/// `None` if the database cannot be used, so nothing is saved.
pub struct Database(Mutex<Option<Connection>>);

/// Also imports the YAML files of earlier versions, and returns the files that were damaged.
pub fn open() -> (Database, Vec<SetAside>) {
    match settings_file::app_folder() {
        Some(folder) => open_in(&folder),
        None => (Database(Mutex::new(None)), Vec::new()),
    }
}

fn open_in(folder: &Path) -> (Database, Vec<SetAside>) {
    let mut lost = Vec::new();
    let path = folder.join(FILE);
    let mut opened = connect(&path);
    if matches!(opened, Err(Trouble::Damaged))
        && let Ok(file) = set_aside(&path)
    {
        lost.push(SetAside {
            lost: Lost::Everything,
            file,
        });
        opened = connect(&path);
    }
    let database = match opened {
        Ok(connection) => Database(Mutex::new(Some(connection))),
        Err(trouble) => {
            tracing::error!(?trouble, "database not opened, so nothing is saved");
            return (Database(Mutex::new(None)), lost);
        }
    };
    if database.import_all(folder, &mut lost).is_err() {
        // Saving now would put newer data in the way of the next import.
        tracing::error!("earlier files not imported, so nothing is saved");
        *database.connection() = None;
    }
    (database, lost)
}

fn connect(path: &Path) -> Result<Connection, Trouble> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    // SQLite gives its journal the permissions of this file.
    fs::OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(path)?;
    let mut connection = Connection::open(path)?;
    // The UI waits for some of the saves.
    connection.busy_timeout(Duration::from_secs(1))?;
    let check: String = connection.pragma_query_value(None, "integrity_check", |row| row.get(0))?;
    if check != "ok" {
        return Err(Trouble::Damaged);
    }
    let upgrade = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = upgrade.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let steps = usize::try_from(version)
        .ok()
        .and_then(|v| UPGRADES.get(v..));
    for step in steps.ok_or(Trouble::Newer)? {
        upgrade.execute_batch(step)?;
    }
    upgrade.pragma_update(None, "user_version", UPGRADES.len() as i64)?;
    upgrade.commit()?;
    Ok(connection)
}

/// Renames a damaged file, and returns its new name.
fn set_aside(path: &Path) -> io::Result<String> {
    let text = |part: Option<&std::ffi::OsStr>| part.unwrap_or_default().display().to_string();
    let (stem, extension) = (text(path.file_stem()), text(path.extension()));
    let time = Zoned::now().strftime("%Y-%m-%d-%H%M%S");
    let name = format!("{stem}.damaged-{time}.{extension}");
    let journal = |path: &Path| PathBuf::from(format!("{}-journal", path.display()));
    let target = path.with_file_name(&name);
    // First, because SQLite would apply a journal that is left here to the next database.
    match fs::rename(journal(path), journal(&target)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    fs::rename(path, target)?;
    tracing::warn!(file = name, "damaged file set aside");
    Ok(name)
}

/// Logs the code alone, because the message can hold a path.
fn failed(error: rusqlite::Error) -> io::Error {
    tracing::warn!(code = ?error.sqlite_error_code(), "database request failed");
    io::ErrorKind::Other.into()
}

#[derive(Debug, PartialEq)]
enum Import {
    /// Also if there was nothing to import.
    Done,
    Unreadable,
}

impl Database {
    fn connection(&self) -> MutexGuard<'_, Option<Connection>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn read<T>(&self, read: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> io::Result<T> {
        let connection = self.connection();
        read(connection.as_ref().ok_or(io::ErrorKind::NotConnected)?).map_err(failed)
    }

    /// Writes everything or nothing.
    fn write(&self, write: impl FnOnce(&Transaction) -> rusqlite::Result<()>) -> io::Result<()> {
        let mut connection = self.connection();
        let connection = connection.as_mut().ok_or(io::ErrorKind::NotConnected)?;
        let save = || {
            let transaction =
                connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            write(&transaction)?;
            transaction.commit()
        };
        save().map_err(failed)
    }

    fn import_all(&self, folder: &Path, lost: &mut Vec<SetAside>) -> io::Result<()> {
        let path = folder.join("settings.yaml");
        let load = || self.settings().ok().flatten();
        if self.import(&path, settings_file::parse, put_settings, load)? == Import::Unreadable {
            lost.push(SetAside {
                lost: Lost::Settings,
                file: set_aside(&path)?,
            });
        }
        let path = folder.join("auto-correction.yaml");
        let load = || CorrectionStore::load(self).ok();
        if self.import(&path, correction_file::parse, put_teams, load)? == Import::Unreadable {
            lost.push(SetAside {
                lost: Lost::Corrections,
                file: set_aside(&path)?,
            });
        }
        let folder = folder.join("rosters");
        for club in &CLUBS {
            let path = folder.join(format!("{}.yaml", club.id));
            let found = self.import(
                &path,
                |yaml| roster_files::parse(club, yaml),
                |transaction, roster| put_roster(transaction, club, roster),
                || RosterStore::load(self, club),
            )?;
            if found == Import::Unreadable {
                // It is fetched again.
                delete(&path);
            }
        }
        // Only works if it is empty.
        let _ = fs::remove_dir(folder);
        Ok(())
    }

    /// Takes over a file of an earlier version, and deletes it once its data is safe.
    fn import<T: PartialEq>(
        &self,
        path: &Path,
        parse: impl FnOnce(&str) -> Option<T>,
        put: impl FnOnce(&Transaction, &T) -> rusqlite::Result<()>,
        load: impl FnOnce() -> Option<T>,
    ) -> io::Result<Import> {
        let yaml = match fs::read_to_string(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Import::Done),
            yaml => yaml.ok(),
        };
        let name = path.file_name().unwrap_or_default().display().to_string();
        let sql = "SELECT EXISTS (SELECT 1 FROM imports WHERE file = ?1)";
        let is_imported = self.read(|c| c.query_row(sql, [&name], |row| row.get::<_, bool>(0)))?;
        if !is_imported {
            let Some(data) = yaml.as_deref().and_then(parse) else {
                return Ok(Import::Unreadable);
            };
            self.write(|transaction| {
                put(transaction, &data)?;
                transaction.execute("INSERT INTO imports (file) VALUES (?1)", [&name])?;
                Ok(())
            })?;
            if load().as_ref() != Some(&data) {
                return Err(io::ErrorKind::InvalidData.into());
            }
            tracing::info!(file = name, "earlier file imported");
        }
        delete(path);
        Ok(Import::Done)
    }

    /// `None` if nothing was saved yet.
    fn settings(&self) -> io::Result<Option<Settings>> {
        let rows = self.read(|connection| {
            let mut rows = connection.prepare("SELECT path, value FROM settings")?;
            rows.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<_, _>>()
        })?;
        Ok(settings_file::from_rows(&rows))
    }
}

fn delete(path: &Path) {
    if let Err(error) = fs::remove_file(path) {
        tracing::warn!(kind = ?error.kind(), "earlier file not deleted");
    }
}

fn put_settings(transaction: &Transaction, settings: &Settings) -> rusqlite::Result<()> {
    transaction.execute("DELETE FROM settings", [])?;
    let mut insert = transaction.prepare("INSERT INTO settings (path, value) VALUES (?1, ?2)")?;
    for (path, value) in settings_file::to_rows(settings) {
        insert.execute([path, value])?;
    }
    Ok(())
}

fn put_teams(transaction: &Transaction, teams: &Teams) -> rusqlite::Result<()> {
    transaction.execute("DELETE FROM corrections", [])?;
    let mut insert = transaction.prepare(
        "INSERT INTO corrections (team, list, position, heard, written)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for (team, entries) in teams {
        for (list, entries) in [("english", &entries.english), ("korean", &entries.korean)] {
            for (position, entry) in entries.iter().enumerate() {
                let position = position as i64;
                insert.execute(params![team, list, position, entry.heard, entry.written])?;
            }
        }
    }
    Ok(())
}

fn put_roster(transaction: &Transaction, club: &Club, roster: &ClubRoster) -> rusqlite::Result<()> {
    let json = serde_json::to_string(roster)
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(error.into()))?;
    let sql = "INSERT OR REPLACE INTO rosters (club_id, roster) VALUES (?1, ?2)";
    transaction.execute(sql, [club.id, &json])?;
    Ok(())
}

impl SettingsStore for Database {
    fn load(&self) -> Settings {
        self.settings().ok().flatten().unwrap_or_default()
    }

    fn save(&self, settings: &Settings) -> io::Result<()> {
        self.write(|transaction| put_settings(transaction, settings))
    }
}

impl CorrectionStore for Database {
    fn load(&self) -> Result<Teams, Unreadable> {
        let sql = "SELECT team, list, heard, written FROM corrections
                   ORDER BY team, list, position";
        self.read(|connection| {
            let mut teams = Teams::new();
            let mut select = connection.prepare(sql)?;
            let mut rows = select.query([])?;
            while let Some(row) = rows.next()? {
                let list = match row.get_ref(1)?.as_str()? {
                    "english" => List::English,
                    _ => List::Korean,
                };
                let entries: &mut Entries = teams.entry(row.get(0)?).or_default();
                entries.list_mut(list).push(Entry {
                    heard: row.get(2)?,
                    written: row.get(3)?,
                });
            }
            Ok(teams)
        })
        .map_err(|_| Unreadable)
    }

    fn save(&self, teams: &Teams) -> io::Result<()> {
        self.write(|transaction| put_teams(transaction, teams))
    }
}

impl RosterStore for Database {
    fn load(&self, club: &'static Club) -> Option<ClubRoster> {
        let sql = "SELECT roster FROM rosters WHERE club_id = ?1";
        let json: Vec<String> = self
            .read(|connection| {
                let mut select = connection.prepare(sql)?;
                select.query_map([club.id], |row| row.get(0))?.collect()
            })
            .ok()?;
        let roster = serde_json::from_str(json.first()?).ok();
        let roster = roster.filter(|roster| roster_files::is_usable(club, roster));
        if roster.is_none() {
            tracing::warn!(club = club.id, "saved roster unreadable");
        }
        roster
    }

    fn save(&self, club: &'static Club, roster: &ClubRoster) -> io::Result<()> {
        self.write(|transaction| put_roster(transaction, club, roster))
    }
}

impl Index for Database {
    fn rows(&self) -> io::Result<Vec<Row>> {
        let sql = "SELECT folder, started, home, away, length_ms FROM recordings";
        self.read(|connection| {
            let mut found = Vec::new();
            let mut select = connection.prepare(sql)?;
            let mut rows = select.query([])?;
            while let Some(row) = rows.next()? {
                let started: String = row.get(1)?;
                let Ok(started) = started.parse() else {
                    tracing::warn!("saved recording unreadable");
                    continue;
                };
                let (home, away): (Option<String>, Option<String>) = (row.get(2)?, row.get(3)?);
                let length: Option<i64> = row.get(4)?;
                found.push(Row {
                    folder: row.get(0)?,
                    started,
                    clubs: home.zip(away).map(|(home, away)| [home, away]),
                    length_ms: length.and_then(|length| u64::try_from(length).ok()),
                });
            }
            Ok(found)
        })
    }

    fn put(&self, row: &Row) -> io::Result<()> {
        let sql = "INSERT OR REPLACE INTO recordings (folder, started, home, away, length_ms)
                   VALUES (?1, ?2, ?3, ?4, ?5)";
        let [home, away] = match &row.clubs {
            Some([home, away]) => [Some(home), Some(away)],
            None => [None, None],
        };
        let started = row.started.to_string();
        let length = row.length_ms.map(|length| length as i64);
        self.write(|transaction| {
            transaction.execute(sql, params![row.folder, started, home, away, length])?;
            Ok(())
        })
    }

    fn remove(&self, folder: &str) -> io::Result<()> {
        self.write(|transaction| {
            transaction.execute("DELETE FROM recordings WHERE folder = ?1", [folder])?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::settings::{
        Appearance, CaptionStyle, Frame, Host, InfoItem, InfoTab, KoreanMode, Layout, NameColors,
        Place, Translation,
    };
    use crate::domain::clubs::by_id;
    use crate::domain::roster::Page;
    use crate::domain::roster::tests::{person, roster};
    use crate::domain::session::AudioSource;
    use std::env;
    use std::os::unix::fs::PermissionsExt;

    /// Deleted at the end, also when the test fails.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let name = format!("comment-smash-database-{name}-{}", std::process::id());
            let folder = env::temp_dir().join(name);
            fs::create_dir_all(folder.join("rosters")).unwrap();
            Self(folder)
        }

        /// Without anything to report.
        fn open(&self) -> Database {
            let (database, lost) = open_in(&self.0);
            assert_eq!(lost, []);
            database
        }

        fn put(&self, name: &str, text: impl AsRef<[u8]>) {
            fs::write(self.0.join(name), text).unwrap();
        }

        fn has(&self, name: &str) -> bool {
            self.0.join(name).exists()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn changed_settings() -> Settings {
        let mut settings = Settings {
            ask_before_quitting: false,
            appearance: Appearance::Dark,
            audio_source: AudioSource::Microphone,
            record: true,
            last_match: Some(["Arsenal".into(), "Real: \"Madrid\"".into()]),
            last_sheet: Some("/a folder/경기: 1.yaml".into()),
            match_info: true,
            info_delay: 90,
            info_tab: InfoTab::LiveText,
            info_item: InfoItem::MatchDetails,
            caption_size: 24,
            show_times: false,
            caption_style: CaptionStyle::Vivid,
            name_colors: NameColors::Club,
            clear_captions: false,
            clear_seconds: 300,
            korean_translation: KoreanMode::AfterCorrection,
            ..Settings::default()
        };
        settings.name_checking.is_on = true;
        settings.translation = Translation {
            context_captions: 0,
            temperature: 0.7,
            top_p: 0.8,
            top_k: 0,
            repetition_penalty: 1.1,
            max_tokens: 400,
        };
        settings.name_checking.model = "another".into();
        settings.transcription.model = "true: \"odd\" # name".into();
        settings.transcription.window_seconds = 6;
        settings.transcription.interval_seconds = 2;
        settings.omlx.host = Host::V6;
        settings.omlx.port = 9000;
        settings.workspace.layout = Layout::Columns2;
        settings.workspace.places = [
            Place::Docked(1),
            Place::Floating,
            Place::Hidden { was_floating: true },
            Place::Docked(0),
        ];
        settings.workspace.last_cells = [Some(1), None, None, Some(0)];
        settings.windows.main.size = Some((1300.0, 800.5));
        settings.windows.match_setup = Some((900.0, 600.0));
        settings.windows.settings = Some((1000.5, 650.0));
        settings.windows.panels[1] = Frame {
            position: Some((-200.0, 40.0)),
            size: Some((640.0, 420.0)),
        };
        settings
    }

    fn teams(team: &str) -> Teams {
        let mut entries = Entries::default();
        for (heard, written) in [("No: \"Sacker\"", "#Saka"), ("null", "~a"), ("1", "- 2")] {
            entries.put(List::English, None, heard, written).unwrap();
        }
        entries.put(List::Korean, None, "Saka", "사카").unwrap();
        Teams::from([(team.into(), entries)])
    }

    fn arsenal() -> ClubRoster {
        let people = vec![
            person("Zion: \"Suzuki\"", "NO", "스즈키 자이온"),
            person("null", "", ""),
        ];
        let mut saved = roster("Arsenal", people);
        saved.source = Some(Page {
            title: "Arsenal F.C.".into(),
            link: "https://example.com/#a".into(),
            revision: 1_234_567_890,
            fetched: 1_800_000_000,
        });
        saved
    }

    const OLD_SETTINGS: &str = "schema_version: 1\ncaption_size: 24\nomlx:\n  port: 9000\n";
    const OLD_ENTRIES: &str = "schema_version: 1\nteams:\n  Liverpool:\n    english:\n    \
        - heard: Sobber\n      written: Szobo\n    korean: []\n  Everton:\n    english: []\n";

    #[test]
    fn everything_saved_loads_again() {
        let folder = Folder::new("saved");
        let database = folder.open();
        assert_eq!(SettingsStore::load(&database), Settings::default());
        assert_eq!(CorrectionStore::load(&database), Ok(Teams::new()));
        let club = by_id("arsenal").unwrap();
        assert_eq!(RosterStore::load(&database, club), None);
        for settings in [Settings::default(), changed_settings()] {
            SettingsStore::save(&database, &settings).unwrap();
            assert_eq!(SettingsStore::load(&database), settings);
        }
        for team in ["Everton", "1. FC Köln: II"] {
            CorrectionStore::save(&database, &teams(team)).unwrap();
        }
        RosterStore::save(&database, club, &roster("Arsenal", Vec::new())).unwrap();
        assert_eq!(RosterStore::load(&database, club), None, "it has no people");
        RosterStore::save(&database, club, &arsenal()).unwrap();
        drop(database);
        let database = folder.open();
        assert_eq!(SettingsStore::load(&database), changed_settings());
        assert_eq!(
            CorrectionStore::load(&database),
            Ok(teams("1. FC Köln: II"))
        );
        assert_eq!(RosterStore::load(&database, club), Some(arsenal()));
        let mode = fs::metadata(folder.0.join(FILE)).unwrap().permissions();
        assert_eq!(mode.mode() & 0o777, 0o600);
    }

    #[test]
    fn an_earlier_database_keeps_its_data_and_takes_recordings() {
        let folder = Folder::new("upgrade");
        let earlier = Connection::open(folder.0.join(FILE)).unwrap();
        earlier.execute_batch(UPGRADES[0]).unwrap();
        earlier.pragma_update(None, "user_version", 1).unwrap();
        let entry = "INSERT INTO corrections VALUES ('Arsenal', 'english', 0, 'Sacker', 'Saka')";
        earlier.execute_batch(entry).unwrap();
        drop(earlier);
        let database = folder.open();
        let entries = CorrectionStore::load(&database).unwrap();
        assert_eq!(entries["Arsenal"].english[0].written, "Saka");

        let row = |folder: &str, clubs, length_ms| Row {
            folder: folder.into(),
            started: "2027-01-01T20:05:00+09:00[Asia/Seoul]".parse().unwrap(),
            clubs,
            length_ms,
        };
        let first = row("a", Some(["Köln".into(), "O'Neil".into()]), None);
        let second = row("b", None, Some(90_000));
        for row in [&first, &second] {
            Index::put(&database, row).unwrap();
        }
        assert_eq!(database.rows().unwrap(), [first.clone(), second.clone()]);
        let finished = Row {
            length_ms: Some(1),
            ..first
        };
        Index::put(&database, &finished).unwrap();
        Index::remove(&database, "b").unwrap();
        assert_eq!(folder.open().rows().unwrap(), [finished]);
    }

    #[test]
    fn a_bad_setting_resets_only_itself() {
        let folder = Folder::new("setting");
        let database = folder.open();
        SettingsStore::save(&database, &changed_settings()).unwrap();
        database
            .write(|t| {
                t.execute_batch(
                    "UPDATE settings SET value = '900' WHERE path = '/caption_size';
                     UPDATE settings SET value = '{' WHERE path = '/show_times';",
                )
            })
            .unwrap();
        let expected = Settings {
            caption_size: Settings::default().caption_size,
            show_times: Settings::default().show_times,
            ..changed_settings()
        };
        assert_eq!(SettingsStore::load(&database), expected);
    }

    #[test]
    fn a_failed_save_keeps_the_earlier_data() {
        let folder = Folder::new("failed");
        let database = folder.open();
        CorrectionStore::save(&database, &teams("Arsenal")).unwrap();
        database
            .write(|t| {
                t.execute_batch(
                    "CREATE TRIGGER fail BEFORE INSERT ON corrections WHEN new.position = 2
                     BEGIN SELECT RAISE(ABORT, 'no'); END;",
                )
            })
            .unwrap();
        assert!(CorrectionStore::save(&database, &teams("Everton")).is_err());
        assert_eq!(CorrectionStore::load(&database), Ok(teams("Arsenal")));
    }

    #[test]
    fn earlier_files_are_imported_once_and_deleted() {
        let folder = Folder::new("import");
        let squad = folder.0.join("rosters");
        let club = by_id("arsenal").unwrap();
        let files = roster_files::RosterFiles::in_folder(squad.clone());
        files.save(club, &arsenal()).unwrap();
        folder.put("rosters/everton.yaml", "schema_ver");
        folder.put("settings.yaml", OLD_SETTINGS);
        folder.put("auto-correction.yaml", OLD_ENTRIES);
        folder.put("omlx-key", "secret");
        let database = folder.open();
        let settings = SettingsStore::load(&database);
        assert_eq!((settings.caption_size, settings.omlx.port), (24, 9000));
        let entries = CorrectionStore::load(&database).unwrap();
        assert_eq!(entries["Liverpool"].english[0].written, "Szobo");
        assert_eq!(RosterStore::load(&database, club), Some(arsenal()));
        assert!(!folder.has("settings.yaml") && !folder.has("auto-correction.yaml"));
        assert!(!squad.exists() && folder.has("omlx-key"));

        // One that could not be deleted must not replace newer data.
        CorrectionStore::save(&database, &teams("Arsenal")).unwrap();
        drop(database);
        folder.put("auto-correction.yaml", OLD_ENTRIES);
        let database = folder.open();
        assert_eq!(CorrectionStore::load(&database), Ok(teams("Arsenal")));
        assert!(!folder.has("auto-correction.yaml"));
    }

    #[test]
    fn a_failed_import_deletes_nothing_and_saves_nothing() {
        let folder = Folder::new("no-import");
        let trigger = "CREATE TRIGGER fail BEFORE INSERT ON corrections
                       BEGIN SELECT RAISE(ABORT, 'no'); END;";
        folder.open().write(|t| t.execute_batch(trigger)).unwrap();
        folder.put("auto-correction.yaml", OLD_ENTRIES);
        let database = folder.open();
        assert!(folder.has("auto-correction.yaml"));
        assert_eq!(CorrectionStore::load(&database), Err(Unreadable));
        assert!(SettingsStore::save(&database, &changed_settings()).is_err());

        // A save that says it worked, but did not.
        folder.open();
        let lie = "DROP TRIGGER fail; CREATE TRIGGER lie AFTER INSERT ON corrections
                   BEGIN DELETE FROM corrections; END;";
        Connection::open(folder.0.join(FILE))
            .unwrap()
            .execute_batch(lie)
            .unwrap();
        let database = folder.open();
        assert!(folder.has("auto-correction.yaml"));
        assert_eq!(CorrectionStore::load(&database), Err(Unreadable));
    }

    #[test]
    fn damaged_earlier_files_are_set_aside() {
        let folder = Folder::new("damaged-yaml");
        folder.put("settings.yaml", "schema_version: [");
        folder.put("auto-correction.yaml", [0xff, 0xfe]);
        let (database, lost) = open_in(&folder.0);
        let what: Vec<_> = lost.iter().map(|one| one.lost).collect();
        assert_eq!(what, [Lost::Settings, Lost::Corrections]);
        assert!(lost[0].file.starts_with("settings.damaged-"));
        let kept = fs::read(folder.0.join(&lost[1].file)).unwrap();
        assert_eq!(kept, [0xff, 0xfe]);
        assert!(!folder.has("settings.yaml") && !folder.has("auto-correction.yaml"));
        CorrectionStore::save(&database, &teams("Arsenal")).unwrap();
    }

    #[test]
    fn a_damaged_database_is_set_aside() {
        let folder = Folder::new("damaged");
        let database = folder.open();
        CorrectionStore::save(&database, &teams("Arsenal")).unwrap();
        drop(database);
        let good = fs::read(folder.0.join(FILE)).unwrap();
        let mut scrambled = good.clone();
        scrambled[4096..].fill(0x5a);
        for damaged in [scrambled, good[..5000].to_vec(), vec![b'x'; 9000]] {
            folder.put(FILE, &damaged);
            folder.put(&format!("{FILE}-journal"), "old");
            let (database, lost) = open_in(&folder.0);
            assert_eq!(lost.len(), 1);
            assert_eq!(lost[0].lost, Lost::Everything);
            assert!(fs::read(folder.0.join(&lost[0].file)).unwrap() == damaged);
            assert!(!folder.has(&format!("{FILE}-journal")));
            assert_eq!(CorrectionStore::load(&database), Ok(Teams::new()));
            CorrectionStore::save(&database, &teams("Everton")).unwrap();
            drop(database);
            assert_eq!(CorrectionStore::load(&folder.open()), Ok(teams("Everton")));
            // Two in one second would have the same name.
            fs::remove_file(folder.0.join(&lost[0].file)).unwrap();
        }
    }

    #[test]
    fn a_newer_or_locked_database_stays_untouched() {
        let folder = Folder::new("newer");
        CorrectionStore::save(&folder.open(), &teams("Arsenal")).unwrap();
        folder.put("settings.yaml", OLD_SETTINGS);
        let path = folder.0.join(FILE);
        let other = Connection::open(&path).unwrap();
        for (change, undo) in [
            ("PRAGMA user_version = 99", "PRAGMA user_version = 2"),
            ("BEGIN EXCLUSIVE", "ROLLBACK"),
        ] {
            other.execute_batch(change).unwrap();
            let before = fs::read(&path).unwrap();
            let database = folder.open();
            assert_eq!(SettingsStore::load(&database), Settings::default());
            assert_eq!(CorrectionStore::load(&database), Err(Unreadable));
            assert!(CorrectionStore::save(&database, &Teams::new()).is_err());
            assert!(fs::read(&path).unwrap() == before);
            assert!(folder.has("settings.yaml"));
            other.execute_batch(undo).unwrap();
        }
        assert_eq!(CorrectionStore::load(&folder.open()), Ok(teams("Arsenal")));
    }
}
