# Football caption experiment record

Status: Draft

Use this record for the [match feasibility comparison](match-feasibility.md). Each run covers one capture route, recognizer configuration and passage. All experiments below are pending.

## Evidence to collect

| Question | Controlled comparison | Evidence needed for a decision |
|---|---|---|
| Can viewers keep their usual playback? | Baseline playback, process tap, then application capture on the same HDMI route | English speech reaches the recognizer, unrelated audio stays out, and picture and sound retain their original quality. |
| Does the microphone explain the earlier Live Captions error? | Replay the same speech through system input and the room microphone with the same recognizer | Compare errors by word and name. A difference isolates the effect of the input route for that passage. |
| Can captions keep up without pauses? | Send the same continuous passage at normal speed to Voxtral Realtime and rolling Qwen3-ASR requests | Record the first correct name before stop, its stable display time, and the age of queued audio. |
| Does context change recognition? | Hold the engine and windows fixed. Rotate no roster, correct roster and unrelated roster. | List corrected names, newly missed names and invented names, including those during crowd noise. |
| Is the result useful over a full match? | Repeat the preferred setup on a held-out match and compare with built-in captions | Record missed events, long gaps, revisions and delay over time. Include the viewer's judgment of whether reading interfered with watching play. |

## Run record

Record the match, passage boundaries, scene type, commentator, input route, browser, output device, macOS version, server revision, checkpoint, precision, language, exact context and window settings. Use the same reference transcript and normalization rules for paired runs. Separate cold startup from steady playback.

For each mention, record its spoken form, audio end time, first visible hypothesis, first correct time, last correction time and final text. Keep never-correct mentions in the denominator. If a route supplies only committed words, mark provisional timing unavailable. If the only evidence is a server response, label it server timing and leave display timing open.

## Interpreting a result

An accepted prompt can have no effect. Inspect the selected backend and compare ambiguous speech across the three roster conditions before attributing a gain to context. A correct full name generated from an unambiguous spoken surname may improve identification while adding words the speaker never said. Score the spoken transcript and player identity separately.

If the faster model misses a name and the slower model corrects it after the next play, record both outcomes. Report how often the correct name appeared before the next player was mentioned. This directly measures whether the viewer could follow a passing sequence.
