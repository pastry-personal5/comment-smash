//! Reads `auto-correction.yaml`, where earlier versions kept the auto-correction entries.

use serde::Deserialize;

use crate::app::corrections::Teams;
use crate::domain::corrections::Entries;

const SCHEMA_VERSION: u32 = 1;

#[derive(Deserialize)]
struct File {
    schema_version: u32,
    teams: Teams,
}

pub fn parse(yaml: &str) -> Option<Teams> {
    let file: File = serde_saphyr::from_str(yaml).ok()?;
    let mut teams = (file.schema_version == SCHEMA_VERSION).then_some(file.teams)?;
    teams.retain(|_, entries| *entries != Entries::default());
    Some(teams)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damaged_entries_are_not_read() {
        let yaml = "schema_version: 1\nteams:\n  Arsenal:\n    english:\n    - heard: a\n      \
                    written: 'b: c'\n  Everton:\n    english: []\n";
        let teams = parse(yaml).unwrap();
        assert_eq!(teams.len(), 1);
        assert_eq!(teams["Arsenal"].english[0].written, "b: c");
        let other = yaml.replace("version: 1", "version: 2");
        for damaged in [&*other, &yaml[..yaml.len() / 2], ""] {
            assert_eq!(parse(damaged), None);
        }
    }
}
