# Strategies for accurate live football captions

Status: Draft

The [goal](../archive/prototype/product-behavior-for-prototype.md) is to let a viewer follow English football commentary as play unfolds. The strongest candidate to test is a clear audio feed with frequent, overlapping transcriptions from Cohere and a separate check for disputed names. Compare that with native streaming on how often the right player stays on screen before the next pass.

## What limits accuracy today?

On 2026-12-28, [`error-rates`](../../assets/archive/prototype/README.md#rank-transcripts-by-word-error-rate) scored 41 saved results, including repeats, against the designated Astra transcripts. The [three recordings](../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/README.md) cover 41 minutes 48 seconds and two fixtures. EPL-0001 and EPL-0002 are both Villa–Leeds. EPL-0003 is Newcastle–Manchester City. These are replay results. We have no measured live GUI WER or word-to-screen delay on these matches.

| Word error rate, lower is better | [EPL-0001](../../assets/archive/prototype/data/epl-0000/output-text/openai-astra-6.3-high/epl-0001-comparison.md) | [EPL-0002](../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0002-comparison.md) | [EPL-0003](../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0003-comparison.md) |
|---|---:|---:|---:|
| Reference words | 1,524 | 2,018 | 921 |
| **Cohere Transcribe 2.0 BF16, plain** | **12.34%** | **34.19%** | **24.65%** |
| Same run, excluding proper nouns | 9.59% | 30.82% | 21.58% |
| Qwen3-ASR 1.7B BF16, plain | 31.63% | 408.57% | 45.06% |
| Qwen, matching compact roster | 31.76% | 72.79% | 55.92% |
| Qwen, matching full roster | 35.96% | 127.40% | 77.96% |
| Qwen, continuous realtime replay, plain | 35.76% | 50.20% | 84.58% |
| Whisper large-v3 turbo FP16, plain | 54.20% | 71.70% | 65.80% |

The file runs above use untreated audio in adjacent 30-second windows. On EPL-0002, [one runaway Qwen reply](../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/README.md#observations) contained 7,282 words. Even removing 04:00–04:30 from both sides and realigning the remaining 1,955 reference words gives 52.74% for plain Qwen and 33.30% for Cohere. The GUI now cancels runaway replies, so the 408.57% result cannot stand in for the current prototype.

### How much can better names help?

Across untreated Cohere files, **1,105 edits / 4,463 words = 24.76% WER**. There were 577 substitutions, 220 deletions and 308 insertions. The [proper noun mask](../archive/phase-1/milestone-04-match-context-overview-for-prototype.md#proper-noun-comparison) removes 254 substitutions or deletions on 525 tokens. It covers clubs, places and dates as well as people, and keeps all insertions. That leaves 851 edits / 3,938 words, or 21.61%.

Reaching the [earlier aspiration of 10%](match-feasibility.md#how-to-compare-runs) would require eliminating 659 edits on these recordings. Even fixing all 254 marked errors at the original alignment would leave **19.07%** on the original denominator. The mask cannot tell us how often the viewer saw the right player.

### Where to listen first

The [Astra references](../../assets/archive/prototype/data/epl-0000/output-text/openai-astra-6.3-high/) exclude unrelated voices and crowd chants. The scorer removes `[unclear]` from the reference and counts every candidate word. Grouping untreated Cohere's errors by reference window reveals a concentration of insertions.

| Reference window | Windows | Words | Edits | Insertions | Edits / words |
|---|---:|---:|---:|---:|---:|
| At least one `[unclear]` | 34 | 1,572 | 601 | 246 | 38.23% |
| No marker | 52 | 2,891 | 504 | 62 | 17.43% |

This breakdown preserves the [whole-recording alignment](../../assets/archive/prototype/src/evaluate.rs). Assign substitutions and deletions to the reference word's window and insertions to the next reference word, or the last window at the end. A marker flags the entire window for this comparison. It cannot establish which extra words were spoken.

On [EPL-0002](../../assets/archive/prototype/data/epl-0000/output-text/openai-astra-6.3-high/epl-0002--openai-astra-6.3-high.yaml), the review notes mention clattering around 11:03 and running water around 16:30–17:25. Listen for obscured commentary, other voices and invented text separately. The 20 windows without a marker on this recording still account for 275 edits / 1,050 words (26.19%).

## Why a faster model alone would still leave captions late

The [first GUI](../archive/phase-1/milestone-05-live-gui-prototype-architecture-for-prototype.md) used Qwen realtime. In [separate CLI replays](../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/README.md#observations), only 17 of 86 realtime windows produced text at original levels. Raising gain 8× restored text in all 86, including a 72-second runaway decode. The [current GUI](../archive/phase-1/milestone-07-live-name-hints-architecture-for-prototype.md) detects speech relative to background noise and uploads whole phrases with names. It waits for a 0.7-second pause or buffers 15 seconds before choosing a cut in the final five seconds.

Applying the [capture conversion](../../assets/archive/prototype/src/gui/capture.rs) and [phrase rules](../../assets/archive/prototype/src/gui/phrase.rs) to the saved WAVs gives an estimate of the **wait before upload**.

| Recording | Phrases | Forced cuts | Median wait | 95th percentile |
|---|---:|---:|---:|---:|
| EPL-0001 | 102 | 19 | 5.3 s | 13.2 s |
| EPL-0002 | 163 | 38 | 5.9 s | 13.5 s |
| EPL-0003 | 68 | 11 | 5.2 s | 12.8 s |
| Pooled | 333 | 68 | **5.6 s** | **13.3 s** |

The simulation started each WAV fresh at its original level, averaged groups of three 48 kHz mono samples to 16 kHz, used sensitivity 8 and flushed at the end. For every 100 ms frame flagged as speech in an emitted phrase, the wait runs from frame end to the decision to release that phrase. Of 17,316 such frames, 14,309 waited over two seconds. Crowd noise can trigger the detector. This estimate excludes missed speech, queueing, inference, retries, joining and rendering. This review used no new model inference or live playback.

## Which strategies look strongest?

### 1. Improve the speech reaching the recognizer

Compare the same permitted passage through an existing direct or virtual input and through the room microphone, keeping the model and boundaries fixed. Check that normal viewing and playback quality survive. A direct feed removes room interference but still carries the stadium mix. If a separate commentary track or a clearer channel is available, compare it with the mix before downmixing. The saved mono WAVs cannot answer that question. [Capture options](audio-and-captions.md) · [Football broadcast study](https://www.isca-archive.org/eurospeech_2003/sturm03_eurospeech.pdf)

On [EPL-0002](../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0002-comparison.md#experimental-preprocessing), high-pass filtering plus gain improved Cohere from 34.19% to 33.35%. The combined treatment saved 29 edits in windows without an unclear marker and added 12 in marked windows. Filtering alone worsened WER to 34.99%. Gain raises crowd and voice together. A [speech enhancement study](https://arxiv.org/abs/2112.06068) also cautions that processing can distort cues the recognizer needs. Judge any enhancement by paired WER and missed short names.

The [adaptive detector](noisy-commentary-for-prototype.md) responds to loudness. A useful alternative is to let it suggest breaks while retaining quiet audio around them. Compare with continuous decoding to see which words the detector drops. Use both crowd-only audio and isolated one-word calls so a quieter transcript cannot win by suppressing speech.

### 2. Keep context while showing words during play

**Rolling Cohere** could transcribe the most recent six seconds every second while speech continues. Align overlapping results, confirm the common prefix of two successive readings of the unfinished text and allow only the newest words to change. Use pauses to finish the remaining text. Compare a longer window at the same update interval to test the value of extra context. The [Whisper-Streaming paper](https://aclanthology.org/2023.ijcnlp-demo.3/) describes this agreement principle. Shorter, independent files [hurt Qwen on synthetic long sentences](live-name-hints-for-prototype.md#long-sentences).

The untreated Cohere runs on [EPL-0001](../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0001--1.yaml), [EPL-0002](../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0002--2.yaml) and [EPL-0003](../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0003--3.yaml) took 32.8 seconds for about 2,508 seconds of audio. That makes repeated decoding plausible. A six-second window every second processes roughly six times the incoming audio, and short requests may cost disproportionately more. The [Cohere model card](https://huggingface.co/CohereLabs/cohere-transcribe-2.0#strengths-and-limitations) explicitly rules out native streaming and vocabulary prompts. It describes word timing, while the saved local results only have chunk boundaries. Repeated names, lost words at window edges and growing queue age could rule this approach out.

**[Voxtral Mini 4B Realtime](https://huggingface.co/mistralai/Voxtral-Mini-4B-Realtime-2602)** consumes audio incrementally. The [inspected oMLX route](omlx-and-models.md#which-checkpoints-merit-time) makes it a candidate for sustained play. Its local accuracy, delay and available controls remain open. Prefer it if it delivers more stable correct words before the next play at comparable final WER. A second, slower pass is worthwhile only if it fixes errors while the viewer can still use the correction.

**Switching models for whole passages** looks less promising. For each 30-second window, the comparison picked the fewest edits against Astra among plain Cohere, plain Qwen BF16 and Qwen BF16 with the matching compact roster, breaking ties in that order. Qwen won only 6 of 86 windows. Joining the selected transcripts and rescoring each recording gave 1,057 edits (23.68%) versus 1,105 (24.76%). Even with hindsight the gain was small.

### 3. Use the roster to check a disputed name

On [EPL-0003 at 01:00–01:30](../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0003-comparison.md), Cohere twice renders “Fernandez-Pardo” as “Fernandez Bardo” and hears “Hall” as “Paul”. [Qwen with the compact roster](../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/epl-0003--file-newcastle-compact-roster.yaml) gets one “Fernandez-Pardo” right but turns “Hall” into “Hole”. This is a reason to check a single name against the audio and leave ambiguous cases alone. Use a short list of spoken forms for the actual fixture. The GUI's [fixed Manchester United–Forest sheet](../../assets/archive/prototype/README.md#live-captions-prototype) matches neither fixture.

- [Qwen prompts](live-name-hints-for-prototype.md) raised synthetic name hits from 5/36 to 26–28/36. On [EPL-0002](../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/README.md#observations), the compact prompt appeared in 18/41 windows. Keep no-roster and unrelated-roster comparisons, copied-list cancellation and a check for genuine one-word calls.
- [Acoustic word spotting](https://www.isca-archive.org/interspeech_2024/andrusenko24_interspeech.html) compares names with frame-level speech evidence. [Cohere's timing head](https://arxiv.org/pdf/2612.19230#page=4) produces frame scores internally. Whether they can support spotting through a local runtime is unverified. Forcing a proposed spelling onto an interval cannot prove it was said.
- [Optional text correction](live-correction-for-prototype.md) took a median 0.51 seconds with acceptance rules and still introduced wrong names. Keep the original visible and score corrections separately, including changed scores, negations and who did what.
- If name errors persist on clear audio across fixtures, consider football-specific adaptation. An [Idiap soccer study](https://publications.idiap.ch/publications/show/5887) reported gains from roster prompting and decoder biasing after adapting Whisper Medium, with hallucinations before adaptation. Its entity metric and model differ from ours. Training would need reviewed, permitted commentary from more matches.

## What would change the recommendation?

Compare the current GUI, rolling Cohere and native streaming on identical audio at normal speed, with optional correction off. Keep the 30-second Cohere files as the accuracy benchmark. To separate model and segmentation effects, compare plain Cohere and plain Qwen on the same 16 kHz audio with both fixed windows and GUI phrase boundaries.

| Viewer question | Evidence that would decide it |
|---|---|
| Did I get the words? | Keep [Astra WER](../archive/phase-1/milestone-04-match-context-architecture-for-prototype.md#ground-truth-scoring) by recording and pooled, with substitutions, deletions and insertions. Review uncertain audio separately. |
| Did I get them in time? | On a manually timed sample, report the share of **all** spoken words correctly displayed within 1, 2 and 4 seconds of word end and unchanged thereafter. Misses stay in the denominator. These intervals are proposed for comparison. |
| Could I follow the pass? | Count correct player mentions stable before the next player is named. Report [precision and recall](football-names.md#does-context-help) by role, exact spelling, invented names per crowd-only hour and wrong-player substitutions. |
| Could I keep reading? | Record first visible and stable correct delay at median and p95, revisions per minute, longest speech gap, dropped seconds and queue age. [Caption stability research](https://research.google/blog/modeling-and-improving-text-stability-in-live-captions/) links flicker to viewing experience. |

Use [one clock from capture through display](experiment-record.md). Include goals, rapid passes, analysis, crowd-only stretches and the final words before Stop. Both existing fixtures have influenced these ideas. Confirm the trade-off on an unseen fixture with different voices and check for delay building over a full match. The [production architecture](../software-architecture.md) records the subsequent direct oMLX decision and keeps the performance comparison open.
