//! Reads the viewer's match sheets. It never changes or copies them.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::web::plain;
use crate::app::rosters::{SheetProblem, Sheets};
use crate::app::session::Pending;
use crate::domain::roster::{ClubRoster, MOST_PEOPLE, Person, Role};

const SCHEMA_VERSION: u32 = 1;
const LARGEST: u64 = 1 << 20;

pub struct MatchSheets;

impl Sheets for MatchSheets {
    fn pick(&self) -> Pending<Option<PathBuf>> {
        let dialog = rfd::AsyncFileDialog::new()
            .set_title("Load match sheet")
            .add_filter("Match sheet", &["yaml", "yml"])
            .pick_file();
        Box::pin(async move { Some(dialog.await?.path().to_owned()) })
    }

    fn read(&self, path: &Path) -> Result<[ClubRoster; 2], SheetProblem> {
        let mut yaml = String::new();
        let file = File::open(path).map_err(|_| SheetProblem::Unreadable)?;
        let size = file.take(LARGEST + 1).read_to_string(&mut yaml);
        if !size.is_ok_and(|size| size as u64 <= LARGEST) {
            return Err(SheetProblem::Unreadable);
        }
        parse(&yaml)
    }
}

#[derive(Deserialize)]
struct Version {
    schema_version: Option<u32>,
}

#[derive(Deserialize)]
struct Sheet {
    #[serde(default)]
    teams: Teams,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Teams {
    home: Option<Team>,
    away: Option<Team>,
}

#[derive(Deserialize)]
#[serde(default)]
#[derive(Default)]
struct Team {
    name: String,
    spoken_names: Vec<String>,
    manager: String,
    starting_xi: Vec<String>,
    substitutes: Vec<String>,
}

fn parse(yaml: &str) -> Result<[ClubRoster; 2], SheetProblem> {
    let version: Version = serde_saphyr::from_str(yaml).map_err(|_| SheetProblem::Unreadable)?;
    if version.schema_version != Some(SCHEMA_VERSION) {
        return Err(SheetProblem::UnknownVersion);
    }
    let sheet: Sheet = serde_saphyr::from_str(yaml).map_err(|_| SheetProblem::Unreadable)?;
    let team = |team: Option<Team>| team.and_then(roster).ok_or(SheetProblem::IncompleteTeam);
    let (home, away) = (team(sheet.teams.home)?, team(sheet.teams.away)?);
    if home.club == away.club {
        return Err(SheetProblem::SameTeam);
    }
    Ok([home, away])
}

fn roster(team: Team) -> Option<ClubRoster> {
    let club = plain(&team.name);
    let manager = plain(&team.manager);
    let players = team.starting_xi.iter().chain(&team.substitutes);
    let players = players
        .map(|name| plain(name))
        .filter(|name| !name.is_empty());
    let person = |name, role| Person::new(name, role, None, None);
    let mut people: Vec<_> = players
        .take(MOST_PEOPLE)
        .map(|name| person(name, Role::Player))
        .collect();
    if club.is_empty() || manager.is_empty() || people.is_empty() {
        return None;
    }
    people.push(person(manager, Role::Manager));
    Some(ClubRoster {
        club,
        spoken: team.spoken_names.iter().map(|name| plain(name)).collect(),
        people,
        source: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_saved_match_sheets_load() {
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/archive/prototype/data/epl-0000/input-text"
        );
        let mut sheets = 0;
        for file in std::fs::read_dir(folder).unwrap() {
            for club in MatchSheets.read(&file.unwrap().path()).unwrap() {
                assert!(club.people.len() >= 20, "{}", club.club);
                assert_eq!(club.people.last().unwrap().role, Role::Manager);
                assert!(!club.spoken.is_empty());
            }
            sheets += 1;
        }
        assert_eq!(sheets, 4);
    }

    #[test]
    fn a_broken_sheet_says_what_is_wrong() {
        let team = |name: &str| {
            format!("{{name: {name}, manager: B, starting_xi: [C D], substitutes: [E]}}")
        };
        let sheet = |version: u32, home: &str, away: &str| {
            format!("schema_version: {version}\nteams:\n  home: {home}\n  away: {away}\n")
        };
        let (a, b) = (team("A"), team("B"));
        assert!(parse(&sheet(1, &a, &b)).is_ok());
        let problem = |yaml: &str| parse(yaml).unwrap_err();
        assert_eq!(problem("a: ["), SheetProblem::Unreadable);
        assert_eq!(problem("[]"), SheetProblem::Unreadable);
        assert_eq!(problem("teams: {}"), SheetProblem::UnknownVersion);
        assert_eq!(problem(&sheet(2, &a, &b)), SheetProblem::UnknownVersion);
        assert_eq!(problem("schema_version: 1"), SheetProblem::IncompleteTeam);
        assert_eq!(
            problem(&sheet(1, &a, "{name: B}")),
            SheetProblem::IncompleteTeam
        );
        assert_eq!(problem(&sheet(1, &a, &a)), SheetProblem::SameTeam);
        let missing = MatchSheets.read(Path::new("/nowhere/sheet.yaml"));
        assert_eq!(missing, Err(SheetProblem::Unreadable));
    }
}
