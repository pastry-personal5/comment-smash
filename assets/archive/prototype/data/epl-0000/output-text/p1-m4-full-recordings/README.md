# Full-recording transcription experiments

Status: Complete

This experiment compares file and realtime transcription over three complete local WAVs from Premier League Matchweek 17 on 26 December 2026. The recordings contain 41:47.594 of commentary across two fixtures.

| Input | Fixture | Duration | 30-second windows |
|---|---|---:|---:|
| `epl-0001.wav` | Aston Villa vs Leeds United | 13:13.301 | 27 |
| `epl-0002.wav` | Aston Villa vs Leeds United | 20:03.243 | 41 |
| `epl-0003.wav` | Newcastle United vs Manchester City | 8:31.050 | 18 |

Fixture assignments are based on team and player mentions in the recordings' transcripts, cross-checked with the lineups. The fixture metadata and source links are included with the runs. [Aston Villa–Leeds YAML](match-context.yaml) · [Newcastle–Manchester City YAML](newcastle-match-context.yaml)

## Run settings and timestamps

- Qwen3-ASR-1.7B-bf16 with English on oMLX 0.8.9, via alt-ai 6.4.0 revision `53c401b`. Runs used the same local Mac and ran sequentially. Model load state was unrecorded.
- File uploads used adjacent 30-second WAV windows with the final window trimmed to the last sample. Each prompted request used the same text. Compact runs used `--match-context`. Full-roster runs used `decoder.prompt` generated from the managers, starting XIs, and benches. Both Aston Villa prompts also ran against the Newcastle recording as unrelated-roster controls. [Base config](unprompted-config.yaml) · [Aston Villa full-roster config](full-roster-config.yaml) · [Newcastle full-roster config](newcastle-full-roster-config.yaml)
- Continuous realtime runs used one unprompted WebSocket session per recording. The CLI resampled to mono 16 kHz PCM and sent audio as fast as the service accepted it. Elapsed time measures replay throughput. Caption arrival latency during normal-speed listening was outside this experiment.
- Windowed realtime runs used the same 30-second source boundaries as the file runs, opening a fresh realtime session for each window. The combined YAML records each window's `start_ms`, `end_ms`, and `session_elapsed_ms`. Total elapsed time is the sum of those sessions and excludes splitting, resampling, and CLI overhead. Both routes report offsets from the start of the WAV, so `240000`–`270000` means 04:00–04:30 into the recording. Individual words can occur anywhere inside their window.
- The gain-adjusted realtime runs used the same windows after resampling to 16 kHz mono PCM16 and applying 8× gain (+18.1 dB). Samples exceeding the PCM16 range were clamped. This affected 7, 2,503, and 0 samples across the three recordings respectively. The source WAVs were read in place.

## Results

All 20 reports passed the CLI's structural validation and covered the full input duration. The 17 variants also have a stored comparison against their file baseline.

Word edits use the unprompted file transcript for the same WAV as the baseline. Exact names count complete player and manager names for the recording's fixture, ignoring case while preserving spelling and accents. The second count excludes windows with at least 12 consecutive normalized words copied from the roster prompt. The experiment used no human-verified transcripts, so word error rate and name precision or recall are unavailable.

### `epl-0001.wav`

| Transcript | Elapsed | Text spans | Words | Word edits | Exact names, all / outside prompt echoes |
|---|---:|---:|---:|---:|---:|
| [File, unprompted](epl-0001--file-unprompted.yaml) | 20.360 s | 27/27 | 1384 | — | 4 / 4 |
| [File, compact roster](epl-0001--file-compact-roster.yaml) | 21.295 s | 27/27 | 1385 | 223 | 24 / 8 |
| [File, full roster](epl-0001--file-full-roster.yaml) | 22.725 s | 27/27 | 1458 | 297 | 51 / 9 |
| [Realtime, continuous](epl-0001--realtime.yaml) | 16.546 s | 1/1 | 1345 | 359 | 4 / 4 |
| [Realtime, 30-second windows](epl-0001--realtime-windows.yaml) | 1.175 s | 0/27 | 0 | 1384 | 0 / 0 |
| [Realtime, 30-second windows with gain](epl-0001--realtime-gain-windows.yaml) | 18.404 s | 27/27 | 1373 | 171 | 3 / 3 |

### `epl-0002.wav`

| Transcript | Elapsed | Text spans | Words | Word edits | Exact names, all / outside prompt echoes |
|---|---:|---:|---:|---:|---:|
| [File, unprompted](epl-0002--file-unprompted.yaml) | 97.781 s | 41/41 | 8808 | — | 8 / 8 |
| [File, compact roster](epl-0002--file-compact-roster.yaml) | 38.276 s | 41/41 | 2096 | 8257 | 295 / 9 |
| [File, full roster](epl-0002--file-full-roster.yaml) | 59.529 s | 41/41 | 3325 | 8348 | 790 / 10 |
| [Realtime, continuous](epl-0002--realtime.yaml) | 20.970 s | 1/1 | 1621 | 7983 | 8 / 8 |
| [Realtime, 30-second windows](epl-0002--realtime-windows.yaml) | 10.457 s | 17/41 | 636 | 8361 | 1 / 1 |
| [Realtime, 30-second windows with gain](epl-0002--realtime-gain-windows.yaml) | 96.075 s | 41/41 | 8666 | 5106 | 10 / 10 |

### `epl-0003.wav`

| Transcript | Elapsed | Text spans | Words | Word edits | Exact names, all / outside prompt echoes |
|---|---:|---:|---:|---:|---:|
| [File, unprompted](epl-0003--file-unprompted.yaml) | 13.497 s | 18/18 | 876 | — | 9 / 9 |
| [File, compact roster (unrelated)](epl-0003--file-compact-roster.yaml) | 14.188 s | 18/18 | 843 | 353 | 6 / 6 |
| [File, full roster (unrelated)](epl-0003--file-full-roster.yaml) | 16.838 s | 18/18 | 1010 | 466 | 6 / 6 |
| [File, Newcastle compact roster](epl-0003--file-newcastle-compact-roster.yaml) | 15.480 s | 18/18 | 951 | 352 | 59 / 11 |
| [File, Newcastle full roster](epl-0003--file-newcastle-full-roster.yaml) | 19.375 s | 18/18 | 1142 | 596 | 161 / 9 |
| [Realtime, continuous](epl-0003--realtime.yaml) | 2.793 s | 1/1 | 228 | 744 | 3 / 3 |
| [Realtime, 30-second windows](epl-0003--realtime-windows.yaml) | 0.753 s | 0/18 | 0 | 876 | 0 / 0 |
| [Realtime, 30-second windows with gain](epl-0003--realtime-gain-windows.yaml) | 11.911 s | 18/18 | 849 | 208 | 9 / 9 |

## Observations

- On `epl-0001`, the full roster raised exact-name appearances from 4 to 51. After excluding the prompt-copying window at 12:30–13:00, 9 appearances remained. The compact roster had 8 outside that window.
- On `epl-0002`, the 04:00–04:30 unprompted file chunk contained 7,282 words, including 909 copies of one phrase. That output dominates the word-edit totals against this baseline. The compact roster appeared in 18 of 41 windows and the full roster in 19 of 41. The exact-name counts fell from 295 to 9 and from 790 to 10, respectively, after excluding those windows.
- On `epl-0003`, the unrelated Aston Villa–Leeds prompt appeared in three windows in each roster run. The matched Newcastle compact and full prompts also appeared in the output. The matched compact run had 11 exact names outside the flagged windows, compared with 9 in the unprompted file run.
- At original levels, only 17 of 86 realtime windows returned text. The installed segmented realtime backend checks RMS in 100 ms frames. Its end-of-session decode requires three frames at or above `0.01` RMS (about −40 dBFS). After resampling, the numbers of source windows meeting that gate were 0 of 27, 17 of 41, and 0 of 18, matching the text-bearing window counts. The continuous Newcastle result had 228 words against 876 for file mode. Full input timing coverage is possible with little or no recognized text.
- At 8× gain, all 86 realtime windows returned text. The 04:00–04:30 window on `epl-0002` still repeated a phrase for most of its 7,021 words and took 72.189 seconds to process.
