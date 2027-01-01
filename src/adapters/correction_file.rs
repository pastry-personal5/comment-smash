//! Keeps the auto-correction entries in
//! `~/Library/Application Support/Comment Smash/auto-correction.yaml`.

use std::path::PathBuf;
use std::{fs, io};

use serde::{Deserialize, Serialize};

use super::settings_file::{in_app_folder, write};
use crate::app::corrections::{CorrectionStore, Teams, Unreadable};

const SCHEMA_VERSION: u32 = 1;

/// `None` without a home folder, so nothing can be saved.
pub struct CorrectionFile(Option<PathBuf>);

#[derive(Serialize, Deserialize)]
struct File {
    schema_version: u32,
    teams: Teams,
}

impl CorrectionFile {
    pub fn new() -> Self {
        Self(in_app_folder("auto-correction.yaml"))
    }
}

impl CorrectionStore for CorrectionFile {
    fn load(&self) -> Result<Teams, Unreadable> {
        let Some(path) = &self.0 else {
            return Ok(Teams::new());
        };
        let yaml = match fs::read_to_string(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Teams::new()),
            yaml => yaml.ok(),
        };
        let file = yaml.and_then(|yaml| serde_saphyr::from_str::<File>(&yaml).ok());
        let file = file.filter(|file| file.schema_version == SCHEMA_VERSION);
        if file.is_none() {
            tracing::warn!("auto-correction file unreadable");
        }
        file.map(|file| file.teams).ok_or(Unreadable)
    }

    fn save(&self, teams: &Teams) -> io::Result<()> {
        let file = File {
            schema_version: SCHEMA_VERSION,
            teams: teams.clone(),
        };
        let yaml = serde_saphyr::to_string(&file).map_err(io::Error::other)?;
        write(self.0.as_deref(), &yaml)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::corrections::{Entries, List};
    use std::env;

    #[test]
    fn saved_entries_load_again_and_damaged_ones_do_not() {
        let name = format!("comment-smash-corrections-{}", std::process::id());
        let folder = env::temp_dir().join(name);
        let path = folder.join("auto-correction.yaml");
        let store = CorrectionFile(Some(path.clone()));
        assert_eq!(store.load(), Ok(Teams::new()));
        let mut entries = Entries::default();
        for (heard, written) in [("No: \"Sacker\"", "#Saka"), ("null", "~a"), ("1", "- 2")] {
            entries.put(List::English, None, heard, written).unwrap();
        }
        entries.put(List::Korean, None, "Saka", "사카").unwrap();
        let teams = Teams::from([("1. FC Köln: II".into(), entries)]);
        store.save(&teams).unwrap();
        assert_eq!(store.load(), Ok(teams));

        let yaml = fs::read_to_string(&path).unwrap();
        for damaged in [
            yaml.replace("schema_version: 1", "schema_version: 2"),
            yaml[..yaml.len() / 2]
                .trim_end_matches(char::is_alphanumeric)
                .to_owned()
                + ": [",
            String::new(),
        ] {
            fs::write(&path, damaged).unwrap();
            assert_eq!(store.load(), Err(Unreadable));
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
