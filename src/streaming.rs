use crate::{config::RunConfig, interrupted, report::TimedText, wav::Wav};
use alt_ai::{Client, Event, FinalStatus, LiveTranscriptionOptions, Profile};
use std::{
    future::Future,
    io,
    path::Path,
    pin::Pin,
    process::Command,
    time::{Duration, Instant},
};

const SAMPLE_RATE: u32 = 16_000;

pub async fn replay(
    client: &Client,
    mut profile: Profile,
    config: &RunConfig,
    path: &Path,
    source: &mut Wav,
    mut interrupt: Pin<&mut impl Future<Output = io::Result<()>>>,
) -> Result<(TimedText, Duration, Option<String>), String> {
    let end_ms = source.millis(source.frames);
    let mut converted = if source.sample_rate == SAMPLE_RATE && source.channels == 1 {
        None
    } else {
        let path = path.to_owned();
        Some(tokio::select! {
            signal = &mut interrupt => return Err(interrupted(signal)),
            converted = tokio::task::spawn_blocking(move || normalize(&path)) => {
                converted.map_err(|e| format!("audio conversion task failed: {e}"))??
            }
        })
    };
    let wav = match &mut converted {
        Some((_, wav)) => wav,
        None => source,
    };
    let wall_time = profile
        .limits
        .wall_time
        .default
        .max(Duration::from_secs(end_ms / 1000 + 180));
    profile.limits.wall_time.default = wall_time;
    profile.limits.wall_time.ceiling = profile.limits.wall_time.ceiling.max(wall_time);
    let mut options = LiveTranscriptionOptions::default();
    options.model = Some(config.model.clone());
    options.language = config.language.clone();

    eprintln!("Opening live transcription session");
    let started = Instant::now();
    let (audio, operation) = tokio::select! {
        signal = &mut interrupt => return Err(interrupted(signal)),
        submitted = client.transcribe_live(profile, options) => submitted.map_err(|e| format!("cannot open live transcription: {e}"))?,
    };
    let mut events = operation
        .events()
        .map_err(|e| format!("cannot read live events: {e}"))?;
    let replay = async {
        match events.recv().await {
            Some(Event::Progress) => eprintln!("Streaming WAV audio"),
            _ => {
                let outcome = operation.result().await;
                return Err(format!(
                    "live transcription did not become ready ({:?}): {:?}",
                    outcome.status, outcome.diagnostics
                ));
            }
        }
        let send = async {
            while let Some(chunk) = wav
                .next_chunk(u64::from(SAMPLE_RATE))
                .map_err(|e| format!("cannot read live PCM: {e}"))?
            {
                audio
                    .send(chunk.into_pcm16())
                    .await
                    .map_err(|e| format!("live audio delivery failed: {e}"))?;
            }
            audio.finish();
            Ok::<_, String>(())
        };
        let drain = async { while events.recv().await.is_some() {} };
        tokio::pin!(send, drain);
        let mut finished_audio = false;
        let mut drained = false;
        loop {
            tokio::select! {
                biased;
                sent = &mut send, if !finished_audio => {
                    sent?;
                    finished_audio = true;
                }
                outcome = operation.result() => {
                    if outcome.status != FinalStatus::Completed || !finished_audio {
                        return Err(format!("live transcription did not complete input ({:?}): {:?}", outcome.status, outcome.diagnostics));
                    }
                    return Ok(outcome);
                }
                () = &mut drain, if !drained => drained = true,
            }
        }
    };
    let outcome = tokio::select! {
        signal = &mut interrupt => {
            operation.cancel().await;
            return Err(interrupted(signal));
        }
        outcome = replay => outcome?,
    };
    Ok((
        TimedText {
            start_ms: 0,
            end_ms,
            text: outcome.text,
        },
        started.elapsed(),
        outcome.effective_model,
    ))
}

fn normalize(source: &Path) -> Result<(tempfile::TempDir, Wav), String> {
    let source = source
        .canonicalize()
        .map_err(|e| format!("cannot resolve input WAV: {e}"))?;
    let temp = tempfile::tempdir()
        .map_err(|e| format!("cannot create audio conversion directory: {e}"))?;
    let destination = temp.path().join("mono-16k.wav");
    let output = Command::new("/usr/bin/afconvert")
        .args(["-f", "WAVE", "-d", "LEI16@16000", "-c", "1"])
        .arg(source)
        .arg(&destination)
        .output()
        .map_err(|e| format!("cannot run macOS afconvert: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "afconvert could not prepare 16 kHz mono PCM: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let wav =
        Wav::open(&destination).map_err(|e| format!("cannot read converted live WAV: {e}"))?;
    if wav.sample_rate != SAMPLE_RATE || wav.channels != 1 {
        return Err("converted audio is not 16 kHz mono".into());
    }
    Ok((temp, wav))
}
