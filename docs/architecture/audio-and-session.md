# Audio and session lifecycle

Status: Active

Capture and paced replay feed the same session coordinator. Session identity and sample positions let downstream work distinguish current audio, dropped intervals and late responses.

[Software architecture](../software-architecture.md)

## Sources

Start with **Microphone** and **System audio** on the reference Mac, using the prototype’s [CPAL microphone and output-only loopback paths](../../assets/archive/prototype/src/gui/capture.rs). Snapshot the selected audio source at Start and record the input device, channel layout and rate. Downmix and resample only the copy sent to recognition. Compare separate commentary tracks or process-scoped capture as distinct experiments. [Capture research](../research/audio-and-captions.md#can-browser-playback-reach-the-recognizer)

Handle permission denial, unsupported configurations and unavailable devices as separate outcomes. When the selected source fails during capture, preserve the captions and let the viewer start a new session with an available source. Use permitted test audio for both system and microphone checks.

## Audio frame contract

A frame gives its start sample and its sample count. It travels on a channel that belongs to one session. Audio is 16 kHz mono signed PCM16. Positions start at zero and count samples after conversion to 16 kHz. The frame covers the half-open interval from its start sample to its start sample plus the count. Replay advances the same sample positions and delivers frames at normal playback speed. Time reference word ends on the capture or replay clock and timestamp snapshot display against that clock so measurements include window collection, recognition and rendering.

Hand capture input off through a bounded buffer and convert it outside the device callback. Advance the sample timeline across omitted input and report the resulting gap in 16 kHz sample positions. Carry the final source position through Stop so a dropped tail can be reported even if no later frame arrives. Keep the recent audio history bounded by samples and retain quiet frames around potential breaks. [Recognition scheduling](recognition-and-omlx.md#rolling-window-scheduling)

## Session lifecycle

| State | Behavior |
|---|---|
| Idle | Show the last caption snapshot and terminal outcome until the viewer starts another session. |
| Starting | Assign a new session ID, clear the previous caption history, snapshot the audio source, transcription model, name checking setting, match roster and Korean translation mode, and check the local service under a startup deadline. Open the selected audio source after setup succeeds. Stop cancels startup, releases acquired resources and returns to Idle. |
| Listening | Accept frames for the active session, schedule recognition and apply caption updates. Accept a newer revision of the session's match roster for later name checks. If the source fails, release it, cancel outstanding work, close the available captions and publish an interrupted outcome with the reason. |
| Finishing | On Stop or replay end, close the source, drain accepted samples and ask the recognizer to finish within the finalization deadline. The rolling recognizer finishes any in-flight request and replaces its unsent work with at most one final WAV window for the last contiguous audio, skipping it if its exact interval already has a decoded result. The realtime recognizer instead drains through its final event. Preserve available text and report incomplete finalization if the drain fails or expires. |

Accept Start in Idle. Hold a roster revision that arrives during Starting until Listening, and ignore one that arrives during Finishing. Repeated Stop during Finishing leaves the existing deadline in effect. When Finishing ends, record any remaining coverage gaps, close the caption snapshot and return to Idle with the outcome. Apply asynchronous updates only if their session and operation are still current. A restart clears session data, and quit cancels outstanding work and releases device handles. Capture buffers and live caption history stay in memory. While **Record** is on, the session also passes its audio and every new snapshot to the [recorder](rosters-and-storage.md#recordings), which never makes it wait. [Persistent storage](rosters-and-storage.md#persistent-storage) · [Traces and logs](logging.md)
