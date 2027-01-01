//! Reads the YAML file of one club, as earlier versions kept it. The qualification still uses
//! saved ones.

use serde::{Deserialize, Serialize};

use crate::domain::clubs::Club;
use crate::domain::roster::ClubRoster;

const SCHEMA_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct File {
    schema_version: u32,
    roster: ClubRoster,
}

pub fn parse(club: &Club, yaml: &str) -> Option<ClubRoster> {
    let file: File = serde_saphyr::from_str(yaml).ok()?;
    let roster = (file.schema_version == SCHEMA_VERSION).then_some(file.roster)?;
    is_usable(club, &roster).then_some(roster)
}

pub fn is_usable(club: &Club, roster: &ClubRoster) -> bool {
    roster.club == club.name && !roster.people.is_empty()
}

/// One file for each club in a folder.
#[cfg(test)]
pub struct RosterFiles(std::path::PathBuf);

#[cfg(test)]
impl RosterFiles {
    pub fn in_folder(folder: std::path::PathBuf) -> Self {
        Self(folder)
    }

    fn path(&self, club: &Club) -> std::path::PathBuf {
        self.0.join(format!("{}.yaml", club.id))
    }

    pub fn load(&self, club: &Club) -> Option<ClubRoster> {
        parse(club, &std::fs::read_to_string(self.path(club)).ok()?)
    }

    pub fn save(&self, club: &Club, roster: &ClubRoster) -> std::io::Result<()> {
        let file = File {
            schema_version: SCHEMA_VERSION,
            roster: roster.clone(),
        };
        let yaml = serde_saphyr::to_string(&file).map_err(std::io::Error::other)?;
        super::settings_file::write(Some(&self.path(club)), &yaml)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::clubs::by_id;
    use crate::domain::roster::Page;
    use crate::domain::roster::tests::{person, roster};
    use std::{env, fs};

    #[test]
    fn a_saved_roster_loads_again_and_a_damaged_one_does_not() {
        let folder = env::temp_dir().join(format!("comment-smash-rosters-{}", std::process::id()));
        let store = RosterFiles::in_folder(folder.clone());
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

        let path = store.path(club);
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
