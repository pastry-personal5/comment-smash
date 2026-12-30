# Alternative models for live football commentary

Status: Draft

Reviewed 2026-12-28 for P1-M1. Voxtral Mini 4B Realtime 2602 is the first candidate for testing whether captions can keep up through uninterrupted play on the existing Mac backend. Compare it with the current roster-aware Qwen prototype and the saved Cohere file results before choosing a live model.

The [Mac runner review](mac-asr-runners.md) checks the installed oMLX bundle, alternate runtimes and the limits of the current alt-ai audio interface.

## Voxtral Mini 4B Realtime 2602

Voxtral consumes incoming audio incrementally using a causal encoder and can emit text before a pause or the end of a file. The original weights are Apache 2.0. Mistral recommends a 480 ms model delay as a starting point. The table shows the trade-off on its English benchmarks. The delay is a model setting. Capture, computation, queueing and display add to the time a viewer actually waits. [Model card](https://huggingface.co/mistralai/Voxtral-Mini-4B-Realtime-2602) · [Technical report, Table 3](https://arxiv.org/html/2602.11298v1#S5)

| Configured delay | English short-form WER | English long-form WER |
|---:|---:|---:|
| 240 ms | 9.95% | 9.29% |
| 480 ms | 8.47% | 7.73% |
| 960 ms | 7.94% | 7.13% |
| 2,400 ms | 7.72% | 6.93% |

Noise deserves its own test. Bluejay Labs measured the hosted 2602 model at 7.56% English WER. On its paired 100-clip subset, WER rose from 7.33% clean to 19.15% with a competing talker. Those samples and the hosted runtime differ from stadium audio replayed through oMLX. [Independent MISTT results](https://research.getbluejay.ai/benchmarks/mistt/models/mistral-voxtral-mini-transcribe-realtime-2602-stream)

**Mac path.** The inspected oMLX pin has a native Voxtral session factory. MLX conversions are available in FP16 and 4-bit. Start with 4-bit at the runtime default for a paced smoke test. A community comparison on an M5 Pro found noticeable backlog with FP16 and better pace with a separate 6-bit conversion on French clips. Check queue age on our Mac before spending time on full-recording WER. An older oMLX bundle also advertised realtime support but rejected the WebSocket handshake. Require text while audio is still arriving and confirm the final words arrive after Stop. [Pinned backend review](omlx-and-models.md#which-checkpoints-merit-time) · [FP16 conversion](https://huggingface.co/mlx-community/Voxtral-Mini-4B-Realtime-2602-fp16) · [4-bit conversion](https://huggingface.co/mlx-community/Voxtral-Mini-4B-Realtime-2602-4bit) · [Community 6-bit measurements](https://huggingface.co/flo5k5/Voxtral-Mini-4B-Realtime-2602-MLX-6bit) · [oMLX issue #3231](https://github.com/jundot/omlx/issues/3231)

**Roster and delay controls.** The inspected alt-ai checkout (`a0d4f22`, `src/live.rs` and `src/connector/omlx/live.rs`) selects the live model and language. It exposes neither a live roster nor a delay override. Label the observed default as unverified until the server or model config confirms it. A 480 ms versus 960 ms comparison is worthwhile if the runtime exposes the setting. [Local route review](omlx-and-models.md#what-reaches-the-model)

**Voxtral Mini Transcribe Realtime 3** is the newer Mistral offering. The hosted preview accepts `context_bias` before the first audio chunk, so it could test whether streaming with an actual roster improves player-name recall. Mistral labels it Premier, and its model page supplies no downloadable Mac checkpoint. The deprecation notice for the hosted 2602 model is dated October 31, 2026. The original 2602 weights remain available. [Realtime 3 model page](https://docs.mistral.ai/models/voxtral-mini-transcribe-realtime-3-0) · [Context bias API](https://docs.mistral.ai/studio/audio/speech-to-text/bias-context-and-vocabulary) · [Hosted 2602 notice](https://docs.mistral.ai/models/model-cards/voxtral-mini-transcribe-realtime-26-02)

## Other candidates

| Candidate and runtime | Why test it | What to verify |
|---|---|---|
| **Streaming Zipformer** `sherpa-onnx-streaming-zipformer-en-2023-06-26` via sherpa-onnx | A documented macOS streaming example uses this English checkpoint. The recognizer supports tokenized hotwords with modified beam search. This is the first local candidate for testing explicit name boosting during continuous play. | Confirm that the model's tokenizer can represent the roster's spoken forms. Compare the same beam settings with the roster off, matched and unrelated. Measure false insertions of short names such as Cash and Hall. [Mac example and checkpoint](https://k2-fsa.github.io/sherpa/onnx/go-api/index.html) · [Hotword settings](https://k2-fsa.github.io/sherpa/onnx/hotwords/index.html) |
| **Nemotron Speech Streaming English 0.6B** via FluidAudio/Core ML | Uses a cache-aware encoder that processes new audio while retaining context across chunks. Provides a smaller on-device speed comparator with a documented Apple runtime and downloadable Core ML models. | Record the exact Core ML tier and checkpoint. Start at the documented 1,120 ms tier if available. Use it without roster hints until the chosen runtime documents a name input. NVIDIA lists its Open Model License for the source weights. [NVIDIA checkpoint](https://huggingface.co/nvidia/nemotron-speech-streaming-en-0.6b) · [FluidAudio runtime](https://github.com/FluidInference/FluidAudio/blob/main/Documentation/ASR/Nemotron.md) |
| **Apple DictationTranscriber** via SpeechAnalyzer | Apple documents contextual strings for short custom phrases and an optional custom language model with pronunciations. This gives a second on-device roster comparison on macOS. SpeechAnalyzer supports live audio and system-managed assets. | Confirm availability and assets for the target locale and measure both provisional and finalized results. Record the macOS build and locale. The general-purpose SpeechTranscriber can serve as a separate baseline if needed. [DictationTranscriber](https://developer.apple.com/documentation/speech/dictationtranscriber) · [Contextual strings](https://developer.apple.com/documentation/speech/analysiscontext/contextualstrings) · [SpeechAnalyzer session](https://developer.apple.com/videos/play/wwdc2025/277/) |
| **VibeVoice-ASR-Streaming 1.5B** | Supports incremental text, speaker attribution and `context_info` hotwords. This could help when a co-commentator or nearby voice overlaps the main call. | Use [direct MLX Audio](mac-asr-runners.md#which-runner-to-use) to qualify live streaming with vocabulary on Apple silicon. Measure caption delay with the checkpoint's fixed chunk and lookahead. [MLX live audio interface](https://github.com/Neywa-Labs/mlx-audio/blob/main/mlx_audio/stt/models/vibevoice_asr/README.md#live-audio) · [Technical report](https://arxiv.org/abs/2609.02812) |

## Replay on the reference Mac

1. Pace the same 16 kHz mono input at normal speed through Voxtral. Start with a continuous passage that has loud crowd noise and rapid player changes. Record the checkpoint revision, precision, server and connector builds, audio packet size and actual delay if available. Verify deltas before stop, tail flush and bounded queue age. Log cold load separately from warm replay.
2. Replay against the current Qwen phrase pipeline and score final text against the [designated Astra references](../archive/phase-1/milestone-04-match-context-architecture-for-prototype.md#ground-truth-scoring). Keep optional text correction off and use the saved plain Cohere runs as the file-accuracy baseline. Compare [rolling Cohere](live-commentary-strategies.md#2-keep-context-while-showing-words-during-play) separately if it is evaluated for live latency.
3. Annotate a timed sample before inspecting results. Report final WER with edit counts, player-name precision and recall, invented names during crowd-only audio, and the fraction of spoken words correctly visible and stable within 1, 2 and 4 seconds. Count missed words in the denominator. Track p95 lag and queue age over a long session to catch drift. [Existing measurement plan](live-commentary-strategies.md#what-would-change-the-recommendation)
4. If Voxtral keeps up and name errors remain the limiting factor, compare Zipformer or DictationTranscriber with no roster, a short matching roster and a length-matched unrelated roster. Reuse the same annotated audio and confirm on a different fixture. Separate runtimes and hosted comparisons remain research options. The [production architecture](../software-architecture.md) selects direct local oMLX.

The findings here come from published results and source inspection. Match accuracy, name recall and caption delay for these alternatives on the reference Mac remain to be measured.
