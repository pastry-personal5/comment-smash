# Audio and session lifecycle

Status: Active

Capture and paced replay feed the same session coordinator. Session identity and sample positions let downstream work distinguish current audio, dropped intervals and late responses.

[Software architecture](../software-architecture.md)

## Sources

Start with the prototype’s [CPAL microphone and output-only loopback paths](../../assets/archive/prototype/src/gui/capture.rs) on the reference Mac. Snapshot the selected source at Start and record the input device, channel layout and rate. Downmix and resample only the copy sent to recognition. Compare separate commentary tracks or process-scoped capture as distinct experiments. [Capture research](../research/audio-and-captions.md#can-browser-playback-reach-the-recognizer)

Handle permission denial, unsupported configurations and unavailable devices as separate outcomes. When the selected source fails during capture, preserve the captions and let the viewer start a new session with an available source. Use permitted test audio for both system and microphone checks.

## Audio frame contract

A frame identifies the session, its start sample and its sample count. Audio is 16 kHz mono signed PCM16. The frame covers the half-open interval from its start sample to its start sample plus the count. Replay advances the same sample positions and delivers frames at normal playback speed. Timestamp capture and display against a single monotonic clock so replay measurements include the time spent waiting for audio, recognition and rendering.

Hand frames off through a bounded buffer. The capture callback must be able to return immediately when downstream work is busy. Report omitted samples as a gap with an interval. Keep the recent audio history bounded by samples and retain quiet frames around potential breaks. [Recognition scheduling](recognition-and-omlx.md#rolling-window-scheduling)

## Session lifecycle

| State | Behavior |
|---|---|
| Idle | Show the last caption snapshot and terminal outcome until the viewer starts another session. |
| Starting | Assign a new session ID, clear the previous history, snapshot source, model and correction choices, and check the local service under a startup deadline. Open the selected source after setup succeeds. Stop cancels startup and releases acquired resources. |
| Listening | Accept frames for the active session, schedule recognition and apply caption updates. A source failure interrupts the session and gives the viewer an actionable reason. |
| Finishing | Close capture first and drain already accepted samples. Request at most one final WAV window or drain the realtime protocol. Use a separate finalization deadline and retain available text if the drain fails. Return to Idle with a completed, interrupted or incomplete outcome. |

Cancel outstanding work and release device handles on quit. Check the session ID before applying recognition, correction or terminal updates. A restart clears session data, and exit releases it. Capture buffers and live caption history stay in memory. [Local configuration and diagnostics](recognition-and-omlx.md#configuration-and-diagnostics)
