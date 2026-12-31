//! Plays recordings through the real recognizer. Needs oMLX, so it runs only when asked:
//!
//! `COMMENT_SMASH_WAV=<file.wav> cargo test -- --ignored --nocapture qualify`

use std::sync::Arc;

use tokio::time::Instant;

use crate::adapters::{config, omlx::Omlx, replay::Replay, rolling::Rolling};
use crate::app::session::{Session, Sessions};
use crate::app::status::Status;
use crate::domain::audio::SAMPLE_RATE;
use crate::domain::session::{AudioSource, Outcome, State};

#[tokio::test]
#[ignore = "needs oMLX and a recording"]
async fn qualify() {
    let path = std::env::var_os("COMMENT_SMASH_WAV").expect("COMMENT_SMASH_WAV is not set");
    let config = config::load().expect("no local config");
    let omlx = Arc::new(Omlx::new(config.omlx_key.as_deref()));
    let (mut status, reporter) = Status::new(omlx.clone());
    let replay = Replay { path: path.into() };
    let sessions = Sessions::new(Arc::new(replay), Arc::new(Rolling::new(omlx, reporter)));
    let Session {
        stop: _stop,
        mut snapshots,
        work,
    } = sessions.start(AudioSource::SystemAudio);
    tokio::spawn(work);
    let mut began = Instant::now();
    let mut listening = false;
    let mut shown = String::new();
    while snapshots.changed().await.is_ok() {
        let snapshot = snapshots.borrow_and_update();
        if snapshot.state == State::Listening && !listening {
            listening = true;
            began = Instant::now();
        }
        if let Some(tail) = &snapshot.tail {
            let line = format!("{} | {}", tail.confirmed, tail.provisional);
            if line != shown {
                println!("{:7.2}  {line}", began.elapsed().as_secs_f32());
                shown = line;
            }
        }
    }
    let last = snapshots.borrow();
    status.collect();
    let average = status.transcription.average(status.now(), status.now());
    println!(
        "\n--- mean response {average:?}, problems {:?}",
        status.problems.list
    );
    for caption in &last.captions {
        let start = caption.start as f32 / SAMPLE_RATE as f32;
        let gap = caption.gap_before.unwrap_or(0);
        let mark = if caption.confirmed { ' ' } else { '?' };
        println!("{start:7.1} {mark} {gap:5} {}", caption.text);
    }
    assert_eq!(last.state, State::Ended(Outcome::Stopped));
}
