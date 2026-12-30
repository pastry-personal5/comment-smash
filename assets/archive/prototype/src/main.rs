mod config;
mod credentials;
mod evaluate;
mod preprocess;
mod report;
mod streaming;
mod wav;

use alt_ai::{
    Client, ConnectorConfig, CredentialRef, FileTranscriptionOptions, FinalStatus, Limits,
    OmlxConfig, Profile,
};
use clap::{Parser, Subcommand, ValueEnum};
use config::{ContextPrompt, RunConfig};
use credentials::{CREDENTIAL_ID, KeyResolver};
use report::{
    Connector, Host, Input, Metadata, Performance, Report, SentOptions, TimedText, Transcript,
};
use std::{
    future::Future,
    io,
    path::PathBuf,
    pin::Pin,
    process::ExitCode,
    sync::Arc,
    time::{Duration, Instant},
};
use wav::Wav;

#[derive(Parser)]
#[command(
    version,
    about,
    subcommand_negates_reqs = true,
    args_conflicts_with_subcommands = true
)]
struct Args {
    #[command(flatten)]
    transcription: TranscriptionArgs,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(clap::Args)]
struct TranscriptionArgs {
    /// WAV audio to evaluate
    #[arg(value_name = "INPUT.wav", required = true)]
    input: Option<PathBuf>,
    /// Transcription settings in YAML
    #[arg(long, value_name = "RUN.yaml", required = true)]
    config: Option<PathBuf>,
    /// New YAML file for the result
    #[arg(long, value_name = "RESULT.yaml", required = true)]
    output: Option<PathBuf>,
    /// Choose whole-chunk uploads or a continuous live audio session
    #[arg(long, value_enum, default_value_t = Api::File)]
    api: Api,
    /// Experimental mono file processing before upload
    #[arg(long, value_enum)]
    preprocess: Option<preprocess::Mode>,
    /// Match YAML containing transcription prompt variants
    #[arg(long, value_name = "MATCH.yaml")]
    match_context: Option<PathBuf>,
    /// Prompt from the match YAML (defaults to roster)
    #[arg(long, value_enum, requires = "match_context")]
    context_prompt: Option<ContextPrompt>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Api {
    File,
    Streaming,
}

#[derive(Subcommand)]
enum Command {
    /// Transcribe a WAV through the file or live streaming API
    Transcribe(TranscriptionArgs),
    /// Check a result's structure and optionally score it against reference text
    Validate {
        result: PathBuf,
        #[arg(long, value_name = "REFERENCE.txt")]
        reference: Option<PathBuf>,
        #[arg(long, help = "Write scores into the result YAML")]
        update: bool,
    },
    /// Measure word differences between two results for the same recording
    Compare {
        baseline: PathBuf,
        candidate: PathBuf,
        #[arg(long, help = "Include the individual normalized word edits")]
        show_edits: bool,
        #[arg(long, help = "Write agreement scores into the candidate YAML")]
        update: bool,
    },
    /// Rank saved transcripts by word error rate against ground-truth YAMLs
    ErrorRates {
        /// Result YAML or experiment directory (defaults to the ground-truth directory's parent)
        candidate: Option<PathBuf>,
        /// Directory containing one reference transcript per recording
        #[arg(
            long,
            value_name = "DIR",
            default_value = "data/epl-0000/output-text/openai-astra-6.3-high"
        )]
        ground_truth: PathBuf,
    },
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args = Args::parse();
    let result = match args.command {
        None => transcribe(args.transcription).await,
        Some(Command::Transcribe(options)) => transcribe(options).await,
        Some(Command::Validate {
            result,
            reference,
            update,
        }) => evaluate::validate(&result, reference.as_deref(), update),
        Some(Command::Compare {
            baseline,
            candidate,
            show_edits,
            update,
        }) => evaluate::compare(&baseline, &candidate, show_edits, update),
        Some(Command::ErrorRates {
            candidate,
            ground_truth,
        }) => evaluate::error_rates::run(&ground_truth, candidate.as_deref()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn transcribe(args: TranscriptionArgs) -> Result<(), String> {
    let input_path = args.input.ok_or("missing input WAV")?;
    let config_path = args.config.ok_or("missing run config")?;
    let output_path = args.output.ok_or("missing output path")?;
    let mut run_config = RunConfig::load(&config_path)?;
    if let Some(path) = args.match_context {
        run_config
            .load_match_context(&path, args.context_prompt.unwrap_or(ContextPrompt::Roster))?;
    }
    if matches!(args.api, Api::Streaming) && run_config.prompt().is_some() {
        return Err("transcription prompts require --api file".into());
    }
    let mut wav = Wav::open(&input_path).map_err(|e| format!("cannot read input WAV: {e}"))?;
    if args.preprocess.is_some() && (!matches!(args.api, Api::File) || wav.channels != 1) {
        return Err("--preprocess requires mono WAV and file mode".into());
    }
    let limits = Limits {
        startup: Duration::from_secs(15),
        no_progress: Duration::from_secs(120),
        ..Limits::default()
    };
    let file_chunk_frames = match args.api {
        Api::File => {
            // Leave room for multipart fields, boundaries, and request values.
            let reserve = 4096
                + run_config.model.len()
                + run_config.language.as_ref().map_or(0, String::len)
                + run_config.prompt().map_or(0, str::len);
            Some(
                wav.chunk_frames(
                    run_config.chunk_seconds,
                    limits.request_bytes.saturating_sub(reserve),
                )
                .map_err(|e| e.to_string())?,
            )
        }
        Api::Streaming => None,
    };
    let output =
        report::prepare_output(&output_path).map_err(|e| format!("cannot prepare output: {e}"))?;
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
    let interrupt = tokio::signal::ctrl_c();
    tokio::pin!(interrupt);
    let omlx_version = tokio::select! {
        signal = &mut interrupt => return Err(interrupted(signal)),
        check = client.check(&profile) => check.provider_version,
    };

    let input = Input::new(&input_path, &wav);
    let (chunks, elapsed, effective_model, api, timing_source) =
        if let Some(chunk_frames) = file_chunk_frames {
            let (chunks, elapsed, model) = transcribe_file(
                &client,
                profile,
                &run_config,
                &mut wav,
                chunk_frames,
                args.preprocess,
                interrupt.as_mut(),
            )
            .await?;
            (
                chunks,
                elapsed,
                model,
                "file",
                "approximate_chunk_boundaries",
            )
        } else {
            let (chunk, elapsed, model) = streaming::replay(
                &client,
                profile,
                &run_config,
                &input_path,
                &mut wav,
                interrupt.as_mut(),
            )
            .await?;
            (
                vec![chunk],
                elapsed,
                model,
                "streaming",
                "approximate_session_boundaries",
            )
        };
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
            preprocess: args.preprocess,
            host,
            connector: Connector {
                backend: "omlx",
                api,
                omlx_version,
                alt_ai_version: report::alt_ai_version(),
                alt_ai_revision: option_env!("COMMENT_SMASH_ALT_AI_REVISION"),
                effective_model,
                sent_options: SentOptions {
                    model: &run_config.model,
                    language: run_config.language.as_deref(),
                    prompt: run_config.prompt(),
                },
            },
            performance: Performance::new(elapsed, &wav),
            timing_source,
        },
        transcription: Transcript { text, chunks },
    };
    report::publish(output, &output_path, &report)
}

async fn transcribe_file(
    client: &Client,
    profile: Profile,
    run_config: &RunConfig,
    wav: &mut Wav,
    chunk_frames: u64,
    preprocess: Option<preprocess::Mode>,
    mut interrupt: Pin<&mut impl Future<Output = io::Result<()>>>,
) -> Result<(Vec<TimedText>, Duration, Option<String>), String> {
    let mut options = FileTranscriptionOptions::default();
    options.model = Some(run_config.model.clone());
    options.language = run_config.language.clone();
    options.prompt = run_config.prompt().map(str::to_owned);
    let total_chunks = wav.frames.div_ceil(chunk_frames);
    let mut chunks = Vec::new();
    let mut started = None;
    let mut finished = Instant::now();
    let mut effective_model = None;
    while let Some(mut chunk) = wav
        .next_chunk(chunk_frames)
        .map_err(|e| format!("cannot read WAV chunk {}: {e}", chunks.len() + 1))?
    {
        let number = chunks.len() + 1;
        if let Some(mode) = preprocess {
            mode.apply(&mut chunk.bytes[wav::HEADER_BYTES..], wav.sample_rate);
        }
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
    Ok((chunks, finished.duration_since(started), effective_model))
}

fn interrupted(result: std::io::Result<()>) -> String {
    match result {
        Ok(()) => "transcription interrupted".into(),
        Err(error) => format!("cannot monitor interruption: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluation_commands_do_not_require_transcription_arguments() {
        assert!(Args::try_parse_from(["cli", "validate", "result.yaml"]).is_ok());
        assert!(
            Args::try_parse_from(["cli", "compare", "baseline.yaml", "candidate.yaml"]).is_ok()
        );
        assert!(Args::try_parse_from(["cli", "input.wav"]).is_err());
        assert!(
            Args::try_parse_from([
                "cli",
                "input.wav",
                "--config",
                "run.yaml",
                "--output",
                "out.yaml"
            ])
            .is_ok()
        );
    }

    #[test]
    fn transcribe_subcommand_selects_both_apis() {
        for api in ["file", "streaming"] {
            let args = Args::try_parse_from([
                "cli",
                "transcribe",
                "input.wav",
                "--api",
                api,
                "--config",
                "run.yaml",
                "--output",
                "out.yaml",
            ])
            .unwrap();
            let Some(Command::Transcribe(options)) = args.command else {
                panic!("expected transcribe subcommand");
            };
            assert_eq!(
                options.input.as_deref(),
                Some(std::path::Path::new("input.wav"))
            );
            assert!(matches!(
                (api, options.api),
                ("file", Api::File) | ("streaming", Api::Streaming)
            ));
        }
        assert!(Args::try_parse_from(["cli", "transcribe", "input.wav"]).is_err());
    }
}
