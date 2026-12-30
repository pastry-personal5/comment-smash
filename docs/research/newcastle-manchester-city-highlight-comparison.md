# Newcastle–Manchester City highlight transcription comparison

Status: Done

This P1-M10 follow-up compares the locally available speech recognizers on the supplied Newcastle–Manchester City highlight, using oMLX directly. The file has no designated reference transcript, so comparison uses coverage, processing time, word agreement and timestamped spelling examples.

## Method

The [9:17 source WAV](../../assets/archive/prototype/data/epl-highlight-0000/input-audio/epl-highlight-0000.wav) is 48 kHz mono PCM16. It measured −26.7 dBFS mean and −8.7 dBFS peak in FFmpeg. The file comparison used the original level, resampled once to 16 kHz mono PCM16, in nineteen identical requests of up to 30 seconds.

All requests went directly to oMLX 0.8.9 with bundled MLX Audio 0.6.11. Cohere Transcribe 2.0 BF16 and both Voxtral checkpoints were registered on the main server. Qwen3-ASR 1.7B BF16 was available from the earlier roster experiment. The full-file runs used an isolated loopback instance and existing model files. Each run asked for English. Only the prompted Qwen run received the [compact match roster](../../assets/archive/prototype/data/epl-0000/input-text/newcastle-united-vs-manchester-city.yaml). The installed Voxtral implementation has no roster input. [Prior experiment and route findings](../archive/phase-1/milestone-10-voxtral-realtime-overview.md#roster-hints-follow-up)

Word agreement uses the [project CLI](../../assets/archive/prototype/README.md#validate-and-compare-results). It divides aligned matching lowercase alphanumeric words by the longer transcript's word count. The earlier Astra transcript covers a different recording and was excluded from scoring this highlight.

## Full highlight

Elapsed time sums the 19 HTTP requests, including the first request. The median uses requests 2–19 to reduce the effect of startup. File processing time measures transcription of already recorded audio.

| Run | Windows with text | Words | Total elapsed | Median after first |
|---|---:|---:|---:|---:|
| [Cohere Transcribe 2.0 BF16](../../assets/archive/prototype/data/epl-highlight-0000/output-text/p1-m10-model-comparison/epl-highlight-0000--cohere.yaml) | 19/19 | 1,211 | 5.84 s | 0.23 s |
| [Qwen3-ASR 1.7B BF16, no roster](../../assets/archive/prototype/data/epl-highlight-0000/output-text/p1-m10-model-comparison/epl-highlight-0000--qwen.yaml) | 19/19 | 1,207 | 15.78 s | 0.77 s |
| [Qwen3-ASR 1.7B BF16, roster](../../assets/archive/prototype/data/epl-highlight-0000/output-text/p1-m10-model-comparison/epl-highlight-0000--qwen-roster.yaml) | 19/19 | 1,215 | 15.64 s | 0.81 s |
| [Voxtral Realtime 4-bit](../../assets/archive/prototype/data/epl-highlight-0000/output-text/p1-m10-model-comparison/epl-highlight-0000--voxtral-4bit.yaml) | 19/19 | 1,196 | 114.50 s | 6.08 s |
| [Voxtral Realtime FP16](../../assets/archive/prototype/data/epl-highlight-0000/output-text/p1-m10-model-comparison/epl-highlight-0000--voxtral-fp16.yaml) | 19/19 | 1,200 | 532.34 s | 28.48 s |

Cohere had the shortest file-processing time. Of the two Voxtral checkpoints, 4-bit processed the highlight **4.65× faster** and had **98.58% word agreement** with FP16. All five runs captured the final score as Newcastle 1, Manchester City 2.

| Word agreement | Cohere | Qwen | Qwen with roster | Voxtral 4-bit | Voxtral FP16 |
|---|---:|---:|---:|---:|---:|
| Cohere | — | 94.47% | 94.65% | 94.05% | 94.47% |
| Qwen | | — | 96.13% | 93.04% | 93.29% |
| Qwen with roster | | | — | 92.84% | 93.00% |
| Voxtral 4-bit | | | | — | 98.58% |

### Roster effects in Qwen

The Qwen pair agreed on 96.13% of normalized words across the highlight. The roster changed several spellings that can be checked against the match sheet.

| Highlight window | Qwen without roster | Qwen with roster |
|---|---|---|
| 00:00–00:30, lineup | Ayoub Boughali | Ayyoub Bouaddi |
| 01:30–02:00, first goal | Harland in all three goal-call mentions | Haaland in all three mentions |
| 05:30–06:00, save and manager | Hornychek twice, Matthias Gisdler | Horníček twice, Matthias Jaissle |
| 08:30–09:00, save | Onuruma | Donnarumma |

Both Qwen runs rendered “Antoine Griezmann” in the lineup window, where Cohere, both Voxtral runs and the match sheet give Antoine Semenyo. The prompted run also changed “Geordie” to “Jordy” in that window. These examples show gains on some names alongside residual name and ordinary-word errors. They do not establish an overall change in WER.

## Paced Voxtral replay

Both checkpoints received the same 01:30–02:00 first-goal passage via the main oMLX realtime WebSocket at playback speed in 80 ms packets. Its PCM matched window four of the file experiment byte for byte. The timings start at replay or Stop and exclude GUI rendering.

| Native realtime checkpoint | Words | First text | Final response after Stop | Deltas before Stop |
|---|---:|---:|---:|---:|
| [Voxtral 4-bit](../../assets/archive/prototype/data/epl-highlight-0000/output-text/p1-m10-model-comparison/epl-highlight-0000--native-voxtral-4bit.yaml) | 46 | 1.30 s | 0.49 s | 55/55 |
| [Voxtral FP16](../../assets/archive/prototype/data/epl-highlight-0000/output-text/p1-m10-model-comparison/epl-highlight-0000--native-voxtral-fp16.yaml) | 57 | 2.58 s | 11.25 s | 43/79 |

Both native runs emitted commentary, unlike the earlier EPL-0003 replay. On this passage, realtime 4-bit skipped the buildup between the header and the goal and rendered “Haaland” as “Harlan.” Its file run included that buildup and spelled Haaland correctly. Realtime FP16 retained the buildup and the Haaland spelling, but still had 36 deltas left after Stop. This single passage shows why the near-identical Voxtral file transcripts cannot establish live equivalence.
