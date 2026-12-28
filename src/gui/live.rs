use crate::{
    capture,
    correct::{MIN_SIMILARITY, fold, similarity},
    credentials::{CREDENTIAL_ID, KeyResolver},
    phrase::{self, Phrases},
};
use alt_ai::{
    Client, ConnectorConfig, CredentialRef, Event, FileTranscriptionOptions, FinalStatus, Limits,
    OmlxConfig, Profile,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    time::Duration,
};
use tokio::sync::{mpsc, oneshot};

/// Fast speech stays well below this. Longer replies are the model repeating itself.
const MAX_BYTES_PER_SECOND: usize = 40;
/// Audio on each side of a cut that shows whether the sentence carries on across it.
const SEAM_SAMPLES: usize = 2 * phrase::SAMPLE_RATE;
/// Most words a cut can swallow.
const MAX_LOST_WORDS: usize = 2;
/// A reply repeating this many words of the name list in order copied it from the prompt.
const COPIED_WORDS: usize = 6;

#[derive(Debug, Clone)]
pub enum Update {
    Listening,
    Caption {
        text: String,
        /// The text carries on the previous caption's sentence.
        joins: bool,
    },
    /// The session ended. Always the last update.
    Finished(Result<(), String>),
}

/// Transcribes the default input phrase by phrase, hinting the expected names.
pub async fn run(
    names: Arc<[String]>,
    sensitivity: Arc<AtomicU8>,
    mut stop: oneshot::Receiver<()>,
    updates: mpsc::UnboundedSender<Update>,
) -> Result<(), String> {
    let transcriber = Transcriber::new(names)?;
    // Half a second of silence reports server problems and loads the model before recording.
    let silence = [0; phrase::SAMPLE_RATE / 2];
    tokio::select! {
        biased;
        _ = &mut stop => return Ok(()),
        ready = transcriber.request(&silence, false) => ready?,
    };

    let (samples_tx, mut samples) = mpsc::channel(64);
    let (errors_tx, mut errors) = mpsc::channel(1);
    let stream = capture::start(samples_tx, errors_tx)?;
    let _ = updates.send(Update::Listening);

    // Collecting continues while a phrase is transcribed. Dropping the stream closes `samples`.
    let (phrases_tx, mut phrases) = mpsc::unbounded_channel();
    let collect = async move {
        let mut pending = Phrases::default();
        while let Some(chunk) = samples.recv().await {
            for phrase in pending.push(&chunk, sensitivity.load(Ordering::Relaxed)) {
                let _ = phrases_tx.send(phrase);
            }
        }
        if let Some(phrase) = pending.finish() {
            let _ = phrases_tx.send(phrase);
        }
        Ok(())
    };
    let transcribe = async {
        let mut previous = (Vec::new(), String::new());
        while let Some(phrase) = phrases.recv().await {
            let mut text = transcriber.transcribe(&phrase.audio).await?;
            let mut joins = false;
            if phrase.after_cut && !text.is_empty() && !previous.1.is_empty() {
                let (before, after) = (&previous.0, &phrase.audio);
                let mut seam = before[before.len().saturating_sub(SEAM_SAMPLES)..].to_vec();
                seam.extend(&after[..after.len().min(SEAM_SAMPLES)]);
                // Without this reply the captions stay separate, as they are after a pause.
                if let Ok(Some(seam)) = transcriber.request(&seam, true).await
                    && let Some(joined) = join(&previous.1, &text, &seam)
                {
                    text = joined;
                    joins = true;
                }
            }
            previous = (phrase.audio, text.clone());
            if !text.is_empty() {
                let _ = updates.send(Update::Caption { text, joins });
            }
        }
        Ok::<_, String>(())
    };
    let work = async { tokio::try_join!(collect, transcribe).map(|_| ()) };
    tokio::pin!(work);

    let closed = || "The audio input closed unexpectedly.".to_string();
    tokio::select! {
        biased;
        error = errors.recv() => return Err(error.unwrap_or_else(closed)),
        _ = &mut stop => {}
        result = &mut work => return result.and_then(|()| Err(closed())),
    }
    drop(stream);
    work.await
}

struct Transcriber {
    client: Client,
    profile: Profile,
    names: Arc<[String]>,
}

impl Transcriber {
    fn new(names: Arc<[String]>) -> Result<Self, String> {
        let mut limits = Limits {
            startup: Duration::from_secs(90),
            no_progress: Duration::from_secs(90),
            ..Limits::default()
        };
        limits.wall_time.default = Duration::from_secs(120);
        Ok(Self {
            client: Client::with_credentials(Arc::new(KeyResolver::load()?)),
            profile: Profile {
                id: "comment-smash-live-gui".into(),
                revision: 2,
                model: "Qwen3-ASR-1.7B-bf16".into(),
                config: ConnectorConfig::Omlx(OmlxConfig {
                    credential: Some(CredentialRef(CREDENTIAL_ID.into())),
                    ..OmlxConfig::default()
                }),
                limits,
            },
            names,
        })
    }

    async fn transcribe(&self, phrase: &[i16]) -> Result<String, String> {
        let hinted = self.request(phrase, true).await;
        if let Ok(Some(text)) = &hinted
            && !only_names(text, &self.names)
        {
            return Ok(text.clone());
        }
        let plain = self.request(phrase, false).await?.unwrap_or_default();
        Ok(match hinted {
            // A lone name is common in commentary. Keep it if the audio alone sounds like it.
            Ok(Some(text)) if similarity(&plain, &text) >= MIN_SIMILARITY => text,
            // Crowd noise makes the model copy the names, then answer with a word like "Oh."
            Ok(None) if words(&plain).len() <= 1 => String::new(),
            _ => plain,
        })
    }

    /// Returns no text when the model copied the names or ran away. Both can take many seconds
    /// and block later phrases, so they are stopped while the reply streams.
    async fn request(&self, samples: &[i16], hint_names: bool) -> Result<Option<String>, String> {
        let mut options = FileTranscriptionOptions::default();
        options.language = Some("en".into());
        options.prompt = hint_names.then(|| self.names.join(", "));
        let operation = self
            .client
            .transcribe_file(self.profile.clone(), phrase::wav(samples), options)
            .await
            .map_err(|e| format!("Cannot reach oMLX: {e}"))?;
        let max_bytes = 60 + MAX_BYTES_PER_SECOND * samples.len() / phrase::SAMPLE_RATE;
        let unusable =
            |text: &str| text.len() > max_bytes || hint_names && copies_names(text, &self.names);
        let mut events = operation.events().map_err(|e| e.to_string())?;
        let mut text = String::new();
        while let Some(event) = events.recv().await {
            if let Event::Text(delta) = event {
                text.push_str(&delta);
                if unusable(&text) {
                    operation.cancel().await;
                    return Ok(None);
                }
            }
        }
        let outcome = operation.result().await;
        if outcome.status != FinalStatus::Completed {
            return Err(format!(
                "oMLX transcription ended ({:?}): {:?}",
                outcome.status, outcome.diagnostics
            ));
        }
        let text = outcome.text.trim();
        Ok((!unusable(text)).then(|| text.to_owned()))
    }
}

/// Returns `after` as the continuation of `before` when the audio around their cut, transcribed
/// as `seam`, runs on between them. Restores words lost at the cut.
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
            .take(MAX_LOST_WORDS + 1)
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

fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(fold)
        .filter(|word| !word.is_empty())
        .collect()
}

fn copies_names(text: &str, names: &[String]) -> bool {
    let list = words(&names.join(" "));
    words(text)
        .windows(COPIED_WORDS)
        .any(|run| list.windows(COPIED_WORDS).any(|part| part == run))
}

fn only_names(text: &str, names: &[String]) -> bool {
    let list = words(&names.join(" "));
    let text = words(text);
    !text.is_empty() && text.iter().all(|word| list.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> Arc<[String]> {
        [
            "Senne Lammens",
            "Noussair Mazraoui",
            "Youri Tielemans",
            "Joshua Zirkzee",
            "Nikola Milenković",
            "Ola Aina",
        ]
        .map(String::from)
        .into()
    }

    #[test]
    fn detects_a_copied_name_list() {
        let names = names();
        let copied = "Senne Lammens, Noussair Mazraoui, Youri Tielemans, Joshua";
        assert!(copies_names(copied, &names));
        assert!(!copies_names(
            "Tielemans to Mazraoui, then Zirkzee.",
            &names
        ));
        assert!(only_names("Ola Aina.", &names));
        assert!(!only_names("Aina crosses.", &names));
        assert!(!only_names("", &names));
    }

    #[test]
    fn joins_a_sentence_cut_in_two() {
        let join = |before, after, seam| join(before, after, seam);
        assert_eq!(
            join(
                "the byline where he.",
                "Cuts it back.",
                "byline where he cuts it"
            ),
            Some("cuts it back.".into())
        );
        // A word lost at the cut comes back, and names keep their capital.
        assert_eq!(
            join(
                "with Matz Sels at.",
                "Stretch and",
                "Sels at full stretch and"
            ),
            Some("full stretch and".into())
        );
        assert_eq!(
            join("a pass to.", "Mainoo.", "a pass to Mainoo"),
            Some("Mainoo.".into())
        );
        // A real sentence end, and a seam that does not match, stay separate.
        assert_eq!(join("Maguire clears.", "Wembley", "clears. Wembley"), None);
        assert_eq!(join("Maguire clears.", "Wembley", "something else"), None);
    }

    #[tokio::test]
    #[ignore = "needs the local oMLX server and its API key"]
    async fn hears_names_through_omlx() {
        let file = std::env::temp_dir().join(format!("comment-smash-{}.wav", std::process::id()));
        let spoken = "Tielemans to Mazraoui, and Milenkovic clears it away from Zirkzee.";
        let status = std::process::Command::new("/usr/bin/say")
            .args(["-v", "Samantha", "--file-format=WAVE"])
            .args(["--data-format=LEI16@16000", "-o"])
            .arg(&file)
            .arg(spoken)
            .status();
        assert!(status.unwrap().success());
        let bytes = std::fs::read(&file).unwrap();
        std::fs::remove_file(&file).unwrap();
        let data = bytes.windows(4).position(|w| w == b"data").unwrap() + 8;
        let samples: Vec<_> = bytes[data..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| i16::from_le_bytes(*pair))
            .collect();
        let text = Transcriber::new(names())
            .unwrap()
            .transcribe(&samples)
            .await;
        let text = text.unwrap();
        for name in ["Tielemans", "Mazraoui", "Zirkzee"] {
            assert!(text.contains(name), "{text}");
        }
    }

    #[tokio::test]
    #[ignore = "needs the local oMLX server and the untracked match recordings"]
    async fn captions_a_faint_noisy_recording() {
        // Crowd noise 73 seconds in makes the model repeat "Oh" until it is stopped.
        const BYTES_PER_SECOND: usize = 48_000 * 2;
        let bytes = std::fs::read("data/epl-0000/input-audio/epl-0001.wav").unwrap();
        let clip = &bytes[44 + 480 * BYTES_PER_SECOND..][..90 * BYTES_PER_SECOND];
        let samples: Vec<_> = clip
            .as_chunks::<6>()
            .0
            .iter()
            .map(|three| {
                let sample = |i| i32::from(i16::from_le_bytes([three[i], three[i + 1]]));
                ((sample(0) + sample(2) + sample(4)) / 3) as i16
            })
            .collect();
        let heard = ["Emiliano Buendía", "Ao Tanaka", "Aaron Wan-Bissaka"].map(String::from);
        let transcriber =
            Transcriber::new(heard.into_iter().chain(names().iter().cloned()).collect());
        let transcriber = transcriber.unwrap();
        let started = std::time::Instant::now();
        let runaway = &samples[73 * phrase::SAMPLE_RATE..81 * phrase::SAMPLE_RATE];
        assert_eq!(transcriber.request(runaway, false).await, Ok(None));
        println!("runaway stopped after {:.1?}", started.elapsed());

        let mut phrases = Phrases::default();
        let mut done = phrases.push(&samples, phrase::DEFAULT_SENSITIVITY);
        done.extend(phrases.finish());
        let mut text = String::new();
        for phrase in done {
            let started = std::time::Instant::now();
            let caption = transcriber.transcribe(&phrase.audio).await.unwrap();
            println!("{:.1?} {caption}", started.elapsed());
            assert!(started.elapsed() < Duration::from_secs(5), "{caption}");
            text = text + " " + &caption;
        }
        assert!(words(&text).len() > 80, "{text}");
        assert!(text.contains("Tanaka"), "{text}");
    }
}
