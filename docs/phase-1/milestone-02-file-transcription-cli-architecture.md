# P1-M2 File transcription CLI architecture

Status: Active

The [model evaluation CLI](../archive/milestone-02-file-transcription-cli-overview.md) loads a YAML run config and writes a separate YAML result. It uses the stock alt-ai file API and derives approximate audio times from chunk boundaries.

## Command and dependencies

Proposed interface for one model per run:

```text
comment-smash-transcribe INPUT.wav --config RUN.yaml --output RESULT.yaml
```

Build with Cargo and parse arguments with `clap`. Keep the CLI independent of the GUI. Use Tokio and `Client::transcribe_file` from the local alt-ai checkout, with a minimum alt-ai version of 6.4.0. Load the oMLX API key from `config.ai_backend.omlx.api_key` in the ignored `config/global_config.yaml` and resolve it through alt-ai. Use the same loopback oMLX instance for comparable runs.

Use the approved Serde and `serde_yaml` dependencies for parsing and serialization, and `tempfile` to create the sibling output file. The WAV reader handles the initial PCM format directly.

The run config is the sole source for model, language, and chunk settings. The command line selects the input, config, and output files. Credentials stay in the ignored global config.

## Run config

Use the [example config](../../examples/transcription-config.yaml) as a starting point. Use one YAML document with the following fields. Reject malformed YAML, duplicate or unknown keys, invalid values, and unsupported schema versions before uploading audio.

| Field | Values and behavior |
|---|---|
| `schema_version` | Required integer, currently `1`. |
| `model` | Required, nonblank oMLX transcription model ID. Pass it explicitly for every chunk. |
| `language` | Optional language code or English language name using ASCII letters and hyphens. Null or omitted delegates language detection on each chunk. Set an explicit language for a controlled comparison. |
| `chunk_seconds` | Positive integer, default `30`. Reject a duration that exceeds the bounded upload size for the input PCM format. |
| `decoder.temperature` | Optional decoder sampling override. Null or omitted leaves sampling to the backend. Stock oMLX 0.8.9 ignores the request field, so M2 rejects every non-null value, including `0`. |
| `decoder.prompt` | Optional recognition context. Null or omitted uses backend behavior. M2 rejects non-null values because the stock alt-ai file API does not send this field. |
| `decoder.max_tokens` | Optional per-chunk output cap. Null or omitted uses backend behavior. M2 rejects non-null values because the stock alt-ai file API does not send this field. |

The optional `decoder` mapping defaults all entries to null. The installed oMLX 0.8.9 route can forward `prompt` and `max_tokens` for some models, but the local alt-ai 6.4.0 file API exposes model, language, and operation limits. Keep non-null decoder settings disabled until the connector and server/model path have demonstrated that they apply the setting. A field appearing in the server's request schema does not establish that it changes inference.

## Timing and long inputs

The local alt-ai 6.4.0 file operation accepts WAV bytes and produces streamed text and a final outcome. Use the final text for each chunk and derive its interval from the original WAV's sample indices. These intervals indicate which audio was submitted with each block of text. Individual words within the block have no measured alignment.

The initial format is uncompressed PCM16 RIFF/WAVE with format tag `1`, including the project's 48 kHz mono input. Validate WAV structure, frame alignment, nonzero frames, and usable chunk size before upload. The local files are about 49–116 MB and exceed alt-ai's 4 MiB default request limit. Read the WAV incrementally and submit contiguous, non-overlapping chunks in order. A 30-second chunk at 48 kHz mono PCM16 contains 2.88 MB of audio. Allow for WAV and multipart overhead and rely on alt-ai's final encoded-request limit check. Preserve sample rate and channel count. Submit the final partial chunk and retain entries for empty chunk transcripts.

Wait for alt-ai's completed outcome for every chunk. Abort the run on a failed, cancelled, or uncertain outcome. Send concise diagnostics to stderr with the failing chunk when applicable, and return a nonzero status. Validate the destination before upload. Publish the complete YAML from a temporary file in the destination directory using an atomic no-clobber operation so concurrent runs cannot overwrite an existing result.

## YAML contract

Proposed logical structure:

```yaml
schema_version: 1
run_config:
  schema_version: 1
  model: Qwen3-ASR-1.7B-bf16
  language: en
  chunk_seconds: 30
  decoder:
    temperature: null
    prompt: null
    max_tokens: null
metadata:
  input:
    file_name: sample.wav
    bytes: 230444
    sample_frames: 115200
    duration_ms: 2400
    sample_rate_hz: 48000
    channels: 1
    encoding: pcm_s16le
  host:
    model: Mac17,7
    chip: Apple M5 Max
    macos: "27.2.1"
    macos_build: 26B131
    cpu_cores: 18
    gpu_cores: 40
    memory_gib: 128
  connector:
    backend: omlx
    omlx_version: "0.8.9"
    alt_ai_version: "6.4.0"
    alt_ai_revision: null
    effective_model: null
    sent_options:
      model: Qwen3-ASR-1.7B-bf16
      language: en
  performance:
    elapsed_ms: 1200
    real_time_factor: 0.5
    model_load_state: unknown
  timing_source: approximate_chunk_boundaries
transcription:
  text: "The ball is back in play."
  chunks:
    - start_ms: 0
      end_ms: 2400
      text: "The ball is back in play."
```

Store the validated config with defaults resolved under `run_config`. Record the options actually sent to the connector under `sent_options`. A null decoder entry means no override was sent. The model's internal defaults and detected language remain unknown unless reported by the backend. Record provenance when observable and use null for unavailable server version, checkout revision, or effective model. Exclude credentials and absolute input paths from results.

The CLI records the resolved alt-ai version from the Cargo lockfile. Set `COMMENT_SMASH_ALT_AI_REVISION` to the clean alt-ai checkout's Git revision at build time to capture checkout provenance.

Compute chunk intervals from source frame boundaries as `[start_ms, end_ms)` with consistent integer rounding. Join nonempty chunk texts in order for the full transcript and preserve the individual final texts. Measure elapsed time with a monotonic clock from the first alt-ai submission to the final outcome, including model loading if it occurs. Calculate real-time factor from the unrounded elapsed and audio durations. Transcription elapsed time includes inter-chunk work and excludes initial preflight and result publication. Keep `model_load_state` unknown unless an observation establishes it. Record manually controlled cold or warm conditions alongside the comparison when the CLI cannot verify residency.

## Evaluation and validation

Start with `Qwen3-ASR-1.7B-bf16`, which the local alt-ai checkout previously verified. Verify model availability through alt-ai's file-transcription path during acceptance. Copy the config and change only the model for the paired run on the same WAV. Compare runs with the same model-load conditions and note any backend defaults that differ. Spot-check football names, omissions, insertions, and words split across chunk boundaries against the audio.

Cover config defaults, rejected decoder overrides, contiguous chunk coverage, and failed-run output behavior with deterministic checks. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`, plus a separate live acceptance run on the reference system.
