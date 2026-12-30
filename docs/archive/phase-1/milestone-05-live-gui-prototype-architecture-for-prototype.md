# P1-M5 Live GUI prototype architecture

Status: Archived

An opt-in Cargo executable uses Iced with Tokio for the window and CPAL for audio input. The CLI's existing local alt-ai installation and credential configuration serve the prototype.

## Implementation

[P1-M7](milestone-07-live-name-hints-architecture-for-prototype.md) replaced the realtime session described here with phrase uploads.

- Start opens an English `Qwen3-ASR-1.7B-bf16` realtime session and starts the default input once the server is ready. The default input can be the microphone or a virtual input already configured on the Mac.
- Downmix and resample to signed 16-bit mono PCM at 16 kHz. Hand audio to the connector over a bounded queue and report an error if the queue fills.
- Update captions from committed text deltas on the UI thread. Stop releases input, drains queued audio, and reconciles the displayed text with the final result. Completing or failing a session allows a new Start.
- Display the fixture from the match sheet. Keep roster data for later file experiments because the realtime route has no prompt field. P1-M4 observed prompt text copied into file outputs, and accuracy against human annotations remains open. [Full-recording experiments](../../../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/README.md)
- Direct browser or system capture, packaging for distribution, and recognition accuracy scoring belong to later work.

## Audio source follow-up

The [top-row selector](../prototype/ux-gui-for-prototype.md) sets the source for the next capture session. Microphone uses CPAL's default input. System audio opens an input stream against CPAL's default playback device, which uses a Core Audio tap for output-only devices on macOS 14.6 or later. The tap leaves playback audible. The existing capture callback converts both sources to 16 kHz mono PCM for the current phrase pipeline. The embedded Info.plist carries separate microphone and [system audio usage descriptions](https://developer.apple.com/documentation/bundleresources/information-property-list/nsaudiocaptureusagedescription).

## Validation

Run `make -C assets/archive/prototype check` from the repository root to check formatting, lint all targets with the `gui` feature, run the tests, and build `comment-smash-gui`. On the reference Mac, grant input access and speak or play a known speech passage through the selected input. Pause before stopping to check the first delta. Stop during another phrase to exercise the final drain, then start again. Check that a backend failure leaves the Start control available.

The Qwen adapter may wait for a pause or approximately 30 seconds of continuous audio. Record observed delay for any match playback separately from the speech smoke test. [Realtime route findings](../../research/omlx-and-models.md#what-reaches-the-model)
