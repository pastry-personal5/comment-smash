# Recognition and direct oMLX integration

Status: Active

The first production recognizer submits overlapping WAV windows to local oMLX using Cohere Transcribe 2.0 BF16. A native realtime adapter shares the recognition boundary once paced replay qualifies it.

[Software architecture](../software-architecture.md)

## Direct HTTP

Discover models through `GET /v1/models`. Submit complete WAV windows through `POST /v1/audio/transcriptions` with `cohere-transcribe-2.0-bf16` and English selected. Use unprompted requests. File uploads need the complete audio window even when the response offers incremental text. The adapter returns the effective model, session ID, request sequence, audio interval and bounded text or a typed failure. The interval identifies the whole input window. [Inspected oMLX routes](../research/omlx-and-models.md#what-reaches-the-model)

## Rolling window scheduling

Start the comparison with six seconds of recent audio every second. Compare a twelve-second window at the same cadence. Include startup windows before a full window is available. Use silence and phrase boundaries as hints for caption assembly while retaining quiet audio for recognition. Use the [archived phrase detector](../../assets/archive/prototype/src/gui/phrase.rs) as the baseline for this experiment.

Allow one in-flight recognition request and one pending window. When a new window is due, replace the unsent window with the latest one and record the replacement and queue age. Mark an audio gap if audio needed for recognition ages out without coverage. Replacing a pending request can still preserve coverage when the replacement overlaps it. Bound capture handoff and window history separately from the network queue.

Use individual request deadlines and separate startup from steady-state timings. Apply a bounded response size and an audio-duration-based text limit. Cancel runaway responses and record their suppression. Use the [prototype guard](../../assets/archive/prototype/src/gui/live.rs) as the calibration baseline for replay. Failed, empty and suppressed results provide no agreement evidence. Resume with the next viable window while the service remains usable. Report a terminal failure when it cannot continue.

## Conditional realtime adapter

Qualify Voxtral 4-bit against the [paced replay protocol](qualification.md) before enabling it. Connect directly to `/v1/audio/transcriptions/realtime`, wait for ready and send paced 16 kHz mono PCM16. Consume committed deltas in order, then reconcile the final transcript without duplicating already emitted words. During Stop, drain through the final event while the finalization deadline permits. Bound readiness, stalls and final drain independently. Verify continuity past runner duration and token limits for full-match use. Use unprompted audio; the installed route has no roster field.

## Configuration and diagnostics

Use the configured loopback endpoint and resolve `config.ai_backend.omlx.api_key` from the ignored `config/global_config.yaml` at runtime. Validate the credential for header use and keep it out of logs. Send data to the configured local service only. Disable redirects and remote fallback.

Report permission and device errors separately from unreachable service, unauthorized access, missing model, suppressed response, audio gaps and incomplete finalization. Log sanitized error categories, timings and effective settings. Export raw audio, transcripts or model replies only for explicitly requested evaluation runs with permitted input. Exercise model discovery, file submission, response decoding and cancellation against a local stub.
