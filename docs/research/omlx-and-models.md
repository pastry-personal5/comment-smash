# Local speech recognition on Apple silicon

Status: Draft

The [reopened P1-M1 review](model-review.md) updates the initial proposals below with match results and recommended settings.

## Local connector

The Mac's oMLX server at `http://127.0.0.1:8196` returned HTTP 200 for model discovery with the [configured credential](../../AGENTS.md#decided--ask-before-changing). Its OpenAPI description reported version 0.8.9 and POST `/v1/audio/transcriptions`. Seven models were visible, including `whisper-large-v3-turbo-asr-fp16`. This initial discovery check covered model availability. Later tests covered [file inference](model-review.md) and [live name hints](live-name-hints-for-prototype.md).

The later local alt-ai 6.4.0 checkout exposes `Client::transcribe_file` for WAV uploads, with streamed text and a final transcript. Its verification ran `Qwen3-ASR-1.7B-bf16` against oMLX 0.8.9. The file API has no audio timestamps or prompt option. The [P1-M2 CLI](../archive/phase-1/milestone-02-file-transcription-cli-architecture-for-prototype.md) uses this API with approximate chunk timing. Qualify live input separately for the app.

## What reaches the model?

The inspected [oMLX dependency specification](https://github.com/jundot/omlx/blob/396847114fd1b39a91ce0d2ccf8a07c5283b6a6a/pyproject.toml) pins [MLX Audio a6fd88e](https://github.com/Neywa-Labs/mlx-audio/blob/a6fd88e302b25cbb65bba75fa95b62f9fe431e56/mlx_audio/stt/models/__init__.py). Check the installed versions before relying on these findings. A model family in that list establishes a loader candidate only.

| Route | What the client sends | Implication for commentary |
|---|---|---|
| POST `/v1/audio/transcriptions` | Complete audio file, model, optional language and prompt | The engine inspects the generation signature and forwards the prompt as `system_prompt` or `initial_prompt`. An unsupported model can silently ignore it. |
| Same POST with streaming response | A complete file before receiving incremental text | Earlier text during decoding still incurs the time needed to collect the file. |
| WebSocket `/v1/audio/transcriptions/realtime` | Start with model, credentials and optional language. Wait for ready, send binary 16 kHz mono signed 16-bit little-endian PCM, then stop and drain through transcript.done. | The route creates the session with language only. It exposes no match prompt in the inspected path. Deltas are committed text. |

Sources: [HTTP and WebSocket handlers](https://github.com/jundot/omlx/blob/396847114fd1b39a91ce0d2ccf8a07c5283b6a6a/omlx/api/audio_routes.py#L515) and [STT engine](https://github.com/jundot/omlx/blob/396847114fd1b39a91ce0d2ccf8a07c5283b6a6a/omlx/engine/stt.py#L149). The [upstream session tests](https://github.com/jundot/omlx/blob/396847114fd1b39a91ce0d2ccf8a07c5283b6a6a/tests/test_audio_realtime.py) use mocks.

**The main latency risk is waiting for a pause.** The [segmented adapter](https://github.com/jundot/omlx/blob/396847114fd1b39a91ce0d2ccf8a07c5283b6a6a/omlx/engine/stt.py#L535) looks for 0.7 seconds of quiet using an RMS threshold of 0.01 and otherwise segments around 30 seconds. Sustained cheering may keep energy above that threshold between sentences. Include uninterrupted stadium noise in the first probe and log time to first delta. A fast file benchmark can hide this delay.

## Which checkpoints merit time?

| Candidate | Evidence and next test |
|---|---|
| Qwen3-ASR 1.7B | [MLX implementation](https://github.com/Neywa-Labs/mlx-audio/blob/a6fd88e302b25cbb65bba75fa95b62f9fe431e56/mlx_audio/stt/models/qwen3_asr/qwen3_asr.py) builds context from system_prompt. Compare paired POSTs. [Upstream streaming](https://github.com/QwenLM/Qwen3-ASR) uses vLLM. oMLX file token output alone cannot establish incremental audio decoding. |
| Voxtral Mini 4B Realtime | [Pinned backend](https://github.com/Neywa-Labs/mlx-audio/blob/a6fd88e302b25cbb65bba75fa95b62f9fe431e56/mlx_audio/stt/models/voxtral_realtime/voxtral_realtime.py) exposes create_streaming_session, the engine's first choice. Verify deltas before stop on continuous speech. Use as the live comparator without roster injection. |
| Whisper large-v3 and turbo | [Whisper backend](https://github.com/Neywa-Labs/mlx-audio/blob/a6fd88e302b25cbb65bba75fa95b62f9fe431e56/mlx_audio/stt/models/whisper/whisper.py) accepts initial_prompt and offers streaming. Compare the same short transcript-style list on POST. Probe live separately. |
| Parakeet TDT v2 and v3 | Compare English v2 against multilingual v3. [FluidAudio](https://github.com/FluidInference/FluidAudio/blob/main/Documentation/ASR/CustomVocabulary.md) provides CTC acoustic comparisons and v3-family decoding options. That requires a separate runtime evaluation. A Parakeet checkpoint served through oMLX does not inherit those features. |
| Cohere Transcribe 2 and **Nano** | [2B card](https://huggingface.co/CohereLabs/cohere-transcribe-2.0) identifies cohere_asr_v2. Probe [Nano](https://huggingface.co/CohereLabs/cohere-transcribe-2.0-nano) separately. The pin lists cohere_asr. Require an actual load and word-time output before including either. [Hosted timestamps](https://docs.cohere.com/v2/docs/transcribe) and a [community conversion](https://huggingface.co/mlx-community/cohere-transcribe-2.0-bf16) do not demonstrate local API parity. Treat as unprompted controls. |
| Microsoft VibeVoice-ASR-Streaming | [Microsoft documents streaming and hotwords](https://github.com/microsoft/VibeVoice/blob/main/docs/vibevoice-asr-streaming.md). No corresponding entry in the inspected pin. Revisit if a Mac backend demonstrates both together. |
| SOV-Transcribe-1, streaming Zipformer, Apple DictationTranscriber | No matching entry in the pinned list. Defer SOV pending a working conversion. For an alternative with explicit decoder bias, verify the exact [sherpa-onnx hotword model](https://k2-fsa.github.io/sherpa/onnx/hotwords/index.html) and tokenizer. [Apple context](https://developer.apple.com/documentation/speech/analysiscontext/contextualstrings) is a separate platform comparison. |

For each candidate record checkpoint revision, conversion, precision, license, server and runtime revisions, selected adapter and cold load time. Verify the exact weight terms independently of the repository license before distribution. The export's WER rankings and memory arithmetic cannot establish live performance on the reference Mac.
