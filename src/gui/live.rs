use crate::{
    capture,
    correct::fold,
    credentials::{CREDENTIAL_ID, KeyResolver},
    phrase::{self, Phrases},
};
use alt_ai::{
    Client, ConnectorConfig, CredentialRef, Event, FileTranscriptionOptions, FinalStatus, Limits,
    OmlxConfig, Profile,
};
use serde::Deserialize;
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    time::Duration,
};
use tokio::sync::{mpsc, oneshot};

pub const DEFAULT_MODEL: &str = "cohere-transcribe-2.0-bf16";

/// Fast speech stays well below this. Longer replies are the model repeating itself.
const MAX_BYTES_PER_SECOND: usize = 40;
/// Audio on each side of a cut that shows whether the sentence carries on across it.
const SEAM_SAMPLES: usize = 2 * phrase::SAMPLE_RATE;
/// Most words a cut can swallow.
const MAX_LOST_WORDS: usize = 2;

#[derive(Debug, Clone)]
pub enum Update {
    Listening,
    Transcribing,
    Transcribed {
        /// Empty when the model produced no usable caption.
        text: String,
        /// The text carries on the previous caption's sentence.
        joins: bool,
    },
    /// The session ended. Always the last update.
    Finished(Result<(), String>),
}

/// Transcribes the selected source phrase by phrase.
pub async fn run(
    source: capture::Source,
    model: String,
    sensitivity: Arc<AtomicU8>,
    mut stop: oneshot::Receiver<()>,
    updates: mpsc::UnboundedSender<Update>,
) -> Result<(), String> {
    let transcriber = Transcriber::new(model)?;
    // Half a second of silence reports server problems and loads the model before recording.
    let silence = [0; phrase::SAMPLE_RATE / 2];
    tokio::select! {
        biased;
        _ = &mut stop => return Ok(()),
        ready = transcriber.transcribe(&silence) => ready?,
    };

    let (samples_tx, mut samples) = mpsc::channel(64);
    let (errors_tx, mut errors) = mpsc::channel(1);
    let stream = capture::start(source, samples_tx, errors_tx)?;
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
            let _ = updates.send(Update::Transcribing);
            let mut text = transcriber
                .transcribe(&phrase.audio)
                .await?
                .unwrap_or_default();
            let mut joins = false;
            if phrase.after_cut && !text.is_empty() && !previous.1.is_empty() {
                let (before, after) = (&previous.0, &phrase.audio);
                let mut seam = before[before.len().saturating_sub(SEAM_SAMPLES)..].to_vec();
                seam.extend(&after[..after.len().min(SEAM_SAMPLES)]);
                // Without this reply the captions stay separate, as they are after a pause.
                if let Ok(Some(seam)) = transcriber.transcribe(&seam).await
                    && let Some(joined) = join(&previous.1, &text, &seam)
                {
                    text = joined;
                    joins = true;
                }
            }
            previous = (phrase.audio, text.clone());
            let _ = updates.send(Update::Transcribed { text, joins });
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

pub async fn list_models() -> Result<Vec<String>, String> {
    tokio::task::spawn_blocking(fetch_models)
        .await
        .map_err(|_| "Could not read the oMLX model list.".to_owned())?
}

fn fetch_models() -> Result<Vec<String>, String> {
    let credentials = KeyResolver::load()?;
    let key = credentials.api_key();
    if key.contains(['\r', '\n', '\0']) {
        return Err("The oMLX API key contains an invalid header character.".into());
    }

    // alt-ai's general model list excludes speech models. Read the oMLX catalog
    // directly and pass the credential over stdin so it stays out of process arguments.
    let url = format!("{}/v1/models", OmlxConfig::default().endpoint);
    let failed = || {
        "Could not load the model list. Check that oMLX is running and the API key is valid."
            .to_owned()
    };
    let mut request = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "--silent",
            "--fail",
            "--noproxy",
            "*",
            "--max-time",
            "5",
            "--max-filesize",
            "1048576",
            "--header",
            "@-",
            "--url",
            &url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| failed())?;
    let header = writeln!(request.stdin.take().unwrap(), "Authorization: Bearer {key}");
    let response = request.wait_with_output().map_err(|_| failed())?;
    if header.is_err() || !response.status.success() {
        return Err(failed());
    }
    parse_models(&response.stdout)
}

fn parse_models(response: &[u8]) -> Result<Vec<String>, String> {
    #[derive(Deserialize)]
    struct Catalog {
        data: Vec<Model>,
    }

    #[derive(Deserialize)]
    struct Model {
        id: String,
        model_type: Option<String>,
    }

    let catalog: Catalog = serde_yaml::from_slice(response)
        .map_err(|_| "oMLX returned an invalid model list.".to_owned())?;
    let mut models: Vec<_> = catalog
        .data
        .into_iter()
        .filter(|model| {
            model.model_type.as_deref() == Some("audio_stt")
                && !model.id.trim().is_empty()
                && !model.id.contains('\0')
        })
        .map(|model| model.id)
        .collect();
    models.sort();
    models.dedup();
    Ok(models)
}

struct Transcriber {
    client: Client,
    profile: Profile,
}

impl Transcriber {
    fn new(model: String) -> Result<Self, String> {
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
                revision: 3,
                model,
                config: ConnectorConfig::Omlx(OmlxConfig {
                    credential: Some(CredentialRef(CREDENTIAL_ID.into())),
                    ..OmlxConfig::default()
                }),
                limits,
            },
        })
    }

    /// Cancels unexpectedly long replies while they stream and skips the caption.
    async fn transcribe(&self, samples: &[i16]) -> Result<Option<String>, String> {
        let mut options = FileTranscriptionOptions::default();
        options.language = Some("en".into());
        let operation = self
            .client
            .transcribe_file(self.profile.clone(), phrase::wav(samples), options)
            .await
            .map_err(|e| format!("Cannot reach oMLX: {e}"))?;
        let max_bytes = 60 + MAX_BYTES_PER_SECOND * samples.len() / phrase::SAMPLE_RATE;
        let mut events = operation.events().map_err(|e| e.to_string())?;
        let mut text = String::new();
        while let Some(event) = events.recv().await {
            if let Event::Text(delta) = event {
                text.push_str(&delta);
                if text.len() > max_bytes {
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
        Ok((text.len() <= max_bytes).then(|| text.to_owned()))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_only_speech_to_text_models() {
        let response = br#"{"object":"list","data":[
            {"id":"qwen-asr","model_type":"audio_stt"},
            {"id":"speech-generator","model_type":"audio_tts"},
            {"id":"cohere","model_type":"audio_stt"},
            {"id":"cohere","model_type":"audio_stt"},
            {"id":"correction","model_type":"llm"},
            {"id":"unknown"},
            {"id":" ","model_type":"audio_stt"}
        ]}"#;
        assert_eq!(parse_models(response).unwrap(), ["cohere", "qwen-asr"]);
        assert!(parse_models(b"{}").is_err());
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
    async fn transcribes_speech_through_omlx() {
        let models = list_models().await.unwrap();
        assert!(models.iter().any(|model| model == DEFAULT_MODEL));

        let file = std::env::temp_dir().join(format!("comment-smash-{}.wav", std::process::id()));
        let spoken = "The goalkeeper clears the ball into midfield.";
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
        let transcriber = Transcriber::new(DEFAULT_MODEL.into()).unwrap();
        let silence = [0; phrase::SAMPLE_RATE / 2];
        transcriber.transcribe(&silence).await.unwrap();
        let text = transcriber.transcribe(&samples).await.unwrap().unwrap();
        for word in ["goalkeeper", "clears", "midfield"] {
            assert!(text.to_lowercase().contains(word), "{text}");
        }
    }

    #[tokio::test]
    #[ignore = "needs the local oMLX server and the untracked match recordings"]
    async fn captions_a_faint_noisy_recording() {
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
        let transcriber = Transcriber::new(DEFAULT_MODEL.into()).unwrap();

        let mut phrases = Phrases::default();
        let mut done = phrases.push(&samples, phrase::DEFAULT_SENSITIVITY);
        done.extend(phrases.finish());
        let mut text = String::new();
        for phrase in done {
            let started = std::time::Instant::now();
            let caption = transcriber
                .transcribe(&phrase.audio)
                .await
                .unwrap()
                .unwrap_or_default();
            println!("{:.1?} {caption}", started.elapsed());
            assert!(started.elapsed() < Duration::from_secs(5), "{caption}");
            text = text + " " + &caption;
        }
        assert!(text.split_whitespace().count() > 80, "{text}");
    }
}
