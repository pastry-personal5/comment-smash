# P1-M39 Architecture

Status: Active

How the recordings are replayed and scored. Settings and scoring rules were fixed on 2026-12-31, before any recording was scored.

[Milestone overview](milestone-39-english-caption-qualification-overview.md) · [Protocol](../architecture/qualification.md)

## Modules

| File | Holds |
|---|---|
| `src/qualify.rs` | Replays one recording at normal speed through one recognizer and saves the run. Runs only on request. |
| `src/qualify/phrases.rs` | The prototype's phrase approach behind the recognizer port. It compiles the archived phrase detector unchanged. |
| `src/qualify/score.rs` | Scores saved runs against the references |
| `src/adapters/rolling.rs` | Window length and interval become fields. The app keeps 6 seconds every second. |
| `data/p1-m39/` | One JSON file per run: captions, every change on screen with its time, and request times |

## Settings

All runs use `cohere-transcribe-2.0-bf16`, no name checking and the app's own conversion to 16 kHz, without gain. They run one at a time.

| Run | Audio per request | Sent |
|---|---|---|
| `phrases` | One phrase, up to 15 seconds, at the prototype's default sensitivity of 8 | At a pause of 0.7 seconds, or at a cut. A cut sentence is rejoined as in the prototype. |
| `fixed-6` | 6 seconds, without overlap | Every 6 seconds |
| `rolling-6` | The last 6 seconds | Every second |
| `rolling-12` | The last 12 seconds | Every second |

## Scoring rules

| Measure | Rule |
|---|---|
| WER | All final captions, including unconfirmed ones, scored like the [archived scorer](../archive/phase-1/milestone-04-match-context-architecture-for-prototype.md#ground-truth-scoring). A test checks that both give the same result. |
| Player names | Each part of the names on the match's two team sheets, ignoring accents. Other people, such as managers and absent players, are not counted. |
| Names shown | Capitalized caption words that are on the team sheets, and words shown in place of a player's name |
| Correct names | Names shown that match the reference at that place. Precision divides them by names shown, and recall by names in the reference. |
| Request wait | From the end of a request's audio, or the end of a phrase, until it is sent |
| Missed audio | Audio that no successful request covered |
| Stop | From the end of the recording, or from Stop, until the last caption |

A limit passes only if it holds both for all four recordings together and for Hull City–Liverpool alone.

## Order of work

1. Build the replay and the scorer, and check them on a short run.
2. Replay the four recordings through the four runs, and Stop in mid-sentence.
3. Score, compare with the limits and record the default window.
4. Follow one live match with the owner.

## Risks and open points

- Without word times, the delay limits stay unchecked. The runs keep the time of every change on screen, so they can be scored later without another replay.
- The references are ChatGPT transcripts, not checked word by word.
