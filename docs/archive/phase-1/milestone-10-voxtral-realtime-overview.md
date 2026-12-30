# P1-M10 Voxtral Realtime transcription experiment

Status: Archived

Compare `Voxtral-Mini-4B-Realtime-2602-fp16` and `Voxtral-Mini-4B-Realtime-2602-4bit` on the same saved football commentary. This owner-requested experiment proceeds while P1-M9 planning is deferred.

## Results

On 2026-12-29 the reference Mac replayed EPL-0003 at 01:00–03:00 through oMLX 0.8.9's native realtime WebSocket. Both checkpoints returned a final event with no text, at the original recording level and with 8× gain. The original input peaked at 2.66% of full scale and had a median 100 ms RMS of 0.21%. The amplified input peaked at 21.26% with no clipping. The [saved Cohere 30-second file transcription](../../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0003--3.yaml) scores 24.31% WER on the same four reference windows.

| Checkpoint | Input gain | Realtime WER | Time after Stop to final event | Saved result |
|---|---:|---:|---:|---|
| FP16 | 1× | 100.00% | 47.27 s | [FP16 original level](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/epl-0003-0100-0300--fp16.yaml) |
| 4-bit | 1× | 100.00% | 0.50 s | [4-bit original level](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/epl-0003-0100-0300--4bit.yaml) |
| FP16 | 8× | 100.00% | 44.64 s | [FP16 with gain](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/epl-0003-0100-0300--fp16-gain8.yaml) |
| 4-bit | 8× | 100.00% | 0.49 s | [4-bit with gain](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/epl-0003-0100-0300--4bit-gain8.yaml) |

WER uses the 181 reference words in the four Astra windows after removing `[unclear]`. Each realtime run missed all 181 words. Audio packet writes stayed near capture pace. Timing is measured at the WebSocket client.

The direct oMLX file endpoint also returned only a period for both checkpoints on the 8× excerpt. The [FP16 file run](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/epl-0003-0100-0300--fp16-file-gain8.yaml) took 112.95 s and the [4-bit file run](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/epl-0003-0100-0300--4bit-file-gain8.yaml) took 24.59 s. Both scored 100% WER.

Both checkpoints also emitted zero words on a shorter 01:00–01:30 replay at 32× gain. That excerpt peaked at 84.77% of full scale without clipping. The [FP16 probe](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/epl-0003-0100-0130--fp16-gain32.yaml) took 14.99 s to finalize after Stop. The [4-bit probe](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/epl-0003-0100-0130--4bit-gain32.yaml) took 0.49 s.

### Clean speech control

On an 8.69 s macOS Samantha recording, both checkpoints correctly transcribed all 20 words, including Lewis Hall and Harvey Barnes. Both started sending text before Stop, with 4-bit emitting text earlier and finalizing sooner on this sample. The result shows the installed model and realtime path can emit valid text. The cause of the match-audio failure remains unresolved.

| Checkpoint | WER | First text from replay start | Time after Stop to final event | Saved transcript |
|---|---:|---:|---:|---|
| FP16 | 0.00% | 3.96 s | 4.96 s | [FP16 clean speech](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/samantha--fp16.yaml) |
| 4-bit | 0.00% | 2.06 s | 0.54 s | [4-bit clean speech](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/samantha--4bit.yaml) |

### Roster hints follow-up

The installed oMLX realtime route accepts the model and language but has no roster field. The file endpoint accepts `prompt` and forwards it to models with a named `system_prompt` or `initial_prompt` argument. Neither Voxtral checkpoint exposes either hook, and its streaming factory has no vocabulary argument. A pair of Voxtral requests with and without the file field would therefore use the same model inputs.

The supported comparison used Qwen3-ASR 1.7B BF16 through the direct file endpoint of an isolated oMLX 0.8.9 instance. Both conditions received the same four 30-second original-level PCM windows and English setting. Only the second condition received the [compact Newcastle–Manchester City roster](../../../assets/archive/prototype/data/epl-0000/input-text/newcastle-united-vs-manchester-city.yaml).

| Qwen condition | WER | Substitutions | Deletions | Insertions | Exact Fernandez-Pardo mentions at 01:00–01:30 |
|---|---:|---:|---:|---:|---:|
| [No roster](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/epl-0003-0100-0300--qwen-no-roster.yaml) | 55.80% | 68 | 24 | 9 | 0/2 |
| [Compact roster](../../../assets/archive/prototype/data/epl-0000/experiments/p1-m10-voxtral-realtime/epl-0003-0100-0300--qwen-compact-roster.yaml) | 61.88% | 75 | 18 | 19 | 1/2 |

The roster recovered one exact spelling of Fernandez-Pardo and recovered Haaland where the unprompted transcript read “Ireland” at 02:00–02:30. It added 11 total word errors across the excerpt. The two Fernandez-Pardo mentions are a spot check. The experiment did not score every player name.

### Highlight follow-up

The [Newcastle–Manchester City highlight comparison](../../research/newcastle-manchester-city-highlight-comparison.md) records full-file runs for both Voxtral checkpoints, Cohere and Qwen with and without the roster. It also records a paced Voxtral comparison on the first-goal passage. Both Voxtral checkpoints transcribed the highlight and produced text during that paced replay.

## Completion checklist

- [x] Confirm exact checkpoint identities, runtime and replay settings. The direct server reports oMLX 0.8.9 and lists both exact model IDs. Local weight and config download records identify their revisions.
- [x] Replay the same passage through both checkpoints and save output, including the final empty realtime transcripts and the clean speech control.
- [x] Score both against the corresponding [Astra reference](milestone-04-match-context-architecture-for-prototype.md#ground-truth-scoring) and report transcription accuracy and replay timing.
- [x] Verify the saved evidence and required project checks. The CLI reproduced all ten scores from independently extracted references. The build, format check, Clippy and all 13 CLI tests passed.
- [x] Verify roster support and run the paired Qwen3-ASR comparison through direct oMLX. Independent validation confirmed identical PCM hashes and reproduced both scores.
- [x] Replay the Newcastle–Manchester City highlight with the available local ASR checkpoints. All seven saved runs passed structural validation, and the word agreement and timings were independently reproduced from the results.
