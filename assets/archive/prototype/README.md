# Comment Smash prototypes

Status: Archived

This directory contains the live macOS caption prototype, file transcription CLI, and evaluation data. Run commands in this guide from `assets/archive/prototype/`.

## Live captions prototype

Start the local oMLX server with `omlx start`. The prototype expects `127.0.0.1:8196` and defaults to `cohere-transcribe-2.0-bf16`. Set the API key as described below, then run on macOS:

```sh
make run-gui
```

Choose **Microphone** or **System audio** from **Audio source**, then press **Start**. Microphone uses the default input under **System Settings → Sound → Input**. System audio captures playback from the default output on macOS 14.6 or later. Choose an output-only device such as the Mac speakers under **System Settings → Sound → Output**. If prompted, allow **Microphone** or **Screen & System Audio Recording** access for the selected source.

Speak or play a sentence and pause to let the model commit a caption. **Stop** releases the source and finalizes the captions. You can change sources between sessions. Captions are held in memory for the current session.

Before you start or between sessions, choose **Transcription model** in the top row to see the speech-to-text models available in oMLX. Select a model to use it for the next session. The first column shows its transcription of each phrase. The audio is sent without roster prompts. [How it works](../../../docs/archive/phase-1/milestone-07-live-name-hints-architecture-for-prototype.md)

If commentary is missed, raise **Sensitivity**. If crowd noise produces stray captions, lower it. You can change it while listening.

Turn on **Correct transcription** to have `Qwen4-35B-A3B-oQ6e-mtp` on the same oMLX server fix misheard words, names, grammar, and punctuation, and show the result in the second column. The switch is off at launch and affects text received while it is on. A correction can still be wrong, so compare it with the first column. The third column is empty. Drag the bars between the columns to resize them. [How it works](../../../docs/archive/phase-1/milestone-06-live-correction-architecture-for-prototype.md)

Corrections use the [Tottenham Hotspur vs Brighton & Hove Albion match sheet](data/epl-0000/input-text/tottenham-hotspur-vs-brighton-and-hove-albion.yaml). It includes the December 30, 2026 kickoff at 04:30 KST, both starting elevens and benches, and both managers. Roster prompts are available to the file CLI. See the [current interface](../../../docs/archive/prototype/ux-gui-for-prototype.md).

## File transcription CLI

Use the Rust CLI to compare installed oMLX models on a local WAV. It requires Cargo, the local alt-ai checkout at the path in [Cargo.toml](Cargo.toml) with the version recorded in [Cargo.lock](Cargo.lock), and oMLX listening on `127.0.0.1:8196`. Keep the API key at `config.ai_backend.omlx.api_key` in the repository's ignored `config/global_config.yaml`. You can also put a local override at `config/global_config.yaml` inside the prototype directory.

Copy the [example run config](examples/transcription-config.yaml) and select a model installed in oMLX.

```sh
cargo run --locked -- transcribe path/to/input.wav \
  --config examples/transcription-config.yaml --output result.yaml
```

For experimental mono file transcription, add `--preprocess gain` (up to 8× per chunk, limited by peak headroom), `--preprocess high-pass` (100 Hz rumble reduction), or `--preprocess both` (filter then gain). Each chunk starts fresh. The CLI records the mode in `metadata.preprocess` and preserves the source WAV. Omit the flag for untreated audio. See the [Cohere config](data/epl-0000/configs/cohere-transcribe-2.0-bf16.yaml).

The YAML result records model settings, elapsed time, and approximate audio chunk boundaries. The input must be a nonempty PCM16 RIFF/WAVE file. The output path must be new. Decoder overrides such as `temperature` must be omitted or `null` with the stock connector. For a paired comparison, use the same WAV and settings and change only the model and output path. See the [run config and result formats](../../../docs/archive/phase-1/milestone-02-file-transcription-cli-architecture-for-prototype.md).

### API modes

The `transcribe` subcommand defaults to `--api file`, which uploads WAV chunks to alt-ai's file API and receives streamed text responses. Add `--api streaming` to replay the WAV through alt-ai's live API in one continuous session. The live path converts to 16 kHz mono PCM16 with macOS `afconvert` when needed and stores one approximate session interval. `chunk_seconds` applies to file mode. Existing commands that start with the WAV path also work.

### Match context

Use `--match-context MATCH.yaml` in file mode to load a match's compact roster prompt, or add `--context-prompt teams` for a team names comparison. You can also set `decoder.prompt` in the run config as the sole prompt source. Each file chunk receives the same prompt, and the result records it under `metadata.connector.sent_options.prompt`.

```sh
cargo run --locked -- transcribe data/epl-0000/input-audio/epl-0001.wav \
  --config examples/transcription-config.yaml \
  --match-context data/epl-0000/input-text/aston-villa-vs-leeds-united.yaml \
  --output roster-result.yaml
```

Prompts require `Qwen3-ASR-1.7B-bf16` and oMLX 0.8.9 or a compatible later 0.x release. The current realtime API rejects context, so use `--api streaming` for an unprompted control.

### Validate and compare results

```sh
cargo run --locked -- validate result.yaml --update
cargo run --locked -- validate result.yaml --reference reference.txt --update
cargo run --locked -- compare baseline.yaml result.yaml --show-edits --update
```

`validate` checks duration, contiguous timing, and consistency between full and per-span text. It reports coverage and the fraction of spans containing text. A supplied UTF-8 reference enables word error rate. `compare` checks that the files describe the same recording and reports matches, substitutions, deletions, insertions, and total word edits. Agreement is matched words divided by the larger word count. Both discard punctuation and case during word alignment. The `--update` flag writes scores into the existing result or comparison candidate without changing the transcript. Omit it to print scores without editing files.

### Rank transcripts by word error rate

Score all saved results, one experiment folder, or a single result. This runs offline and leaves the files unchanged.

```sh
cargo run --locked -- error-rates
cargo run --locked -- error-rates data/epl-0000/output-text/initial-test
cargo run --locked -- error-rates data/epl-0000/output-text/cohere-test/epl-0001--1.yaml
```

The default ground truth is [openai-astra-6.3-high](data/epl-0000/output-text/openai-astra-6.3-high). Use `--ground-truth DIR` to select another directory with one transcript YAML per recording. With no candidate path, the command scans the ground-truth directory's parent, excluding the references themselves. Directory scans look for `<WAV stem>--<variant>.yaml` or `.yml` recursively. Results are matched by recording metadata. The command lists recordings without a reference and fails if nothing can be scored.

Lower **WER** is better. Each recording's table ranks results by substitutions, deletions and insertions added together and divided by the reference word count. Insertions can push WER above 100%. Scoring uses lowercase alphanumeric words across the whole transcript. It removes `[unclear]` markers from the reference and counts all candidate words, so guesses in those gaps can count as insertions.
The **No names** column shows WER excluding proper nouns. Place a matching `<reference-stem>.names.txt` next to the reference YAML with whitespace-separated, case-sensitive alphanumeric tokens. List each part of a hyphenated name separately. The supplied lists cover people, teams, venues, competitions, places and calendar names. Check ambiguous words such as Cash before reusing a list on another transcript.

The scorer keeps the full alignment and removes marked reference words from the denominator and their substitutions and deletions from the numerator. Misspellings aligned to names drop out. Insertions still count, including extra words in a split name. Missing lists and all-name references yield `n/a`. Rows stay ranked by full WER.


## License

Licensed under the Apache-2.0 license. See [LICENSE](../../../LICENSE).

## Contributing

Contributors and AI agents: see [AGENTS.md](../../../AGENTS.md) and [docs/contribution-guide.md](../../../docs/contribution-guide.md).
