//! Plays recordings through the real recognizer. Needs oMLX, so it runs only when asked:
//!
//! `COMMENT_SMASH_WAV=<file.wav> cargo test -- --ignored --nocapture qualify::replay`
//!
//! `COMMENT_SMASH_RUN` picks `phrases`, `fixed-6`, `rolling-6` or `rolling-12`.
//! `COMMENT_SMASH_STOP` stops after that many seconds. `COMMENT_SMASH_SAVE` names a folder to
//! save the run in, for `qualify::score::score`.

mod phrases;
mod score;

use std::env;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::time::{Instant, sleep};

use crate::adapters::rolling::Rolling;
use crate::adapters::{config, omlx::Omlx, replay::Replay};
use crate::app::session::{Recognizer, Session, Sessions};
use crate::app::settings::{Address, MODEL, Transcription};
use crate::app::status::{ModelService, Reporter, Status};
use crate::domain::audio::SAMPLE_RATE;
use crate::domain::session::{AudioSource, Outcome, State};
use phrases::Phrases;

#[derive(Serialize, Deserialize)]
struct Run {
    recording: String,
    recognizer: String,
    model: String,
    omlx: String,
    stopped: bool,
    played_ms: u64,
    /// From the end of the audio, or Stop, to the last caption.
    finish_ms: u64,
    missed_ms: u64,
    /// How long each request waited, how long it took, and its result.
    requests: Vec<(u64, u64, String)>,
    /// Start in milliseconds, text, and whether it was confirmed.
    captions: Vec<(u64, String, bool)>,
    /// Milliseconds since the audio began, then the text on screen: how many finished captions,
    /// and the confirmed and provisional parts of the open one.
    changes: Vec<(u64, usize, String, String)>,
}

fn recognizer(
    name: &str,
    omlx: Arc<Omlx>,
    reporter: Reporter,
) -> (Arc<dyn Recognizer>, Transcription) {
    let rolling = Rolling::new(omlx.clone(), reporter);
    let (window_seconds, interval_seconds) = match name {
        "phrases" => {
            let check = rolling;
            return (Arc::new(Phrases { omlx, check }), Transcription::default());
        }
        "fixed-6" => (6, 6),
        "rolling-6" => (6, 1),
        "rolling-12" => (12, 1),
        _ => panic!("unknown run {name}"),
    };
    let settings = Transcription {
        model: MODEL.into(),
        window_seconds,
        interval_seconds,
    };
    (Arc::new(rolling), settings)
}

/// Keeps the session's log in memory, to read how requests went.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
#[ignore = "needs oMLX and a recording"]
async fn replay() {
    let path = PathBuf::from(env::var_os("COMMENT_SMASH_WAV").expect("COMMENT_SMASH_WAV not set"));
    let name = env::var("COMMENT_SMASH_RUN").unwrap_or("rolling-12".into());
    let stop_after = env::var("COMMENT_SMASH_STOP").ok();
    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_writer(move || writer.clone())
        .finish();
    let _logging = tracing::subscriber::set_default(subscriber);

    let config = config::load().expect("no local config");
    let omlx = Arc::new(Omlx::new(Address::default(), config.omlx_key.as_ref()));
    let (_status, reporter) = Status::new(omlx.clone());
    let version = omlx.status().await.expect("no answer from oMLX").version;
    let recording = path.file_stem().unwrap().to_string_lossy().into_owned();
    let (recognizer, settings) = recognizer(&name, omlx, reporter);
    let sessions = Sessions::new(Arc::new(Replay { path }), recognizer);
    let Session {
        stop,
        mut snapshots,
        work,
    } = sessions.start(AudioSource::SystemAudio, settings);
    tokio::spawn(work);

    let limit = stop_after.as_ref().map_or(Duration::MAX, |seconds| {
        Duration::from_secs_f32(seconds.parse().unwrap())
    });
    let mut stop = Some(stop);
    let mut began: Option<Instant> = None;
    let mut ending = None;
    let mut changes: Vec<(u64, usize, String, String)> = Vec::new();
    loop {
        let left = began.map_or(limit, |began| limit.saturating_sub(began.elapsed()));
        tokio::select! {
            changed = snapshots.changed() => if changed.is_err() { break },
            () = sleep(left), if stop.is_some() && began.is_some() => {
                stop = None;
                ending = Some(Instant::now());
                continue;
            }
        }
        let snapshot = snapshots.borrow_and_update();
        match snapshot.state {
            State::Listening => _ = began.get_or_insert_with(Instant::now),
            State::Finishing => _ = ending.get_or_insert_with(Instant::now),
            _ => {}
        }
        let Some(began) = began else { continue };
        let (confirmed, provisional) = snapshot
            .tail
            .as_ref()
            .map(|tail| (tail.confirmed.clone(), tail.provisional.clone()))
            .unwrap_or_default();
        let change = (
            began.elapsed().as_millis() as u64,
            snapshot.captions.len(),
            confirmed,
            provisional,
        );
        let same = |last: &(u64, usize, String, String)| {
            (last.1, &last.2, &last.3) == (change.1, &change.2, &change.3)
        };
        if !changes.last().is_some_and(same) {
            println!("{:7} {:4}  {} | {}", change.0, change.1, change.2, change.3);
            changes.push(change);
        }
    }
    let ended = Instant::now();
    let last = snapshots.borrow().clone();
    let (began, ending) = (began.expect("never started"), ending.unwrap_or(ended));

    let log = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    let mut requests = Vec::new();
    let mut missed_ms = 0;
    for line in log.lines() {
        let line: Value = serde_json::from_str(line).unwrap();
        let fields = &line["fields"];
        let number = |name: &str| fields[name].as_u64().unwrap();
        match fields["message"].as_str() {
            Some("recognition request") => {
                let result = fields["result"].as_str().unwrap().to_owned();
                requests.push((number("behind_ms"), number("duration_ms"), result));
            }
            Some("audio missed") => missed_ms += number("missed_ms"),
            _ => {}
        }
    }
    let captions = last.captions.iter().map(|caption| {
        let start = caption.start * 1000 / SAMPLE_RATE;
        (start, caption.text.to_string(), caption.confirmed)
    });
    let run = Run {
        recording,
        recognizer: name,
        model: MODEL.into(),
        omlx: version,
        stopped: stop_after.is_some(),
        played_ms: (ending - began).as_millis() as u64,
        finish_ms: (ended - ending).as_millis() as u64,
        missed_ms,
        requests,
        captions: captions.collect(),
        changes,
    };
    println!("\n{:?}, finished in {} ms", last.state, run.finish_ms);
    println!("missed {missed_ms} ms in {} requests", run.requests.len());
    for (start, text, confirmed) in &run.captions {
        let mark = if *confirmed { ' ' } else { '?' };
        println!("{start:7} {mark} {text}");
    }
    if let Some(folder) = env::var_os("COMMENT_SMASH_SAVE") {
        let stop = stop_after.map_or(String::new(), |at| format!("--stop-{at}"));
        let file = format!("{}--{}{stop}.json", run.recording, run.recognizer);
        // One line for each change keeps the file readable.
        let text = serde_json::to_string(&run).unwrap();
        let text = text.replace("],[", "],\n[") + "\n";
        fs::write(PathBuf::from(folder).join(file), text).unwrap();
    }
    assert_eq!(last.state, State::Ended(Outcome::Stopped));
}
