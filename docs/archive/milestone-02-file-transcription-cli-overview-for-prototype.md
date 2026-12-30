# P1-M2 File transcription CLI

Status: Archived

Build a Rust command-line tool that transcribes a local WAV through alt-ai and oMLX and writes timestamped YAML. Use the same recordings across runs to evaluate transcription models on the reference Mac.

See the [architecture](../phase-1/milestone-02-file-transcription-cli-architecture-for-prototype.md) for the command, chunking strategy, and YAML schema.

## Scope

- Accept one local WAV, one YAML run config with an explicit oMLX model ID, and one YAML output path per run. Use stock alt-ai 6.4.0 or later from the local checkout and the existing oMLX credential configuration.
- Configure language and chunk duration in YAML. Reject unsupported decoder overrides, including temperature, before uploading audio.
- Record the resolved config, options sent, input audio properties, elapsed time, and approximate audio chunk boundaries in a versioned YAML result.
- Support the project's local football commentary WAVs, which are 48 kHz mono PCM16 and run roughly 9–20 minutes.
- Keep GUI, audio capture, live captions, model installation, batch invocation, and automated transcript scoring outside this milestone.

## Reference system

| Property | Reference |
|---|---|
| Computer | MacBook Pro (`Mac17,7`) |
| Operating system | macOS 27.2.1 (`26B131`) |
| Architecture and chipset | Apple silicon, Apple M5 Max |
| CPU | 18 cores (6 Super and 12 Performance, as reported by macOS) |
| GPU | 40 cores |
| Memory | 128 GB unified memory |
| Backend | Local oMLX via `~/work/alt-ai` |

This is the target machine for acceptance and performance measurements. Record the oMLX and alt-ai versions and the checkout revision when available.

## Completion checklist

- [x] Agree on Cargo and clap, one WAV and model per run, approximate chunk timing, and alt-ai 6.4.0 or later. See the [owner decisions](../phase-1/changelog.md).
- [x] Agree on a YAML run config, stock connector, and rejection of settings that cannot be applied. See the [owner decisions](../phase-1/changelog.md).
- [x] Verify that the example config loads, defaults appear in output, and unknown, duplicate, and unsupported settings such as `temperature: 0` fail before audio upload. Confirm that the result distinguishes resolved settings from options sent.
- [x] Verify that chunk boundaries derived from source samples cover the complete WAV, including the final partial chunk, and are marked as approximate in the result.
- [x] Transcribe a short WAV and a complete local football commentary WAV through oMLX on the reference Mac. Verify the YAML structure and spot-check timed text against the source audio.
- [x] Run the same passage with at least two available oMLX speech models. Verify that the YAML identifies the model and records comparable runtime and input settings.
- [x] Verify that invalid input, unavailable models, interrupted runs, and output conflicts leave existing results intact and provide actionable errors without exposing credentials.
- [x] Pass the agreed validation commands and document [how to repeat an evaluation](../../assets/archive/prototype/README.md#file-transcription-cli).

## Verification

On 2026-12-27, formatting, Clippy with warnings denied, and all three Rust tests passed. The CLI used local alt-ai 6.4.0 and oMLX 0.8.9 on the reference Mac. The full `epl-0003.wav` run covered 511,050 ms over 18 chunks and reached the exact final boundary. A 2,796 ms synthesized speech fixture ended at the expected boundary and matched the known phrase after normalization.

On the same 30-second commentary excerpt, Qwen3-ASR 1.7B completed in 5,085 ms and Whisper large-v3 turbo in 3,975 ms. Model residency was unverified for this functional comparison.

Invalid WAV, unsupported temperature, missing model, and interrupted runs failed without publishing a result. A conflicting output path preserved the existing file.
