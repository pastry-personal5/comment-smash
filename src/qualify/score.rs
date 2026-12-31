//! Scores saved runs. The rules are in the P1-M39 architecture plan.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::ops::AddAssign;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::Run;

const PROTOTYPE: &str = "assets/archive/prototype/data/epl-0000";
const HELD_OUT: &str = "epl-0006-hull-city-vs-liverpool";

#[derive(Deserialize)]
struct Transcript {
    transcription: Text,
}

#[derive(Deserialize)]
struct Text {
    text: String,
}

#[derive(Deserialize)]
struct Sheet {
    teams: Teams,
}

#[derive(Deserialize)]
struct Teams {
    home: Team,
    away: Team,
}

#[derive(Deserialize)]
struct Team {
    starting_xi: Vec<String>,
    substitutes: Vec<String>,
}

fn read<T: serde::de::DeserializeOwned>(path: &str) -> T {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    serde_saphyr::from_str(&fs::read_to_string(&path).unwrap()).unwrap()
}

fn transcript(path: &str) -> Vec<Word> {
    let transcript: Transcript = read(path);
    words(&transcript.transcription.text.replace("[unclear]", " "))
}

/// The reference transcript and team sheet of a recording.
fn reference(recording: &str) -> (Vec<Word>, HashSet<String>) {
    let (text, sheet) = if recording == HELD_OUT {
        (
            format!("data/epl-0006/output-text/{recording}-astra-6.3-high.yaml"),
            "data/epl-0006/input-text/hull-city-vs-liverpool.yaml".into(),
        )
    } else {
        let teams = match recording {
            "epl-0001" | "epl-0002" => "aston-villa-vs-leeds-united",
            "epl-0003" => "newcastle-united-vs-manchester-city",
            _ => panic!("no reference for {recording}"),
        };
        let astra = format!("openai-astra-6.3-high/{recording}--openai-astra-6.3-high.yaml");
        (
            format!("{PROTOTYPE}/output-text/{astra}"),
            format!("{PROTOTYPE}/input-text/{teams}.yaml"),
        )
    };
    let Teams { home, away } = read::<Sheet>(&sheet).teams;
    let players = [
        home.starting_xi,
        home.substitutes,
        away.starting_xi,
        away.substitutes,
    ];
    let names = words(&players.concat().join(" "))
        .into_iter()
        .map(|word| word.folded)
        // The O of O’Reilly is not a name.
        .filter(|name| name.len() > 1)
        .collect();
    (transcript(&text), names)
}

struct Word {
    /// As the archived scorer compares words.
    plain: String,
    /// Without accents.
    folded: String,
    capital: bool,
}

fn words(text: &str) -> Vec<Word> {
    text.split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| Word {
            plain: word.to_lowercase(),
            folded: fold(word),
            capital: word.starts_with(char::is_uppercase),
        })
        .collect()
}

/// Lowercase letters and digits only, without the accents found in players' names.
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter(|letter| letter.is_alphanumeric())
        .map(|letter| match letter {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ą' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'é' | 'è' | 'ê' | 'ë' | 'ę' | 'ě' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'ı' => 'i',
            'ñ' | 'ń' | 'ň' => 'n',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' => 'o',
            'ř' => 'r',
            'š' | 'ś' | 'ş' => 's',
            'ú' | 'ù' | 'û' | 'ü' | 'ů' => 'u',
            'ý' => 'y',
            'ž' | 'ź' | 'ż' => 'z',
            other => other,
        })
        .collect()
}

#[derive(Debug, Default, Clone, PartialEq)]
struct Counts {
    spoken: usize,
    substituted: usize,
    deleted: usize,
    inserted: usize,
    names_spoken: usize,
    names_shown: usize,
    names_correct: usize,
}

impl AddAssign for Counts {
    fn add_assign(&mut self, other: Self) {
        self.spoken += other.spoken;
        self.substituted += other.substituted;
        self.deleted += other.deleted;
        self.inserted += other.inserted;
        self.names_spoken += other.names_spoken;
        self.names_shown += other.names_shown;
        self.names_correct += other.names_correct;
    }
}

impl Counts {
    fn row(&self) -> String {
        let percent = |part, whole| 100.0 * part as f32 / whole as f32;
        let edits = self.substituted + self.deleted + self.inserted;
        format!(
            "{:6.2} {:5} {:4} {:4} {:4} | {:5.1} {:5.1} {:4}/{:3}/{:3}",
            percent(edits, self.spoken),
            self.spoken,
            self.substituted,
            self.deleted,
            self.inserted,
            percent(self.names_correct, self.names_shown),
            percent(self.names_correct, self.names_spoken),
            self.names_correct,
            self.names_shown,
            self.names_spoken,
        )
    }
}

/// Aligns with the fewest edits, and then the most matches, like the archived scorer.
fn count(spoken: &[Word], shown: &[Word], names: &HashSet<String>) -> Counts {
    let columns = shown.len() + 1;
    // Edits, and matches counted down so that more of them sorts first.
    let mut costs = vec![(0_i32, 0_i32); (spoken.len() + 1) * columns];
    for row in 0..=spoken.len() {
        for column in 0..columns {
            let at = row * columns + column;
            let edit = |(edits, matches)| (edits + 1, matches);
            costs[at] = match (row, column) {
                (0, 0) => (0, 0),
                (0, _) => edit(costs[at - 1]),
                (_, 0) => edit(costs[at - columns]),
                _ => {
                    let before = costs[at - columns - 1];
                    let paired = if spoken[row - 1].plain == shown[column - 1].plain {
                        (before.0, before.1 - 1)
                    } else {
                        edit(before)
                    };
                    paired
                        .min(edit(costs[at - columns]))
                        .min(edit(costs[at - 1]))
                }
            };
        }
    }
    let is_name = |word: &Word| word.capital && names.contains(&word.folded);
    let mut counts = Counts {
        spoken: spoken.len(),
        names_spoken: spoken.iter().filter(|word| is_name(word)).count(),
        ..Counts::default()
    };
    let (mut row, mut column) = (spoken.len(), shown.len());
    while row > 0 || column > 0 {
        let at = row * columns + column;
        let (edits, matches) = costs[at];
        if row > 0 && column > 0 {
            let (said, read) = (&spoken[row - 1], &shown[column - 1]);
            let same = said.plain == read.plain;
            let step = if same { (0, -1) } else { (1, 0) };
            let before = costs[at - columns - 1];
            if (before.0 + step.0, before.1 + step.1) == (edits, matches) {
                counts.substituted += usize::from(!same);
                if is_name(said) || is_name(read) {
                    counts.names_shown += 1;
                    let correct = is_name(said) && said.folded == read.folded;
                    counts.names_correct += usize::from(correct);
                }
                (row, column) = (row - 1, column - 1);
                continue;
            }
        }
        if row > 0 && costs[at - columns] == (edits - 1, matches) {
            counts.deleted += 1;
            row -= 1;
        } else {
            counts.inserted += 1;
            column -= 1;
            counts.names_shown += usize::from(is_name(&shown[column]));
        }
    }
    counts
}

/// How often words already on screen changed or went away.
fn revisions(run: &Run) -> usize {
    let mut before: Vec<String> = Vec::new();
    let mut revised = 0;
    for (_, closed, confirmed, provisional) in &run.changes {
        let captions = run.captions[..*closed].iter();
        let text: Vec<&str> = captions
            .map(|(_, text, _)| text.as_str())
            .chain([confirmed.as_str(), provisional.as_str()])
            .collect();
        let now: Vec<_> = words(&text.join(" "))
            .into_iter()
            .map(|word| word.plain)
            .collect();
        revised += usize::from(!now.starts_with(&before));
        before = now;
    }
    revised
}

#[test]
#[ignore = "needs saved runs"]
fn score() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/p1-m39");
    let mut paths: Vec<PathBuf> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
        .collect();
    paths.sort();
    let mut totals: BTreeMap<String, Counts> = BTreeMap::new();
    println!(
        "{:44} {:>6} {:>5} {:>4} {:>4} {:>4} | {:>5} {:>5} right/shown/said",
        "run", "WER%", "words", "sub", "del", "ins", "prec", "rec"
    );
    let mut timing = Vec::new();
    for path in paths {
        let run: Run = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let mut waits: Vec<u64> = run.requests.iter().map(|request| request.0).collect();
        let mut took: Vec<u64> = run.requests.iter().map(|request| request.1).collect();
        waits.sort_unstable();
        took.sort_unstable();
        let share = |sorted: &[u64], percent: usize| sorted[(sorted.len() - 1) * percent / 100];
        let odd = run.requests.iter().filter(|request| request.2 != "Text");
        let shown: usize = run.captions.iter().map(|c| words(&c.1).len()).sum();
        let unsure = run.captions.iter().filter(|caption| !caption.2);
        let unsure: usize = unsure.map(|c| words(&c.1).len()).sum();
        timing.push(format!(
            "{name:44} {:5} {:5} | {:5} {:5} | {:5} {:5} | {:6} {:6} | {:5.1}% {:5.1}",
            run.requests.len(),
            odd.count(),
            share(&waits, 95),
            share(&waits, 100),
            share(&took, 50),
            share(&took, 95),
            run.missed_ms,
            run.finish_ms,
            100.0 * unsure as f32 / shown.max(1) as f32,
            revisions(&run) as f32 * 60_000.0 / run.played_ms as f32,
        ));
        // A run that was stopped early cannot be compared with the whole reference.
        if run.stopped {
            continue;
        }
        let (spoken, names) = reference(&run.recording);
        let text: Vec<&str> = run.captions.iter().map(|c| c.1.as_str()).collect();
        let counts = count(&spoken, &words(&text.join(" ")), &names);
        println!("{name:44} {}", counts.row());
        *totals.entry(run.recognizer).or_default() += counts;
    }
    for (recognizer, counts) in totals {
        println!("{:44} {}", format!("all--{recognizer}"), counts.row());
    }
    println!(
        "\n{:44} {:>5} {:>5} | wait p95/max | took p50/p95 | missed finish | unsure revisions/min",
        "run (ms)", "sent", "odd"
    );
    timing.iter().for_each(|line| println!("{line}"));
}

#[test]
fn counts_words_and_names() {
    let names = HashSet::from(["munoz".into(), "isak".into(), "hall".into()]);
    let spoken = words("Muñoz to Isak, and Hall clears down the hall.");
    let shown = words("Munoz to Isaac, and clears it down the hall. Isak");
    let counts = count(&spoken, &shown, &names);
    assert_eq!(
        counts,
        Counts {
            spoken: 9,
            substituted: 2,
            deleted: 1,
            inserted: 2,
            names_spoken: 3,
            names_shown: 3,
            names_correct: 1,
        }
    );
}

#[test]
fn agrees_with_the_archived_scorer() {
    let (spoken, names) = reference("epl-0001");
    let shown = transcript(&format!(
        "{PROTOTYPE}/output-text/cohere-test/epl-0001--1.yaml"
    ));
    let counts = count(&spoken, &shown, &names);
    let edits = counts.substituted + counts.deleted + counts.inserted;
    assert_eq!((counts.spoken, edits), (1524, 188));
}
