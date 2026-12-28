# P1-M4 Match context for file transcription

Status: Active

Evaluate whether supplying a match's teams, players, and managers improves the CLI's recognition of spoken names. Start with local WAV files and a manually reviewed roster.

## Scope

- Compare short text hints on local oMLX through alt-ai with Qwen3-ASR 1.7B BF16. A prompted Whisper comparison depends on separate connector qualification.
- Add opt-in context to file transcription and record the effective prompt in the result.
- Defer automated roster retrieval, live roster updates, realtime audio context, and transcript rewriting.

## Completion checklist

- [x] Trace context through the CLI, alt-ai, and installed oMLX source. Document roster sources and the comparison plan.
- [ ] Select authorized commentary excerpts, verify their fixture rosters, and annotate spoken names before reviewing predictions.
- [x] Confirm that the local alt-ai checkout sends file prompts and record the connector's synthetic speech verification.
- [ ] Measure accuracy on match commentary against unprompted and wrong-roster controls.
- [x] Load the match YAML directly from the CLI, support both prompt variants, and record the exact text sent.
- [x] Verify that existing configs still work and unsupported routes and models reject prompts.
- [x] Pass the approved Cargo gate and save the prompted and unprompted experiment results separately.

See the [architecture and research plan](milestone-04-match-context-architecture.md).

## Full-recording experiment checklist

- [x] Add a source-linked match sheet for Newcastle United vs Manchester City with both official matchday squads.
- [x] Replay all three local WAVs end to end using unprompted file, compact-roster file, full-roster file, and realtime modes. Run the Newcastle recording with its own roster and with the Aston Villa–Leeds roster as an unrelated control.
- [x] Record file chunk timestamps and run consecutive 30-second realtime sessions for timestamped realtime text, alongside the continuous sessions.
- [x] Repeat the timestamped realtime runs with adjusted gain after measuring the effect of the original audio levels.
- [x] Validate full input coverage and compare each variant to the unprompted file result for the same WAV.
- [x] Save transcripts, run settings, and a results summary together in a separate experiment directory.

See the [full-recording experiment results](../../data/results/p1-m4-full-recordings/README.md).

## Aston Villa vs Leeds United

Replayed the full local `epl-0001.wav` recording (13:13.301) with `Qwen3-ASR-1.7B-bf16`, oMLX 0.8.9, and alt-ai `53c401b`. The four file runs shared the same English setting and 27 spans of at most 30 seconds. The unprompted WebSocket run sent the recording as one continuous session at the rate the server accepted audio. Its elapsed time measures replay processing, not wall-clock listening. [Match YAML](../../data/epl-2026-12-26/aston-villa-vs-leeds-united.yaml)

| Result | Elapsed | Word edits vs unprompted file | Exact full-name appearances | Appearances outside verbatim prompt spans |
|---|---:|---:|---:|---:|
| [File, unprompted](../../data/results/p1-m4-aston-villa-leeds/file-unprompted.yaml) | 20.690 s | 0 | 4 | 4 |
| [File, teams only](../../data/results/p1-m4-aston-villa-leeds/file-teams.yaml) | 20.335 s | 179 | 5 | 5 |
| [File, compact roster](../../data/results/p1-m4-aston-villa-leeds/file-roster.yaml) | 21.376 s | 223 | 24 | 8 |
| [File, unrelated roster](../../data/results/p1-m4-aston-villa-leeds/file-unrelated.yaml) | 21.508 s | 245 | 4 | 4 |
| [Realtime, unprompted](../../data/results/p1-m4-aston-villa-leeds/realtime-unprompted.yaml) | 16.741 s | 359 | 4 | 4 |

All five results passed CLI structural validation and covered the full recording. The edit counts compare model outputs using the CLI's word alignment. Name counts are case-insensitive matches to complete player and manager names from the match YAML, with spelling and diacritics preserved. All three prompted runs reproduced their exact prompt in the 12:30–13:00 span, including the unrelated Manchester City–Newcastle roster. This accounts for 16 of the 24 appearances in the compact roster run. Human-verified annotations, name precision and recall, and confirmation on a second match remain open.

## EPL-0002 Cohere preprocessing experiment

- [x] Add opt-in gain, rumble filtering and combined file processing with recorded settings and PCM tests.
- [x] Run the CLI gate and compare three Cohere runs with the saved unprocessed result using Astra WER.

Formatting, Clippy and 12 tests passed. The [Cohere experiment](../../data/epl-0000/output-text/cohere-test/epl-0002-comparison.md#experimental-preprocessing) includes a fresh control and all three treatments.
