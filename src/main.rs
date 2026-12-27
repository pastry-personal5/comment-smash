mod config;
mod report;
mod wav;

use alt_ai::{
    Client, ConnectorConfig, CredentialRef, FileTranscriptionOptions, FinalStatus, Limits,
    OmlxConfig, Profile,
};
use clap::Parser;
use config::{CREDENTIAL_ID, KeyResolver, RunConfig};
use report::{
    Connector, Host, Input, Metadata, Performance, Report, SentOptions, TimedText, Transcript,
};
use std::{
    path::PathBuf,
    process::ExitCode,
    sync::Arc,
    time::{Duration, Instant},
};
use wav::Wav;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// WAV audio to evaluate
    #[arg(value_name = "INPUT.wav")]
    input: PathBuf,
    /// Transcription settings in YAML
    #[arg(long, value_name = "RUN.yaml")]
    config: PathBuf,
    /// New YAML file for the result
    #[arg(long, value_name = "RESULT.yaml")]
    output: PathBuf,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args = Args::parse();
    match transcribe(args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn transcribe(args: Args) -> Result<(), String> {
    let run_config = RunConfig::load(&args.config)?;
    let mut wav = Wav::open(&args.input).map_err(|e| format!("cannot read input WAV: {e}"))?;
    let limits = Limits {
        startup: Duration::from_secs(15),
        no_progress: Duration::from_secs(120),
        ..Limits::default()
    };
    // Leave room for the fixed multipart fields, boundaries, and request values.
    let multipart_reserve =
        4096 + run_config.model.len() + run_config.language.as_ref().map_or(0, String::len);
    let chunk_frames = wav
        .chunk_frames(
            run_config.chunk_seconds,
            limits.request_bytes.saturating_sub(multipart_reserve),
        )
        .map_err(|e| e.to_string())?;
    let output =
        report::prepare_output(&args.output).map_err(|e| format!("cannot prepare output: {e}"))?;
    let client = Client::with_credentials(Arc::new(KeyResolver::load()?));
    let omlx = OmlxConfig {
        credential: Some(CredentialRef(CREDENTIAL_ID.into())),
        ..OmlxConfig::default()
    };
    let profile = Profile {
        id: "comment-smash-transcription".into(),
        revision: 1,
        model: run_config.model.clone(),
        config: ConnectorConfig::Omlx(omlx),
        limits,
    };
    let mut options = FileTranscriptionOptions::default();
    options.model = Some(run_config.model.clone());
    options.language = run_config.language.clone();

    let interrupt = tokio::signal::ctrl_c();
    tokio::pin!(interrupt);
    let omlx_version = tokio::select! {
        signal = &mut interrupt => return Err(interrupted(signal)),
        check = client.check(&profile) => check.provider_version,
    };

    let input = Input::new(&args.input, &wav);
    let total_chunks = wav.frames.div_ceil(chunk_frames);
    let mut chunks = Vec::new();
    let mut started = None;
    let mut finished = Instant::now();
    let mut effective_model = None;
    while let Some(chunk) = wav
        .next_chunk(chunk_frames)
        .map_err(|e| format!("cannot read WAV chunk {}: {e}", chunks.len() + 1))?
    {
        let number = chunks.len() + 1;
        eprintln!("Transcribing chunk {number}/{total_chunks}");
        started.get_or_insert_with(Instant::now);
        let operation = tokio::select! {
            signal = &mut interrupt => return Err(interrupted(signal)),
            operation = client.transcribe_file(profile.clone(), chunk.bytes, options.clone()) => {
                operation.map_err(|e| format!("cannot submit chunk {number}: {e}"))?
            }
        };
        let outcome = tokio::select! {
            signal = &mut interrupt => {
                operation.cancel().await;
                return Err(interrupted(signal));
            }
            result = operation.result() => result,
        };
        finished = Instant::now();
        if outcome.status != FinalStatus::Completed {
            return Err(format!(
                "chunk {number} failed ({:?}): {:?}",
                outcome.status, outcome.diagnostics
            ));
        }
        if number == 1 {
            effective_model = outcome.effective_model;
        } else if effective_model != outcome.effective_model {
            effective_model = None;
        }
        chunks.push(TimedText {
            start_ms: wav.millis(chunk.start_frame),
            end_ms: wav.millis(chunk.end_frame),
            text: outcome.text,
        });
    }

    let started = started.ok_or("input WAV has no audio chunks")?;
    let text = chunks
        .iter()
        .map(|chunk| chunk.text.trim())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    let host = tokio::select! {
        biased;
        signal = &mut interrupt => return Err(interrupted(signal)),
        host = tokio::task::spawn_blocking(Host::collect) => host.map_err(|e| format!("cannot collect host metadata: {e}"))?,
    };
    let report = Report {
        schema_version: 1,
        run_config: &run_config,
        metadata: Metadata {
            input,
            host,
            connector: Connector {
                backend: "omlx",
                omlx_version,
                alt_ai_version: report::alt_ai_version(),
                alt_ai_revision: option_env!("COMMENT_SMASH_ALT_AI_REVISION"),
                effective_model,
                sent_options: SentOptions {
                    model: &run_config.model,
                    language: run_config.language.as_deref(),
                },
            },
            performance: Performance::new(finished.duration_since(started), &wav),
            timing_source: "approximate_chunk_boundaries",
        },
        transcription: Transcript { text, chunks },
    };
    report::publish(output, &args.output, &report)
}

fn interrupted(result: std::io::Result<()>) -> String {
    match result {
        Ok(()) => "transcription interrupted".into(),
        Err(error) => format!("cannot monitor interruption: {error}"),
    }
}
