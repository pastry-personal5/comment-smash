//! Scores name checking on the saved captions of P1-M39, without playing audio.
//!
//! `cargo test -- --ignored --nocapture qualify::names::score` needs oMLX and scores the three
//! recordings that set the similarity limit and the prompt. `COMMENT_SMASH_RECORDING` picks one
//! other recording. The held-out one must not be used to set anything.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::Run;
use super::score::{HELD_OUT, PROTOTYPE, count, reference, sheet, teams, words};
use crate::adapters::config;
use crate::adapters::match_sheet::MatchSheets;
use crate::adapters::omlx::Omlx;
use crate::adapters::roster_files::RosterFiles;
use crate::adapters::web::Web;
use crate::adapters::wikipedia::Wikipedia;
use crate::app::name_checking::{TextModel, instructions};
use crate::app::rosters::{RosterSource, RosterStore, Sheets};
use crate::app::settings::{Address, NAME_MODEL};
use crate::app::status::Status;
use crate::domain::clubs::by_id;
use crate::domain::match_info::Lineup;
use crate::domain::names::{Names, resemblance};
use crate::domain::roster::{MatchRoster, Role};

const TUNING: [&str; 3] = ["epl-0001", "epl-0002", "epl-0003"];
const SQUADS: &str = "data/p1-m45/squads";

pub fn root(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// Both squads as they were saved from Wikipedia.
pub fn full(recording: &str) -> MatchRoster {
    let store = RosterFiles::in_folder(root(SQUADS));
    let [home, away] = teams(recording).map(|id| store.load(by_id(id).unwrap()).unwrap());
    MatchRoster::new(home, away).unwrap()
}

fn from_sheet(path: &str) -> MatchRoster {
    let [home, away] = MatchSheets.read(&root(path)).unwrap();
    MatchRoster::new(home, away).unwrap()
}

/// The full squads, narrowed to the team sheet as a lineup would.
pub fn matchday(recording: &str) -> MatchRoster {
    let sheet = from_sheet(&sheet(recording));
    let lineups = sheet.clubs.each_ref().map(|club| {
        let players = club.people.iter().filter(|p| p.role == Role::Player);
        Lineup {
            formation: None,
            rows: vec![players.map(|player| player.name.clone()).collect()],
            substitutes: Vec::new(),
        }
    });
    let (mut roster, matched) = full(recording).with_lineups(&lineups);
    let players = lineups.iter().map(|lineup| lineup.rows[0].len());
    println!(
        "{matched} of {} players in the squads",
        players.sum::<usize>()
    );
    roster.revision = 1;
    roster
}

#[tokio::test]
#[ignore = "fetches the squads from Wikipedia and saves them"]
async fn squads() {
    let config = config::load().expect("no local config");
    let status = Status::new(Arc::new(Omlx::new(Address::default(), None)));
    let contact = config.wikipedia_contact.as_deref();
    let wikipedia = Wikipedia::new(Web::new(), contact, status.1);
    let ids: BTreeSet<_> = TUNING
        .iter()
        .chain([&HELD_OUT])
        .flat_map(|r| teams(r))
        .collect();
    let clubs: Vec<_> = ids.into_iter().map(|id| by_id(id).unwrap()).collect();
    let store = RosterFiles::in_folder(root(SQUADS));
    // Keeps the squads that were scored, and fetches only what is missing.
    let saved: Option<Vec<_>> = clubs.iter().map(|club| store.load(club)).collect();
    let rosters = match saved {
        Some(rosters) => rosters,
        None => {
            let fetched = wikipedia.clubs(clubs.clone()).await.into_iter();
            fetched.collect::<Result<_, _>>().unwrap()
        }
    };
    // P1-M46 uses the Korean names.
    let rosters = wikipedia.with_korean(rosters).await;
    for (club, roster) in clubs.into_iter().zip(rosters) {
        let korean = roster.people.iter().filter(|p| p.korean.is_some()).count();
        let people = roster.people.len();
        println!("{} {people} people, {korean} with a Korean name", club.name);
        store.save(club, &roster).unwrap();
    }
}

#[tokio::test]
#[ignore = "needs oMLX"]
async fn score() {
    let config = config::load().expect("no local config");
    let omlx = Omlx::new(Address::default(), config.omlx_key.as_ref());
    let chosen = env::var("COMMENT_SMASH_RECORDING").ok();
    let recordings = chosen.as_deref().map_or(TUNING.to_vec(), |one| vec![one]);
    let unrelated = |teams: &str| from_sheet(&format!("{PROTOTYPE}/input-text/{teams}.yaml"));
    for recording in recordings {
        let file = root(&format!("data/p1-m39/{recording}--rolling-12.json"));
        let run: Run = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
        let (spoken, players) = reference(recording);
        let before = run
            .captions
            .iter()
            .map(|c| c.1.as_str())
            .collect::<Vec<_>>();
        let first = count(&spoken, &words(&before.join(" ")), &players);
        let shown = first.names_shown;
        let right = first.right.len();
        println!("\n{recording}: {shown} player names shown, {right} right");
        for (kind, roster) in [
            ("full squads", full(recording)),
            ("team sheet", matchday(recording)),
            (
                "unrelated 1",
                unrelated("manchester-united-vs-nottingham-forest"),
            ),
            (
                "unrelated 2",
                unrelated("tottenham-hotspur-vs-brighton-and-hove-albion"),
            ),
            (
                "unrelated 3",
                full(match recording {
                    "epl-0003" | HELD_OUT => "epl-0001",
                    _ => "epl-0003",
                }),
            ),
        ] {
            println!("  {kind}");
            let (names, instructions) = (Names::new(&roster), instructions(&roster));
            let mut after = before.clone();
            let mut corrected = Vec::new();
            let mut took = Vec::new();
            for (index, (_, text, confirmed)) in run.captions.iter().enumerate() {
                if !confirmed || !names.may_need_a_fix(text, &[]) {
                    continue;
                }
                let sent = tokio::time::Instant::now();
                // One at a time, because sharing the model can change its answers.
                let answer = omlx.find_names(NAME_MODEL, &instructions, text).await;
                took.push(sent.elapsed().as_millis() as u64);
                let fixes = match answer {
                    Ok(answer) => answer.fixes,
                    Err(failure) => {
                        println!("    {index:3} {failure:?}");
                        continue;
                    }
                };
                let change = names.correct(text, &[], &fixes);
                for fix in &fixes {
                    let is_in = |c: &crate::domain::names::Corrected| {
                        let changed: Vec<_> =
                            c.names.iter().map(|at| &c.text[at.clone()]).collect();
                        format!("-> {}", changed.join(", "))
                    };
                    println!(
                        "    {index:3} {:.2} {} = {} {}",
                        resemblance(&fix.heard, &fix.name),
                        fix.heard,
                        fix.name,
                        change.as_ref().map_or("(kept)".into(), is_in)
                    );
                }
                if let Some(change) = change {
                    println!("        {text}");
                    corrected.push((index, change.text));
                }
            }
            for (index, text) in &corrected {
                after[*index] = text;
            }
            let last = count(&spoken, &words(&after.join(" ")), &players);
            let fixed = last.right.difference(&first.right).count();
            let spoiled = first.right.difference(&last.right).count();
            took.sort_unstable();
            println!(
                "  {kind}: {} captions changed, {fixed} names fixed, {spoiled} spoiled, \
                 {} asked, p50 {:?} ms, max {:?} ms",
                corrected.len(),
                took.len(),
                took.get(took.len() / 2),
                took.last()
            );
        }
    }
}
