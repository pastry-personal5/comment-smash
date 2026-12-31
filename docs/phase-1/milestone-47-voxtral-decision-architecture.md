# P1-M47 Architecture

Status: Planned

How the two paths are compared before any app code is written.

[Milestone overview](milestone-47-voxtral-decision-overview.md)

## Modules

New file names are proposals.

| File | Change |
|---|---|
| `src/qualify/voxtral.rs` | The test client behind the recognizer port, like `phrases.rs`. Compiled only for tests. |
| `src/qualify.rs`, `src/qualify/score.rs` | A `voxtral` run, and delays from word times |
| `data/p1-m47/` | Saved runs, and word times with the prompt and model used |

Only if it passes:

| File | Change |
|---|---|
| `src/app/session.rs` | A result for committed text. Today the port carries only readings that can be replaced. |
| `src/domain/captions.rs` | Adds committed text without waiting for a second reading |
| `src/adapters/voxtral.rs` | The second recognizer |
| `src/main.rs` | A recognizer that picks one of the two from the model chosen at each Start. The model can change between sessions, so choosing at launch is not enough. |
| `src/ui/settings.rs` | **Audio in each request** and **Send a request every** are disabled for Voxtral, which has no windows |

## Decisions

| Question | Decision |
|---|---|
| What comes first? | The [first check](milestone-47-voxtral-decision-overview.md#first-check), because it needs no word times and nothing from the owner. |
| How is the token limit handled? | Change connections every 4 minutes, at a quiet moment if there is one. oMLX allows one live session at a time, so finish the old one, keep the audio that arrives meanwhile, and send it to the new one. |
| Who marks the word times? | ChatGPT Astra, run by the owner. Claude writes the prompts and shows them when this step begins. |
| Which sample? | About four minutes: EPL-0003 from 01:00 to 03:00, which is noisy, and two minutes of Hull City–Liverpool, which is clear. Both have reference transcripts and saved runs. |
| How far can those times be trusted? | They are estimates. At least 20 are checked by ear, and differences between the paths smaller than the errors found count as no difference. |
| Which library opens the WebSocket? | `tokio-tungstenite`, as a development dependency for the test. It joins the app only if Voxtral passes, and is removed if it does not. Confirm its license first. |
| What does Voxtral compete with? | The 12-second Cohere runs saved in P1-M39. They hold the time of every change on screen, so Cohere is not replayed if oMLX and the models are unchanged. |
| When does Voxtral pass? | When it meets every limit below. A tie means staying with Cohere, which is already built. |

## Proposed limits

On 2026-12-31 the owner left these open until the first check passes. They must be approved before scoring. They follow the [P1-M39 limits](milestone-39-english-caption-qualification-overview.md#limits), and hold for all four recordings together and for Hull City–Liverpool alone.

| Measure | Proposed limit against rolling 12 seconds |
|---|---|
| Correct, confirmed words within 4 seconds, on the sample | At least 15 points more |
| WER | At most 3 points higher |
| Correct names among those shown | At most 2 points fewer |
| Longest stretch of speech without text | At most 10 seconds |
| Words lost at a change of connection | None in the four recordings |
| Stop | Within 3 seconds |

## Order of work

1. Confirm the license, build the test client and run the first check.
2. Record the result. If it failed, record the decision to stay with Cohere, remove the test client and library, and stop here.
3. Show the owner the word-time prompts, then check the times by ear.
4. Agree the limits, and fix the settings.
5. Run the comparison.
6. Record the decision. Build the adapter only if it passes.

## Risks and open points

- Sending commentary audio to ChatGPT leaves the Mac. The [privacy rules](../product-spec.md#privacy-and-data) cover the app, not this one-off test, but the owner decides which recording is sent.
- Voxtral adds text without revising it, so its first text is also its final text. Compare it with Cohere's confirmed words, not provisional ones.
- The token limit was read from the source of the installed oMLX 0.8.9 and has not been seen in a run. Check it again after an oMLX update.
- The longest recording is 20 minutes. If Voxtral passes, a full match with it comes only in P1-M64.
- After the limit, the connection may stay open and simply send no more text. The client must notice a stall by itself.
- Settings already offers both Voxtral models, because oMLX lists them for speech. Until this milestone passes, choosing one sends it 12-second files like Cohere, which was never qualified.
