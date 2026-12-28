# P1-M8 Noisy live commentary

Status: Archived

Make live captions work on real match commentary with crowd noise and at any input volume. Until now only clear, loud speech was tested live.

## Causes

- The app counts audio as speech only above a fixed loudness of 0.01. The three saved match recordings have a median of 0.001 to 0.002, so almost all of their 42 minutes is discarded.
- Crowd noise can put the speech model into an endless “Oh, oh, oh” reply. The server handles one transcription at a time, so every later phrase waits.

## Scope

- Detect speech relative to the background level.
- Let the user adjust that detection with a **Sensitivity** slider, and move every control to one top row.
- Stop runaway replies and copied name lists while they stream.
- Noise removal, other speech models, and changes to alt-ai or oMLX are out of scope.

## Completion checklist

- [x] Reproduce the failure on the saved match recordings and record the [findings](../research/noisy-commentary-for-prototype.md).
- [x] Test phrase splitting with faint speech over background noise, steady noise, and silence.
- [x] Replay a recording with a runaway phrase through the app's own code and oMLX.
- [x] Pass the [prototype validation commands](../phase-1/milestone-05-live-gui-prototype-architecture-for-prototype.md#validation).
- [x] Observe captions from real commentary with the microphone.
- [x] Test the slider's effect on speech detection and observe the top row in the app.

## Verification

On December 28, 2026, the validation commands passed. The 90-second replay of `epl-0001`, which the old threshold discarded, gave readable commentary with crowd-only phrases left blank, and its runaway reply was stopped. The [live check](../research/noisy-commentary-for-prototype.md#live-check) with the microphone kept captioning real commentary, with clear errors.

The unit test shows the slider deciding whether faint speech counts. In the app, Start, Stop, and the slider worked from the top row, and the slider moved during a session.

See the [architecture](../phase-1/milestone-07-live-name-hints-architecture-for-prototype.md), which this milestone updates.
