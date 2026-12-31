# Recognition and direct oMLX integration

Status: Active

The first production recognizer submits overlapping WAV windows to local oMLX using Cohere Transcribe 2.0 BF16. A native realtime adapter shares the recognition boundary once paced replay qualifies it.

[Software architecture](../software-architecture.md)

## Direct HTTP

Discover transcription models through `GET /v1/models`. Verify that the selected transcription model is listed and use transcription responses to establish whether it can serve audio requests. Submit complete WAV windows through `POST /v1/audio/transcriptions` with `cohere-transcribe-2.0-bf16` as the default and English selected. Use unprompted requests. Treat each completed response as one reading, even if the transport supplies incremental text. The adapter returns the session ID, request sequence and whole input interval with bounded text or a typed failure. Record the model reported by the service when available. [Inspected oMLX routes](../research/omlx-and-models.md#what-reaches-the-model)

## Rolling window scheduling

The rolling recognizer owns its recent audio history and this schedule, behind the [recognizer port](../software-architecture.md#ports).

Send the last twelve seconds of audio every second, as [chosen in P1-M39](../phase-1/milestone-39-english-caption-qualification-overview.md#results) over six seconds. Include startup windows before a full window is available. Anchor windows to newly available samples and keep each window within one contiguous audio segment. After a capture gap, grow windows from the new segment as at session start. Use silence and phrase boundaries as hints for caption assembly while retaining quiet audio for recognition. Use the [archived phrase detector](../../assets/archive/prototype/src/gui/phrase.rs) as the baseline for this experiment.

Allow one in-flight recognition request and one pending window. When a new window is due, replace the unsent window with the latest one. Record replacements and the time from scheduling to dispatch for each sent request. Track the union of completed, decoded input intervals, including valid empty replies. Record recognition gaps when audio ages out uncovered and no queued or in-flight request can cover it. A replacement that covers the same samples leaves coverage intact. Keep recognition gaps distinct from capture gaps and transcript discontinuities. Bound capture handoff and window history separately from the network queue.

Use individual request deadlines and separate startup from steady-state timings. Apply a bounded response size and an audio-duration-based text limit. Cancel runaway responses and record their suppression. Use the [prototype guard](../../assets/archive/prototype/src/gui/live.rs) as the calibration baseline for replay. Failed and suppressed responses leave their intervals uncovered. Empty replies count toward decoding coverage and provide no text agreement evidence. Resume with the next viable window after a recoverable failure. End the session with a reason when the service or selected model cannot continue.

## Conditional realtime adapter

The owner chose on 2026-12-31 to stay with Cohere, so v1.0.0 does not build this. It is kept in case the question comes back.

Qualify Voxtral 4-bit against the [paced replay protocol](qualification.md) before enabling it. Connect directly to `/v1/audio/transcriptions/realtime`, wait for `ready` and send paced 16 kHz mono signed PCM16 in little-endian order. Consume committed deltas in order. Use `transcript.done` to reconcile any unambiguous unseen suffix while preserving text already committed. Record a discrepancy if the final transcript conflicts with the committed text. During Stop, drain through `transcript.done` while the finalization deadline permits. Bound readiness, stalls and final drain independently. The installed oMLX 0.8.9 ends a Voxtral session after about 5½ minutes, so full-match use needs [regular changes of connection](../phase-1/milestone-47-voxtral-decision-architecture.md#decisions). Verify that they lose no words. Send unprompted audio using the [inspected realtime route](../research/omlx-and-models.md#what-reaches-the-model).

## Configuration and diagnostics

Send each request's response time, audio duration and result category to the [status service](status.md). Coverage gaps count as missed audio.

Use the loopback address and key from [Settings](../ux-gui.md#omlx-connection). When no key is saved there, use `config.ai_backend.omlx.api_key` from the ignored `config/global_config.yaml`. Both can change only while no session runs. Validate the credential for header use and keep it out of logs. Send audio, captions and translation text to the configured local service only. Roster and Match info requests are the [only external traffic](../product-spec.md#privacy-and-data). Disable redirects and remote fallback.

Report permission and device errors separately from unreachable service, unauthorized access, missing model, suppressed response, audio gaps and incomplete finalization. Record them under the [trace and log rules](logging.md). Export raw audio, transcripts or model replies only for explicitly requested evaluation runs with permitted input. Exercise model discovery, file submission, response decoding and cancellation against a local stub.
