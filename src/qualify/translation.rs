//! Compares two translation prompts, and scores the replays of P1-M46.
//!
//! `cargo test -- --ignored --nocapture qualify::translation::sheet` needs oMLX. It writes the
//! second blind review sheet and its key to `data/p1-m46/`. The first one compared the models.
//! `cargo test -- --ignored --nocapture qualify::translation::score` reads the saved replays.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::sync::Arc;

use serde_json::json;

use super::Run;
use super::names::{full, root};
use super::score::teams;
use crate::adapters::config;
use crate::adapters::omlx::Omlx;
use crate::app::settings::{Address, TRANSLATION_MODEL, Translation};
use crate::app::translation::{Game, prompt};
use crate::domain::clubs::by_id;
use crate::domain::translation::{checked, named, terms};

const FOLDER: &str = "data/p1-m46";
/// Newcastle United–Manchester City. No prompt was tuned on it.
const RETEST: &str = "epl-0003";

pub fn game(recording: &str) -> Game {
    Game {
        clubs: teams(recording).map(|id| by_id(id).unwrap().name.to_owned()),
        competition: Some("Premier League"),
    }
}

fn run(path: &str) -> Run {
    serde_json::from_slice(&fs::read(root(path)).unwrap()).unwrap()
}

async fn translate(omlx: &Omlx, prompt: &str) -> String {
    let settings = Translation::default();
    let body = json!({
        "model": TRANSLATION_MODEL,
        "messages": [{"role": "user", "content": prompt}],
        "temperature": 0,
        "top_p": 1,
        "presence_penalty": 0,
        "frequency_penalty": 0,
        "repetition_penalty": settings.repetition_penalty,
        "max_tokens": settings.max_tokens,
    });
    match omlx.chat(&body).await {
        Ok(reply) => reply.text.split_whitespace().collect::<Vec<_>>().join(" "),
        Err(failure) => format!("({failure:?})"),
    }
}

fn cell(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// The new prompt against the one the owner reviewed first, on a match used for neither.
#[tokio::test]
#[ignore = "needs oMLX, and writes a review sheet"]
async fn sheet() {
    let config = config::load().expect("no local config");
    let omlx = Omlx::new(Address::default(), config.omlx_key.as_ref());
    let (squads, game) = (full(RETEST), game(RETEST));
    let path = |name: &str| root(FOLDER).join(name);
    assert!(
        !path("review-2.csv").exists(),
        "the owner may have filled in the sheet"
    );
    let captions = run(&format!("data/p1-m39/{RETEST}--rolling-12.json")).captions;
    let confirmed = captions.into_iter().filter(|caption| caption.2);
    let english: Vec<Arc<str>> = confirmed.map(|caption| caption.1.into()).collect();
    let boxes = ["meaning", "names", "score", "negation"];
    let boxes = ["A", "B"].map(|side| boxes.map(|name| format!("{side} {name}")).join(","));
    // Numbers opens a CSV as UTF-8 only with this mark.
    let mut sheet = format!("\u{feff}row,english,A,B,{},notes\n", boxes.join(","));
    let mut key = String::from("row,A,B\n");
    let (mut same, mut rejected) = (0, Vec::new());
    for (at, text) in english.iter().enumerate() {
        let named = named(text, &squads);
        let earlier = &english[at.saturating_sub(3)..at];
        let ask = |spellings: &[(&str, &str)]| prompt(text, earlier, spellings, Some(&game));
        let terms: Vec<_> = terms(text).collect();
        // One at a time, because sharing the model can change its answers.
        let old = translate(&omlx, &ask(&named.spellings)).await;
        let new = if terms.is_empty() {
            old.clone()
        } else {
            translate(&omlx, &ask(&[named.spellings.clone(), terms].concat())).await
        };
        let new = checked(&new, &named, Some(&squads)).unwrap_or_else(|why| {
            rejected.push((at + 1, why));
            new
        });
        let row = at + 1;
        if old == new {
            same += 1;
            let _ = writeln!(
                sheet,
                "{row},{},{},(same as A),,,,,,,,,",
                cell(text),
                cell(&new)
            );
            let _ = writeln!(key, "{row},both,both");
            continue;
        }
        let mut sides = [("old", old), ("new", new)];
        // Mixes the order without a pattern to learn, and the same way each time.
        let mixed = (row as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66;
        if mixed.count_ones() % 2 == 1 {
            sides.reverse();
        }
        let [a, b] = sides;
        let _ = writeln!(
            sheet,
            "{row},{},{},{},,,,,,,,,",
            cell(text),
            cell(&a.1),
            cell(&b.1)
        );
        let _ = writeln!(key, "{row},{},{}", a.0, b.0);
    }
    println!(
        "{} captions, {same} the same, rejected {rejected:?}",
        english.len()
    );
    fs::write(path("review-2.csv"), sheet).unwrap();
    fs::write(path("key-2.csv"), key).unwrap();
}

#[test]
#[ignore = "needs saved runs"]
fn score() {
    let mut paths: Vec<_> = fs::read_dir(root(FOLDER))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    paths.retain(|path| path.extension().is_some_and(|kind| kind == "json"));
    paths.sort();
    for path in paths {
        let run: Run = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        println!("\n{}", path.file_stem().unwrap().to_string_lossy());
        let share = |mut list: Vec<u64>, percent: usize| {
            list.sort_unstable();
            list.get((list.len().max(1) - 1) * percent / 100)
                .copied()
                .unwrap_or(0)
        };
        let closed = |caption: usize| run.changes.iter().find(|c| c.1 > caption).map(|c| c.0);
        let confirmed: Vec<_> = run
            .captions
            .iter()
            .enumerate()
            .filter(|(_, c)| c.2)
            .collect();
        let english = confirmed
            .iter()
            .filter_map(|(at, c)| Some(closed(*at)?.saturating_sub(c.0)));
        let english: Vec<_> = english.collect();
        println!(
            "  English: {} captions, confirmed after p50 {} p95 {} ms, waited p95 {} ms, missed {} ms",
            confirmed.len(),
            share(english.clone(), 50),
            share(english, 95),
            share(run.requests.iter().map(|r| r.0).collect(), 95),
            run.missed_ms
        );
        println!(
            "  requests p50 {} p95 {} ms, finished in {} ms, {:.1} GB",
            share(run.requests.iter().map(|r| r.1).collect(), 50),
            share(run.requests.iter().map(|r| r.1).collect(), 95),
            run.finish_ms,
            run.memory as f64 / 1e9
        );
        if run.translated.is_empty() {
            continue;
        }
        let is_missing = |at: &usize| run.translated[*at].2 == "Unavailable";
        let missing: Vec<_> = confirmed
            .iter()
            .map(|(at, _)| *at)
            .filter(is_missing)
            .collect();
        let shown = confirmed
            .iter()
            .map(|(at, _)| *at)
            .filter(|at| !is_missing(at));
        let took: Vec<_> = shown
            .map(|at| run.translated[at].1 - run.translated[at].0)
            .collect();
        println!(
            "  Korean: {} of {} missing {missing:?}, after p50 {} p95 {} max {} ms",
            missing.len(),
            confirmed.len(),
            share(took.clone(), 50),
            share(took.clone(), 95),
            share(took, 100)
        );
        let mut results: BTreeMap<&str, usize> = BTreeMap::new();
        for (_, result) in &run.translations {
            *results.entry(result).or_default() += 1;
        }
        println!("  {results:?}");
    }
}
