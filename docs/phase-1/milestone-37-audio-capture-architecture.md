# P1-M37 Architecture

Status: Active

How sound reaches a session without disturbing playback.

[Milestone overview](milestone-37-audio-capture-overview.md)

## Decisions

| Question | Decision |
|---|---|
| Which library? | CPAL 0.18, under Apache-2.0. It reports refused permission as its own kind of error, which 0.17 in the prototype did not. |
| Where is audio converted? | On a separate thread in `src/adapters/capture.rs`. The device callback only hands over samples and never waits. If the queue is full, the samples are counted and become a gap. |
| Which System audio devices work? | Output-only devices. For a device with an input, CPAL would record that input, so the app refuses and says what to choose. |
| What if the Mac's output changes during a session? | System audio stops with a reason, because CPAL stays on the old device and reports nothing. The app compares the output once a second. |
| What if nothing plays when a session starts? | macOS sends no System audio until the first sound. The time before it counts towards caption times and is not shown as a gap. |
| Where is the permission text? | In `src/info.plist`, which `build.rs` puts inside the program. When the app is run from a terminal, macOS may ask on behalf of the terminal. |
