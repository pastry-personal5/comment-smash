# Contribution Guide

Status: Active

How to set up `Comment Smash`, validate a change, and write commit messages.

## Setup and development

Comment Smash targets macOS and uses Rust with Iced and Tokio. The [archived CLI and P1-M5 prototype](../assets/archive/prototype/README.md) use Cargo. The main app uses Cargo and connects directly to local oMLX. [Production architecture](software-architecture.md)

For the CLI on the reference Mac, [Cargo.toml](../assets/archive/prototype/Cargo.toml) points at the local alt-ai checkout. Set `COMMENT_SMASH_ALT_AI_REVISION` at build time to the Git revision of the checkout when it is clean. Builds without that provenance field report a null revision. Run prototype commands from `assets/archive/prototype/` so they can locate evaluation data and the shared credential config.

Run the main app with `make run` at the repository root, or `make rel-run-mac` for the release build. `make` lists all targets. The app needs oMLX with `cohere-transcribe-2.0-bf16`, and its key, either typed in Settings → General or as `config.ai_backend.omlx.api_key` in the ignored `config/global_config.yaml`. [Current behavior](ux-gui.md#current-behavior)

- `make replay WAV=<file.wav>` plays a 16-bit recording instead of capturing audio.
- `COMMENT_SMASH_WAV=<file.wav> cargo test -- --ignored --nocapture qualify::replay` prints the captions of a recording as they appear. It takes as long as the recording. [`src/qualify.rs`](../src/qualify.rs) lists the settings for other windows and for saving a run.
- `cargo test -- --ignored --nocapture qualify::score` scores the runs saved in `data/p1-m39/`.
- `cargo test -- --ignored --nocapture qualify::names::score` checks the names in those captions with four or more rosters, and lists each change. It takes about a minute. `COMMENT_SMASH_NAMES=working` or `failing` adds name checking to a replay.
- `COMMENT_SMASH_KOREAN=from-transcription` or `after-correction` adds translation to a replay. `cargo test -- --ignored --nocapture qualify::translation::score` scores the replays saved in `data/p1-m46/`. `qualify::translation::sheet` writes the blind review sheet, and stops if there is one already.
- `config.logging.debug: true` adds detail to the [logs](architecture/logging.md).

## Required validation

[Phase 1](archive/phase-1/phase-1-historical-notes.md#milestone-notes) exempts P1-M1, P1-M17, P1-M18, P1-M19, P1-M20, P1-M21, P1-M22, P1-M23, and P1-M24 from automated validation. The [P1-M2 CLI plan](archive/phase-1/milestone-02-file-transcription-cli-architecture-for-prototype.md#evaluation-and-validation) records the approved Cargo checks and reference Mac acceptance run for the CLI. Use the [P1-M5 prototype gate](archive/phase-1/milestone-05-live-gui-prototype-architecture-for-prototype.md#validation) for the GUI prototype. Starting with P1-M33, run the main app checks at the repository root with `make check`, which runs:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build
```

Run a separate reference-Mac live check for changes affecting capture, recognition or caption display. Use permitted audio and log the capture route, model, caption display, Stop and restart results. Report a blocked live check separately from the automated gate.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org):
`<type>[(scope)]: <imperative summary>`. Keep the lowercase title at most 50
characters with no period. Use a short body only to explain why.

Keep each commit focused. Example:

    feat(parser): add support for nested lists

    Nested list items were flattened into a single level. Keep the nesting
    so the parsed document matches the source.
