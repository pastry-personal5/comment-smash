# P1-M4 Match context for file transcription

Status: Archived

Evaluate whether supplying a match's teams, players, and managers improves the CLI's recognition of spoken names. Start with local WAV files and a manually reviewed roster.

## Scope

- Compare short text hints on local oMLX through alt-ai with Qwen3-ASR 1.7B BF16. A prompted Whisper comparison depends on separate connector qualification.
- Add opt-in context to file transcription and record the effective prompt in the result.
- Defer automated roster retrieval, live roster updates, realtime audio context, and transcript rewriting.

## Proper noun comparison

The [two-column scorer](../../../assets/archive/prototype/README.md#rank-transcripts-by-word-error-rate) and `make check` passed on the saved experiments. Cohere Transcribe 2.0 BF16 led both measures on each recording. These are the original runs before audio preprocessing.

| Recording | WER | Excluding proper nouns | Reference tokens removed |
|---|---:|---:|---:|
| EPL-0001 | 12.34% | 9.59% | 147 |
| EPL-0002 | 34.19% | 30.82% | 217 |
| EPL-0003 | 24.65% | 21.58% | 161 |
| Pooled | 1,105 / 4,463 (24.76%) | 851 / 3,938 (21.61%) | 525 |

On EPL-0001 Qwen BF16 went from 31.63% to 28.61% without a prompt and from 31.76% to 29.70% with the compact roster. On EPL-0002 Cohere with gain and high-pass filtering scored 33.35% and 30.26% respectively. Insertions remain in both scores.

## Completion checklist

- [x] Add the [source-linked Tottenham–Brighton matchday roster](../../../assets/archive/prototype/data/epl-0000/input-text/tottenham-hotspur-vs-brighton-and-hove-albion.yaml) and verify that the GUI loads it for caption correction.

- [x] Compare full WER and WER excluding proper nouns on all three recordings and test name substitutions, deletions and insertions.

- [x] Verify transcript result filenames under `data/epl-0000/output-text` start with the source WAV stem and `--`, and check the updated links.

- [x] Trace context through the CLI, alt-ai, and installed oMLX source. Document roster sources and the comparison plan.
- [ ] Select authorized commentary excerpts, verify their fixture rosters, and annotate spoken names before reviewing predictions.
- [x] Confirm that the local alt-ai checkout sends file prompts and record the connector's synthetic speech verification.
- [ ] Measure accuracy on match commentary against unprompted and wrong-roster controls.
- [x] Load the match YAML directly from the CLI, support both prompt variants, and record the exact text sent.
- [x] Verify that existing configs still work and unsupported routes and models reject prompts.
- [x] Pass the approved Cargo gate and save the prompted and unprompted experiment results separately.

See the [architecture and research plan](milestone-04-match-context-architecture-for-prototype.md).

## Ground-truth word error rates

- [x] Add a read-only [`error-rates` command](../../../assets/archive/prototype/README.md#rank-transcripts-by-word-error-rate) that matches result YAMLs to the supplied ground truth by recording and ranks each recording's results by word error rate.
- [x] [Test](../../../assets/archive/prototype/tests/error_rates.rs) normalization, unresolved speech, edit counts, missing and duplicate references, and recording mismatches.
- [x] Run the command on the local experiments, report coverage and scores, and pass the [CLI gate](milestone-02-file-transcription-cli-architecture-for-prototype.md#evaluation-and-validation). Formatting, Clippy and all 10 tests passed. An independent word alignment confirmed Cohere's 188 edits.

On December 28, 2026, the [Astra reference for `epl-0001.wav`](../../../assets/archive/prototype/data/epl-0000/output-text/openai-astra-6.3-high/epl-0001--openai-astra-6.3-high.yaml) yielded 1,524 words after excluding seven `[unclear]` markers. Of 15 results, [Cohere](../../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0001--1.yaml) had the lowest WER at 12.34% (98 substitutions, 69 deletions, 21 insertions). The command skipped 10 results for `epl-0002.wav` and 12 for `epl-0003.wav` because they lacked references.

In the [Aston Villa–Leeds experiment](#aston-villa-vs-leeds-united), Qwen BF16 scored 31.63% unprompted, 31.76% with the compact roster, 32.87% with teams only and 35.50% with the unrelated roster. These scores cover all commentary words. Accuracy on spoken names remains open.

## Transcript comparison reports

- [x] Publish an `epl-0001` Markdown report in each experiment folder and a [cross-experiment summary](../../../assets/archive/prototype/data/epl-0000/output-text/openai-astra-6.3-high/epl-0001-comparison.md) in the reference folder.
- [x] Compare all 15 results against the reference side by side across 27 windows. Identify inferred boundaries for continuous sessions and label empty output.
- [x] Verify the scores against `error-rates`, the displayed text against the YAMLs, and the links between reports and sources. All 405 comparison rows and the 27 overview rows matched the source transcripts. All 111 checked links resolved.

## Full-recording experiment checklist

- [x] Add a source-linked match sheet for Newcastle United vs Manchester City with both official matchday squads.
- [x] Replay all three local WAVs end to end using unprompted file, compact-roster file, full-roster file, and realtime modes. Run the Newcastle recording with its own roster and with the Aston Villa–Leeds roster as an unrelated control.
- [x] Record file chunk timestamps and run consecutive 30-second realtime sessions for timestamped realtime text, alongside the continuous sessions.
- [x] Repeat the timestamped realtime runs with adjusted gain after measuring the effect of the original audio levels.
- [x] Validate full input coverage and compare each variant to the unprompted file result for the same WAV.
- [x] Save transcripts, run settings, and a results summary together in a separate experiment directory.

See the [full-recording experiment results](../../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/README.md).

## Aston Villa vs Leeds United

Replayed the full local `epl-0001.wav` recording (13:13.301) with `Qwen3-ASR-1.7B-bf16`, oMLX 0.8.9, and alt-ai `53c401b`. The four file runs shared the same English setting and 27 spans of at most 30 seconds. The unprompted WebSocket run sent the recording as one continuous session at the rate the server accepted audio. Its elapsed time measures replay processing, not wall-clock listening. [Match YAML](../../../assets/archive/prototype/data/epl-0000/input-text/aston-villa-vs-leeds-united.yaml)

| Result | Elapsed | Word edits vs unprompted file | Exact full-name appearances | Appearances outside verbatim prompt spans |
|---|---:|---:|---:|---:|
| [File, unprompted](../../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-aston-villa-leeds/epl-0001--file-unprompted.yaml) | 20.690 s | 0 | 4 | 4 |
| [File, teams only](../../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-aston-villa-leeds/epl-0001--file-teams.yaml) | 20.335 s | 179 | 5 | 5 |
| [File, compact roster](../../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-aston-villa-leeds/epl-0001--file-roster.yaml) | 21.376 s | 223 | 24 | 8 |
| [File, unrelated roster](../../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-aston-villa-leeds/epl-0001--file-unrelated.yaml) | 21.508 s | 245 | 4 | 4 |
| [Realtime, unprompted](../../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-aston-villa-leeds/epl-0001--realtime-unprompted.yaml) | 16.741 s | 359 | 4 | 4 |

All five results passed CLI structural validation and covered the full recording. The edit counts compare model outputs using the CLI's word alignment. Name counts are case-insensitive matches to complete player and manager names from the match YAML, with spelling and diacritics preserved. All three prompted runs reproduced their exact prompt in the 12:30–13:00 span, including the unrelated Manchester City–Newcastle roster. This accounts for 16 of the 24 appearances in the compact roster run. Human-verified annotations, name precision and recall, and confirmation on a second match remain open.

## EPL-0002 Cohere preprocessing experiment

- [x] Add opt-in gain, rumble filtering and combined file processing with recorded settings and PCM tests.
- [x] Run the CLI gate and compare three Cohere runs with the saved unprocessed result using Astra WER.

Formatting, Clippy and 12 tests passed. The [Cohere experiment](../../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0002-comparison.md#experimental-preprocessing) includes a fresh control and all three treatments.
