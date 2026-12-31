# P1-M35 Architecture

Status: Active

How a session runs, and where it departs from the [production design](../architecture/audio-and-session.md).

[Milestone overview](milestone-35-live-session-overview.md)

## Modules

| File | Holds |
|---|---|
| `src/domain/audio.rs`, `session.rs` | Sample positions, session states, failures and the snapshot |
| `src/domain/captions.rs` | [Rolling agreement](../architecture/caption-assembly.md#rolling-agreement) |
| `src/app/session.rs` | The coordinator, and the audio input and recognizer ports |
| `src/adapters/replay.rs`, `pcm.rs` | WAV replay at normal speed, and conversion to 16 kHz |

## Decisions

| Question | Decision |
|---|---|
| How are late results kept out? | Each session owns its channels, so nothing from an old session can reach a new one. Frames therefore carry no session ID. The UI also checks the ID of each snapshot. |
| How are readings lined up? | By aligning words, because recognition gives no word times. If repeated words fit in two places, nothing is confirmed. |
| What happens to words that never agree? | They stay as an unconfirmed caption once they leave the window. One reading that matches nothing is ignored. After a second, a new caption starts. |
| Where does a caption end? | At a full stop, question mark or exclamation mark, after 30 words, or at a gap or silence. An empty reading is not silence if the next one continues the text with at least two known words. |
| What if the last audio could not be read? | The session ends as incomplete, and the message bar says so. |
| Can the UI miss a state? | Yes. It shows the newest snapshot, so a very short Finishing may not appear. |
| How is a recording played? | `cargo run -- --replay <file.wav>` uses it in place of the audio source. The file must be 16-bit PCM. |
