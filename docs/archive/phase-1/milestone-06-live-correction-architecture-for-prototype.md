# P1-M6 Live transcription correction architecture

Status: Archived

Each transcribed chunk appears in the first column and is then sent to a text model with the match sheet. The corrected chunk appears in the second column.

## Flow

1. `src/gui/live.rs` emits a caption for each transcribed phrase.
2. With the switch on, `src/gui/window.rs` starts `correct::run` for that caption and passes the preceding caption as context.
3. `src/gui/correct.rs` sends a one-shot alt-ai text request at temperature 0 and compares the reply with the original word by word.
4. The window adds the result to the second column in the original order if it still belongs to the current session.

While correction is enabled, the second column shows one **Correcting…** marker for consecutive pending chunks. A result replaces its own pending slot, including when later chunks finish first.

A request has a 15-second limit. If it fails, the second column shows the original chunk and the status shows the reason. Chunks longer than 2,000 bytes are left alone because the recognizer can repeat a phrase thousands of times.

## Acceptance rules

- Punctuation, capitals, and accents come from the model.
- Changed words must resemble the recognized words. Similarity averages edit distance over letters and over consonants, after spelling like sounds alike (c, z, and s, or ph and f). It must reach 0.4. A change that introduces a name from the matchday squads, managers, or clubs must reach 0.55.
- The model may add one lowercase word of up to four letters, such as “a”, or remove one word. Longer insertions and removals are rejected.
- Changed digits are rejected, since a wrong score misleads. Scores written as words follow the similarity rule.

Each change is judged separately, so one rejected change does not discard the others.

## Layout

An Iced pane grid holds the columns, and its spacing forms the splitters. Iced hides a scrollbar when content fits, so each column keeps its content one pixel larger than the visible area. Lines wrap to the column down to 420 points. Narrower columns scroll sideways.

`cargo test --locked --features gui --bin comment-smash-gui -- --ignored` sends one caption to the real model and requires the local oMLX server.

See the [measurements](../../research/live-correction-for-prototype.md) behind these rules.
