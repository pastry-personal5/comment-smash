//! The prototype's approach, as the baseline: one request per phrase, sent when the phrase ends.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio::time::Instant;

use crate::adapters::omlx::{Error, Omlx, failure};
use crate::adapters::rolling::Rolling;
use crate::app::session::{Pending, Recognition, Recognized, Recognizer};
use crate::app::settings::{MODEL, Transcription};
use crate::domain::audio::{Audio, Interval};
use crate::domain::names::fold;
use crate::domain::session::Failure;

#[allow(dead_code)]
#[path = "../../assets/archive/prototype/src/gui/phrase.rs"]
mod phrase;

const DEADLINE: Duration = Duration::from_secs(120);
/// Audio on each side of a cut that shows whether the sentence carries on across it.
const SEAM: usize = 2 * phrase::SAMPLE_RATE;
/// Most words a cut can swallow.
const MOST_LOST: usize = 2;

pub struct Phrases {
    pub omlx: Arc<Omlx>,
    /// Checks the service the same way for every run.
    pub check: Rolling,
}

struct Ready {
    phrase: phrase::Phrase,
    interval: Interval,
    at: Instant,
}

impl Recognizer for Phrases {
    fn check(&self, settings: &Transcription) -> Pending<Result<(), Failure>> {
        self.check.check(settings)
    }

    fn start(&self, _: u64, _: &Transcription) -> Recognition {
        let (audio, input) = mpsc::channel(64);
        let (sender, results) = mpsc::unbounded_channel();
        let (ready, phrases) = mpsc::unbounded_channel();
        tokio::spawn(collect(input, ready));
        tokio::spawn(transcribe(self.omlx.clone(), phrases, sender));
        Recognition { audio, results }
    }
}

async fn collect(mut input: mpsc::Receiver<Audio>, ready: mpsc::UnboundedSender<Ready>) {
    let mut pending = phrase::Phrases::default();
    let (mut heard, mut last_end) = (0, 0);
    let mut send = |phrase: phrase::Phrase, heard: u64| {
        // The detector does not say where a phrase was. This is close, and never overlaps.
        let start = heard.saturating_sub(phrase.audio.len() as u64);
        let interval = Interval::new(start.max(last_end).min(heard), heard);
        last_end = heard;
        let at = Instant::now();
        let _ = ready.send(Ready {
            phrase,
            interval,
            at,
        });
    };
    while let Some(audio) = input.recv().await {
        heard = audio.interval().end;
        let Audio::Frame { samples, .. } = audio else {
            continue;
        };
        for phrase in pending.push(&samples, phrase::DEFAULT_SENSITIVITY) {
            send(phrase, heard);
        }
    }
    if let Some(phrase) = pending.finish() {
        send(phrase, heard);
    }
}

async fn transcribe(
    omlx: Arc<Omlx>,
    mut phrases: mpsc::UnboundedReceiver<Ready>,
    results: mpsc::UnboundedSender<Recognized>,
) {
    let mut previous = (Vec::new(), String::new());
    while let Some(ready) = phrases.recv().await {
        let audio = ready.phrase.audio;
        let mut text = match request(&omlx, &audio, ready.at).await {
            Ok(text) => text,
            // The prototype skips the caption.
            Err(Error::Suppressed) => String::new(),
            Err(error) => {
                let _ = results.send(Recognized::Failed(failure(error)));
                return;
            }
        };
        if ready.phrase.after_cut && !text.is_empty() && !previous.1.is_empty() {
            let before: &Vec<i16> = &previous.0;
            let mut seam = before[before.len().saturating_sub(SEAM)..].to_vec();
            seam.extend(&audio[..audio.len().min(SEAM)]);
            if let Ok(seam) = request(&omlx, &seam, Instant::now()).await
                && let Some(joined) = join(&previous.1, &text, &seam)
            {
                text = joined;
            }
        }
        previous = (audio, text.clone());
        let interval = ready.interval;
        if results
            .send(Recognized::Reading { interval, text })
            .is_err()
        {
            return;
        }
    }
}

async fn request(omlx: &Omlx, audio: &[i16], ready: Instant) -> Result<String, Error> {
    let sent = Instant::now();
    let text = omlx.transcribe(MODEL, audio, DEADLINE).await;
    let result = text.as_ref().map_or_else(
        |error| format!("{error:?}"),
        |text| if text.is_empty() { "Empty" } else { "Text" }.to_owned(),
    );
    tracing::info!(
        behind_ms = (sent - ready).as_millis() as u64,
        duration_ms = sent.elapsed().as_millis() as u64,
        result,
        "recognition request"
    );
    text.map(|text| text.trim().to_owned())
}

/// Returns `after` as the continuation of `before` when the audio around their cut, transcribed
/// as `seam`, runs on between them. Copied from the prototype.
fn join(before: &str, after: &str, seam: &str) -> Option<String> {
    let last = fold(before.split_whitespace().last()?);
    let (first, rest) = after.split_once(' ').unwrap_or((after, ""));
    let first_key = fold(first);
    if last.is_empty() || first_key.is_empty() {
        return None;
    }
    let seam: Vec<_> = seam.split_whitespace().collect();
    for start in (0..seam.len()).filter(|i| fold(seam[*i]) == last) {
        let following = &seam[start + 1..];
        let Some(lost) = following
            .iter()
            .take(MOST_LOST + 1)
            .position(|word| fold(word) == first_key)
        else {
            continue;
        };
        if seam[start..=start + lost]
            .iter()
            .any(|word| word.ends_with(['.', '?', '!', '…']))
        {
            return None;
        }
        // The seam shows the first word's capitals in mid-sentence.
        let first = if following[lost].starts_with(char::is_lowercase) {
            first.to_lowercase()
        } else {
            first.to_owned()
        };
        let mut joined = following[..lost].to_vec();
        joined.extend([first.as_str(), rest]);
        return Some(joined.join(" ").trim_end().to_owned());
    }
    None
}

#[test]
fn joins_a_sentence_cut_in_two() {
    assert_eq!(
        join(
            "with Matz Sels at.",
            "Stretch and",
            "Sels at full stretch and"
        ),
        Some("full stretch and".into())
    );
    assert_eq!(join("Maguire clears.", "Wembley", "clears. Wembley"), None);
}
