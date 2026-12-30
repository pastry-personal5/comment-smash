# P1-M5 Live GUI prototype

Status: Archived

Build a small macOS window that displays English captions from a live audio input. Use the existing oMLX realtime path to test capture, session controls, and caption delivery on the reference Mac.

## Completion checklist

- [x] Launch the Rust/Iced window and verify that it displays the match fixture and ready state.
- [x] Exercise the Start, Stop, and failure states in the running window.
- [x] Capture the default macOS input with CPAL, convert to 16 kHz mono PCM16, and send through alt-ai to oMLX.
- [x] Observe a caption before stopping on known speech, then verify the final caption and a second session.
- [x] Prepare a source-linked 2026/27 Manchester United–Nottingham Forest match sheet with the kickoff in KST and the two published matchday squads.
- [x] Pass Cargo formatting, Clippy, tests, and the prototype build.

See the [architecture and validation plan](../phase-1/milestone-05-live-gui-prototype-architecture-for-prototype.md).

## Verification

On December 28, 2026, formatting, Clippy with warnings denied, eight tests, and the prototype build passed. The live checks used synthesized English speech played through the MacBook Pro speakers into the default built-in microphone (48 kHz mono).

- A two-sentence passage appeared word for word while the session was still listening. It was visible at a check about four seconds after the speech ended.
- Stopping partway through another sentence kept the earlier caption and added the words spoken before the stop.
- A second session cleared the caption area, displayed its new sentence before the stop, and kept it as the final caption.
- An invalid API key displayed `AuthenticationFailed` and left Start available.

Recognition of match commentary and long sessions were not tested.

## Match metadata

The [match sheet](../../assets/archive/prototype/data/epl-0000/input-text/manchester-united-vs-nottingham-forest.yaml) contains 11 starters and nine substitutes per club, plus the published first-team squad lists. The Old Trafford kickoff is December 28 at 01:30 KST, corresponding to December 27 at 16:30 GMT.
