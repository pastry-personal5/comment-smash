//! Keeps one YAML file for each club in `~/Library/Application Support/Comment Smash/rosters/`.

use std::path::PathBuf;
use std::{fs, io};

use serde::{Deserialize, Serialize};

use super::settings_file::{in_app_folder, write};
use crate::app::rosters::RosterStore;
use crate::domain::clubs::Club;
use crate::domain::roster::ClubRoster;

const SCHEMA_VERSION: u32 = 1;

/// `None` without a home folder, so nothing can be saved.
pub struct RosterFiles(Option<PathBuf>);

#[derive(Serialize, Deserialize)]
struct File {
    schema_version: u32,
    roster: ClubRoster,
}

impl RosterFiles {
    pub fn new() -> Self {
        Self(in_app_folder("rosters"))
    }

    #[cfg(test)]
    pub fn in_folder(folder: PathBuf) -> Self {
        Self(Some(folder))
    }

    fn path(&self, club: &Club) -> Option<PathBuf> {
        Some(self.0.as_ref()?.join(format!("{}.yaml", club.id)))
    }
}

impl RosterStore for RosterFiles {
    fn load(&self, club: &'static Club) -> Option<ClubRoster> {
        let yaml = match fs::read_to_string(self.path(club)?) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
            yaml => yaml.ok(),
        };
        let file = yaml.and_then(|yaml| serde_saphyr::from_str::<File>(&yaml).ok());
        let roster = file
            .filter(|file| file.schema_version == SCHEMA_VERSION)
            .map(|file| file.roster)
            .filter(|roster| roster.club == club.name && !roster.people.is_empty());
        if roster.is_none() {
            tracing::warn!(club = club.id, "saved roster unreadable");
        }
        roster
    }

    fn save(&self, club: &'static Club, roster: &ClubRoster) -> io::Result<()> {
        let file = File {
            schema_version: SCHEMA_VERSION,
            roster: roster.clone(),
        };
        let yaml = serde_saphyr::to_string(&file).map_err(io::Error::other)?;
        write(self.path(club).as_deref(), &yaml)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::clubs::by_id;
    use crate::domain::roster::Page;
    use crate::domain::roster::tests::{person, roster};
    use std::env;

    #[test]
    fn a_saved_roster_loads_again_and_a_damaged_one_does_not() {
        let folder = env::temp_dir().join(format!("comment-smash-rosters-{}", std::process::id()));
        let store = RosterFiles(Some(folder.clone()));
        let club = by_id("arsenal").unwrap();
        assert_eq!(store.load(club), None);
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
        store.save(club, &saved).unwrap();
        assert_eq!(store.load(club), Some(saved.clone()));

        // An interrupted save leaves only a partial file beside the previous one.
        let path = store.path(club).unwrap();
        fs::write(path.with_extension("partial"), "schema_ver").unwrap();
        assert_eq!(store.load(club), Some(saved.clone()));
        store.save(club, &saved).unwrap();

        let yaml = fs::read_to_string(&path).unwrap();
        fs::write(
            &path,
            yaml.replace("schema_version: 1", "schema_version: 2"),
        )
        .unwrap();
        assert_eq!(store.load(club), None);
        fs::write(&path, &yaml.as_bytes()[..yaml.len() / 2]).unwrap();
        assert_eq!(store.load(club), None);
        fs::remove_dir_all(folder).unwrap();
    }
}
