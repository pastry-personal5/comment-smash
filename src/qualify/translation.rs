//! Compares both translation models, and scores the replays of P1-M46.
//!
//! `cargo test -- --ignored --nocapture qualify::translation::sheet` needs oMLX. It writes the
//! blind review sheet, its key and the counts to `data/p1-m46/`.
//! `cargo test -- --ignored --nocapture qualify::translation::score` reads the saved replays.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::sync::Arc;

use serde_json::json;

use super::Run;
use super::names::{full, root};
use super::score::{HELD_OUT, teams};
use crate::adapters::config;
use crate::adapters::omlx::Omlx;
use crate::app::settings::{Address, NAME_MODEL, TRANSLATION_MODEL, Translation};
use crate::app::translation::{Game, prompt};
use crate::domain::clubs::by_id;
use crate::domain::roster::MatchRoster;
use crate::domain::translation::{checked, named};

const FOLDER: &str = "data/p1-m46";

pub fn game(recording: &str) -> Game {
    Game {
        clubs: teams(recording).map(|id| by_id(id).unwrap().name.to_owned()),
        competition: Some("Premier League"),
    }
}

fn run(path: &str) -> Run {
    serde_json::from_slice(&fs::read(root(path)).unwrap()).unwrap()
}

/// The numbers written as digits. Those written as words are left to the reader.
fn digits(text: &str) -> Vec<String> {
    let numbers = text.split(|letter: char| !letter.is_ascii_digit());
    let mut numbers: Vec<_> = numbers
        .filter(|n| !n.is_empty())
        .map(String::from)
        .collect();
    numbers.sort();
    numbers
}

struct Row {
    /// `caption`, or `original` and `corrected` for the captions that name checking changed.
    part: &'static str,
    caption: usize,
    english: Arc<str>,
    earlier: Vec<Arc<str>>,
}

/// Every confirmed caption of the held-out run, then each corrected one in both versions.
fn rows() -> Vec<Row> {
    let texts = |run: &Run, is_corrected: bool| -> Vec<(usize, Arc<str>)> {
        let captions = run.captions.iter().enumerate().filter(|(_, c)| c.2);
        let text = |(index, caption): (usize, &(u64, String, bool))| {
            let check = run.checked.get(index).filter(|_| is_corrected);
            let changed = check.filter(|check| !matches!(check.as_str(), "Kept" | "NotChecked"));
            (index, changed.unwrap_or(&caption.1).as_str().into())
        };
        captions.map(text).collect()
    };
    let row = |part, all: &[(usize, Arc<str>)], at: usize| Row {
        part,
        caption: all[at].0,
        english: all[at].1.clone(),
        earlier: all[at.saturating_sub(3)..at]
            .iter()
            .map(|e| e.1.clone())
            .collect(),
    };
    let plain = texts(
        &run(&format!("data/p1-m39/{HELD_OUT}--rolling-12.json")),
        false,
    );
    let mut rows: Vec<_> = (0..plain.len())
        .map(|at| row("caption", &plain, at))
        .collect();
    let checked = run(&format!(
        "data/p1-m45/{HELD_OUT}--rolling-12--names-working.json"
    ));
    let (before, after) = (texts(&checked, false), texts(&checked, true));
    for at in (0..before.len()).filter(|at| before[*at].1 != after[*at].1) {
        rows.push(row("original", &before, at));
        rows.push(row("corrected", &after, at));
    }
    rows
}

async fn translate(omlx: &Omlx, model: &str, prompt: &str) -> String {
    let settings = Translation::default();
    let mut body = json!({
        "model": model,
        "messages": [{"role": "user", "content": prompt}],
        "temperature": 0,
        "top_p": 1,
        "presence_penalty": 0,
        "frequency_penalty": 0,
        "repetition_penalty": settings.repetition_penalty,
        "max_tokens": settings.max_tokens,
    });
    if model == NAME_MODEL {
        body["repetition_penalty"] = json!(1);
        body["chat_template_kwargs"] = json!({"enable_thinking": false});
        body["structured_outputs"] = json!({"regex": "[가-힣0-9 .,!?%:\\-]{1,160}"});
    }
    match omlx.chat(&body).await {
        Ok(reply) => reply.text.split_whitespace().collect::<Vec<_>>().join(" "),
        Err(failure) => format!("({failure:?})"),
    }
}

#[derive(Default)]
struct Totals {
    rows: usize,
    names: usize,
    names_right: usize,
    numbers: usize,
    numbers_kept: usize,
    rejected: BTreeMap<String, usize>,
}

impl Totals {
    /// Returns what was wrong with a reply, to list it.
    fn add(&mut self, english: &str, korean: &str, squads: &MatchRoster) -> String {
        let named = named(english, squads);
        self.rows += 1;
        let mut notes = String::new();
        for (name, spelled) in &named.spellings {
            self.names += 1;
            if korean.contains(spelled) {
                self.names_right += 1;
            } else {
                let _ = write!(notes, " {name} is not {spelled}.");
            }
        }
        let spoken = digits(english);
        if !spoken.is_empty() {
            self.numbers += 1;
            if spoken == digits(korean) {
                self.numbers_kept += 1;
            } else {
                notes.push_str(" Numbers differ.");
            }
        }
        let failed = korean.starts_with('(').then(|| korean.to_owned());
        let rejected = checked(korean, &named, Some(squads)).err();
        if let Some(why) = failed.or(rejected.map(|why| format!("{why:?}"))) {
            let _ = write!(notes, " {why}.");
            *self.rejected.entry(why).or_default() += 1;
        }
        notes
    }
}

fn cell(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

#[tokio::test]
#[ignore = "needs oMLX, and replaces the review sheet"]
async fn sheet() {
    let config = config::load().expect("no local config");
    let omlx = Omlx::new(Address::default(), config.omlx_key.as_ref());
    let (squads, game) = (full(HELD_OUT), game(HELD_OUT));
    let path = |name: &str| root(FOLDER).join(name);
    assert!(
        !path("review.csv").exists(),
        "the owner may have filled in the sheet"
    );
    fs::create_dir_all(root(FOLDER)).unwrap();
    let boxes = ["meaning", "names", "score", "negation"];
    let boxes = ["A", "B"].map(|side| boxes.map(|name| format!("{side} {name}")).join(","));
    // Numbers opens a CSV as UTF-8 only with this mark.
    let mut sheet = format!("\u{feff}row,english,A,B,{},notes\n", boxes.join(","));
    let mut key = String::from("row,part,caption,A,B\n");
    let mut notes = String::new();
    let mut totals: BTreeMap<(&str, &str), Totals> = BTreeMap::new();
    let mut translations = Vec::new();
    for (number, row) in rows().into_iter().enumerate() {
        let spellings = named(&row.english, &squads).spellings;
        let prompt = prompt(&row.english, &row.earlier, &spellings, Some(&game));
        // One at a time, because sharing the model can change its answers.
        let hy = translate(&omlx, TRANSLATION_MODEL, &prompt).await;
        // The pairs compare the English, so only Hy-MT3 writes them.
        let other = match row.part {
            "caption" => Some(translate(&omlx, NAME_MODEL, &prompt).await),
            _ => None,
        };
        for (model, korean) in [("Hy-MT3", Some(&hy)), ("Qwen4", other.as_ref())] {
            let Some(korean) = korean else { continue };
            let short = row.english.split_whitespace().count() <= 3;
            let part = if row.part == "caption" && short {
                "short caption"
            } else {
                row.part
            };
            let wrong = totals
                .entry((part, model))
                .or_default()
                .add(&row.english, korean, &squads);
            if !wrong.is_empty() {
                let _ = writeln!(notes, "- {} {} {model}:{wrong}", row.part, row.caption);
            }
        }
        println!("{number:3} {} | {hy} | {other:?}", row.english);
        translations.push((number, row, hy, other));
    }
    // A pair is one row, with the same English shown for both.
    let mut review = Vec::new();
    let mut all = translations.into_iter();
    while let Some((_, row, hy, other)) = all.next() {
        review.push(match other {
            Some(other) => (
                row.part,
                row.caption,
                row.english,
                [("Hy-MT3", hy), ("Qwen4", other)],
            ),
            None => {
                let (_, corrected, after, _) = all.next().unwrap();
                let sides = [("original", hy), ("corrected", after)];
                ("pair", row.caption, corrected.english, sides)
            }
        });
    }
    for (at, (part, caption, english, mut sides)) in review.into_iter().enumerate() {
        // Mixes the order without a pattern to learn, and the same way each time.
        let mixed = (at as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66;
        if mixed.count_ones() % 2 == 1 {
            sides.reverse();
        }
        let [a, b] = sides;
        let row = at + 1;
        let _ = writeln!(
            sheet,
            "{row},{},{},{},,,,,,,,,",
            cell(&english),
            cell(&a.1),
            cell(&b.1)
        );
        let _ = writeln!(key, "{row},{part},{caption},{},{}", a.0, b.0);
    }
    let mut counts = String::from(
        "| Rows | Model | Count | Listed names spelled as listed | Rows with digits that kept them | Failed a check |\n\
         |---|---|---:|---:|---:|---|\n",
    );
    for ((part, model), t) in &totals {
        let rejected: Vec<_> = t
            .rejected
            .iter()
            .map(|(why, n)| format!("{n} {why}"))
            .collect();
        let rejected = if rejected.is_empty() {
            "0".into()
        } else {
            rejected.join(", ")
        };
        let _ = writeln!(
            counts,
            "| {part} | {model} | {} | {} of {} | {} of {} | {rejected} |",
            t.rows, t.names_right, t.names, t.numbers_kept, t.numbers
        );
    }
    println!("{counts}\n{notes}");
    fs::write(path("review.csv"), sheet).unwrap();
    fs::write(path("key.csv"), key).unwrap();
    fs::write(path("counts.md"), format!("{counts}\n{notes}")).unwrap();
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
