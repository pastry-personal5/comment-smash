# Football commentary model review

Status: Active

P1-M1 reopened on 2026-12-28. Use Cohere for the first transcript quality benchmark and Qwen for testing direct name input. These are experiment priorities for the reference Mac.

## What changed

On [EPL-0001](../../assets/archive/prototype/data/epl-0000/output-text/openai-astra-6.3-high/epl-0001-comparison.md), Cohere Transcribe 2.0 BF16 made 188 edits versus 480 for Qwen3-ASR 1.7B 8-bit and 482 for BF16. Whisper turbo deleted 351 words. The two-edit Qwen gap gives little reason to tune precision first. On [EPL-0002](../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0002-comparison.md), Cohere made 220 insertions and 125 deletions. Listen to insertion clusters and label crowd, secondary voices and invented speech separately before adjusting speech detection. Both recordings cover Villa–Leeds.

**Replay Bogle.** Searching case-insensitively for the whole word in the [Cohere](../../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0001-comparison.md) and [prompt](../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-aston-villa-leeds/epl-0001-comparison.md) tables gives these window hits against Astra. This checks spelling presence only.

| EPL-0001 window | Cohere | Qwen BF16 plain | Qwen BF16 compact |
|---|---|---|---|
| 00:30–01:00 | Vogel | Bobble | Bogle |
| 01:30–02:00 | missed | Bogle | missed |
| 06:00–06:30 | missed | missed | missed |

The compact list shifted which window succeeded. Overall Qwen WER went from 31.63% to 31.76%, full roster to 35.96%, unrelated roster to 35.50%. Inspect 12:30–13:00 for copied prompts. The [synthetic improvement](live-name-hints-for-prototype.md) from 5 to 26–28 of 36 mentions warrants a real-match test with annotated names.

## Prior work and model order

1. **Cohere Transcribe 2.0 BF16.** Reproduce English, 30 s, no prompt, decoder defaults. Compare 15 s and 30 s on identical audio. The [model card](https://huggingface.co/CohereLabs/cohere-transcribe-2.0) describes clean and verbatim output and forced alignment. Test both styles only if exposed. Alignment can locate suspect words. Verify local timing support and keep roster input out of this baseline until forwarding and model use are demonstrated.
2. **Qwen3-ASR 1.7B BF16.** Use [prompted file uploads](omlx-and-models.md) for the controlled roster comparison. Keep the existing copied-list filter and record discarded speech. Replay with the [15 s phrase limit](live-name-hints-for-prototype.md#long-sentences), adaptive speech detection and [runaway cancellation](noisy-commentary-for-prototype.md). Compare direct playback with microphone replay separately. The [8× gain result](../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/epl-0001-comparison.md) diagnoses a fixed gate on one recording. Check clipping before repeating it.
3. **Parakeet TDT v3 with a CTC word spotter.** If prompting still invents names, test whether the audio supports a candidate before replacing text. [Andrusenko et al.](https://www.isca-archive.org/interspeech_2024/andrusenko24_interspeech.html) describe searching acoustic scores for vocabulary terms. [NeMo](https://docs.nvidia.com/nemo-framework/user-guide/latest/nemotoolkit/asr/asr_customization/word_boosting.html) supports alternate forms. [FluidAudio](https://github.com/FluidInference/FluidAudio/blob/main/Documentation/ASR/CustomVocabulary.md) documents a Mac implementation. Compare boosting off, half default and default with identical aliases. This requires approval for a separate runtime.
4. **Voxtral Mini 4B Realtime** is the latency comparator if waiting for phrases dominates. Measure first text before stop and time to stable name. The inspected realtime route has no roster field. See the [streaming model research](alternative-live-asr-models.md) for the Mac runtime and roster-aware alternatives.

The [MUMIS football study](https://www.research.ed.ac.uk/en/publications/automatic-transcription-of-football-commentaries-in-the-mumis-pro/) measured player-name performance separately and found a substantial advantage from isolated commentary. If separate commentary audio is available, pair it with the broadcast mix at the same timestamps. Gain raises crowd and voice together.

## Next comparison

- Freeze English, audio boundaries and decoder defaults. Disable second-pass correction for raw scoring. On Qwen compare no prompt, 8 distinctive spoken forms selected before listening, all starters' spoken forms plus managers, and a length-matched unrelated list. Then add substitutes. Use one form per person, preserve multiword surnames and audit common words like Cash. Test an introductory sentence against commas at fixed membership.
- Annotate audible mentions against the [designated reference](../archive/phase-1/milestone-04-match-context-architecture-for-prototype.md#ground-truth-scoring) before inspecting predictions. Include managers and off-roster mentions. Apply the [name scoring rules](football-names.md) and report player and manager precision, recall and F1 separately, whole-file WER, copied windows, empty speech windows and p50/p95 speech-end to visible caption delay.
- Tune on EPL-0001, repeat on EPL-0002 and reserve a different fixture for confirmation. Prefer a roster only if recall improves without reducing precision or increasing WER versus the same model unprompted on held-out audio. Require zero copied lists reaching captions. Score optional correction separately. No new inference was performed in this review.
