# P1-M4 Match context architecture

Status: Archived

The CLI can send optional match context to Qwen3-ASR through the local alt-ai checkout. The experiment compares prompted and unprompted transcriptions of the same commentary.

## What reaches the model

| Layer | Evidence | Implication |
|---|---|---|
| Comment Smash | `src/config.rs` accepts `decoder.prompt` or reads a prompt from the match YAML. `src/main.rs` sends each WAV chunk with alt-ai's `transcribe_file`. | Each chunk receives the same prompt. The result includes the text actually sent. |
| alt-ai local commit `53c401b` | `FileTranscriptionOptions::prompt` accepts optional UTF-8 text and sends it verbatim in multipart uploads with `stream=true`. The connector admits prompted requests only for `Qwen3-ASR-1.7B-bf16` on oMLX 0.8.9 or a later compatible 0.x release. | The CLI already uses this checkout via a Cargo path dependency. The checkout still reports version 6.4.0, so identify prompt support by commit. The released v6.4.0 tag predates the field. |
| Installed oMLX 0.8.9 | The file endpoint accepts multipart `prompt` in both response modes. The engine can ignore it when the model signature has no compatible parameter. | Verify with `stream=true`, which matches the CLI. HTTP success alone is insufficient evidence that the model used the prompt. |
| Qwen3-ASR | The installed token-streaming adapter passes `system_prompt` to MLX Audio, which inserts the text into the system turn. | Start with a short fixture description and likely spellings in the commentary language. |
| Whisper | The installed oMLX segmented-response path passes `initial_prompt` to MLX Audio as a decoder prefix. oMLX documents a window of roughly 224 tokens. | alt-ai returns `CapabilityUnverified` for prompted Whisper. Treat a transcript-style prefix as a candidate for separate qualification. |
| Realtime | The installed WebSocket route creates the transcription session with language only. | In the CLI, `--api file` streams text after the upload. The prompt experiment applies to that mode. |

alt-ai's P6-M5 verification used identical synthesized WAV audio with and without a prompt. The prompted run produced the expected spellings “Martin Ødegaard” and “Dominik Szoboszlai.” Separate direct oMLX probes found cases where a correct roster made no difference and an unrelated roster changed an error. The connector also has fixtures covering prompt omission, verbatim Unicode transport, and request limits. See the [Aston Villa–Leeds experiment](milestone-04-match-context-overview-for-prototype.md#aston-villa-vs-leeds-united) for results on match commentary. [oMLX prompt design](https://github.com/jundot/omlx/issues/2078) · [Qwen reference implementation](https://github.com/QwenLM/Qwen3-ASR/blob/main/qwen_asr/inference/qwen3_asr.py) · [Whisper reference implementation](https://github.com/openai/whisper/blob/main/whisper/transcribe.py)

## What to give the model

Use a local match sheet keyed by fixture date and both teams. Start with official league or club match sheets for starters and named substitutes, and verify the managers as of the match date. Keep canonical spellings and diacritics. Add a few likely spoken forms, such as a club abbreviation, surname, or familiar nickname. Keep multiword names together and flag shared surnames in the evaluation sheet.

StatsBomb Open Data supplies match and lineup JSON for selected competitions and seasons and describes attribution for shared analyses. football-data.org is a candidate for broader coverage and asks for visible attribution. Verify coverage and applicable terms before choosing or bundling a provider. [StatsBomb Open Data](https://github.com/hudl/open-data) · [football-data.org FAQ](https://www.football-data.org/documentation/faq)

Try these forms using fictional names for illustration.

- **Qwen3-ASR system context.** “English football commentary. Harbour City vs Northbridge Athletic. Likely spoken names include Inés Duarte (Duarte), Mara Jónsdóttir (Jónsdóttir), and coach Leila Mensah (Mensah). Transcribe the speech using these spellings where appropriate.”
- **Whisper transcript prefix.** “Harbour City, Northbridge Athletic, Inés Duarte, Mara Jónsdóttir, Leila Mensah.”

Keep initial hints short. Compare a fuller lineup with substitutes and both managers as a separate variant. Omit scores, match events, and predicted commentary to avoid supplying phrases the audio may never contain.

## First experiment

1. Select short excerpts from authorized local WAVs and verify the fixtures independently of filenames and model outputs. Reserve excerpts from a separate match for confirmation. Annotate team, player, and manager mentions, correct spellings, and approximate times. Include ordinary speech without names and crowd-only audio.
2. Send identical WAV bytes via alt-ai's prompted file API for every condition, starting with `Qwen3-ASR-1.7B-bf16`. Hold checkpoint, server and runtime versions, language, WAV boundaries, and other settings fixed. Use the configured loopback credential and keep it out of the experiment record.
3. Compare no prompt, both team names only, team names with a compact roster, and a similarly sized unrelated roster. Compare the full lineup variant to the compact roster after the initial runs. Save each rendered prompt and raw output.
4. Report precision and recall for team and person mentions, with counts. Score exact spelling and ambiguous mentions separately. Count names inserted into crowd-only audio and ordinary speech. Measure word error rate against human-verified text and record time to first text and completion. Use M3's tooling for word differences where applicable. The archived Whisper results measure model agreement, so use the annotations to judge accuracy.
5. Prefer the shortest prompt that improves name recall on the reserved match without adding false names or materially degrading word error rate or response time. Agree on any measured trade-off before implementing.

## CLI integration

- Use `FileTranscriptionOptions::prompt` from alt-ai commit `53c401b` or a later revision containing it. Keep the existing file transcription path and record the actual alt-ai revision when building.
- Set `decoder.prompt` in the run config, or use `--match-context MATCH.yaml` with `--context-prompt teams` or the default `roster`. The match YAML supplies the prewritten `transcription_context.teams_only_prompt` or `transcription_context.compact_roster_prompt`. The CLI rejects combining both prompt sources and records the effective text in the resolved config and sent options.
- Reject blank prompts and prompts for unqualified models or the realtime route before starting transcription. alt-ai already checks the WAV-plus-prompt payload and the encoded multipart size against the request budget. Continue to load older run configs and results that omit context.
- Verify prompt transport and result provenance, then apply the [approved CLI gate](milestone-02-file-transcription-cli-architecture-for-prototype.md#evaluation-and-validation).

## Ground-truth scoring

Expose `error-rates` in `src/main.rs`. Use the YAMLs under `data/epl-0000/output-text/openai-astra-6.3-high` as ground truth. Scan the other experiment folders for `<WAV stem>--<variant>.yaml` reports, or accept a specific result or directory. Match on `metadata.input.file_name` and require identical recording metadata. Report missing ground truth and reject duplicate or empty references.

Reuse the [P1-M3 validation and word alignment](milestone-03-transcription-evaluation-architecture-for-prototype.md) in `src/evaluate.rs`. Remove literal `[unclear]` review markers from the reference before normalization. Score the entire transcript across chunk boundaries, keeping all candidate words. Rank results within each recording and show the edit breakdown. Leave the original reports untouched. Name precision and recall still require separate annotations.

### Proper noun comparison

Use the [reference token lists](../../../assets/archive/prototype/README.md#rank-transcripts-by-word-error-rate) to mask proper nouns after whole-file alignment. This keeps the same edit decisions for both columns. Review each list against its own reference because sentence capitalization and common-word surnames can be ambiguous.
