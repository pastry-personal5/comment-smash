# P1-M47 Architecture

Status: Archived. Dropped — see the [overview](milestone-47-voxtral-decision-overview.md)

How the two paths are compared before any app code is written.

[Milestone overview](milestone-47-voxtral-decision-overview.md)

## Modules

New file names are proposals.

| File | Change |
|---|---|
| `src/qualify/voxtral.rs` | The test client behind the recognizer port, like `phrases.rs`. Compiled only for tests. |
| `src/qualify.rs`, `src/qualify/score.rs` | A `voxtral` run, and when each path confirmed the same word |
| `data/p1-m47/` | Saved runs. P1-M64 adds the word times, with the prompt and model used. |

Only if it passes:

| File | Change |
|---|---|
| `src/app/session.rs` | A result for committed text. Today the port carries only readings that can be replaced. |
| `src/domain/captions.rs` | Adds committed text without waiting for a second reading |
| `src/adapters/voxtral.rs` | The second recognizer |
| `src/main.rs` | A recognizer that picks one of the two from the model chosen at each Start. The model can change between sessions, so choosing at launch is not enough. |
| `src/ui/settings.rs` | **Audio in each request** and **Send a request every** are disabled for Voxtral, which has no windows |
| `src/ui/status.rs` | Transcription shows “–” for response time and speed, because Voxtral has no separate requests |

## Decisions

| Question | Decision |
|---|---|
| What comes first? | The [first check](milestone-47-voxtral-decision-overview.md#first-check), because it needs nothing from the owner. |
| How is the token limit handled? | Change connections every 4 minutes, at a quiet moment if there is one. oMLX allows one live session at a time, so finish the old one, keep the audio that arrives meanwhile, and send it to the new one. |
| What if a connection goes silent? | Try the EPL-0003 passage as in P1-M10 first. If no text comes for 10 seconds while audio is sent, open a new connection, and record how often. If text then appears, early end-of-text was at least part of the cause. A person pausing also gives no text, so the comparison must count connections opened for nothing. |
| How are lost words told from misheard ones? | Repeat Hull City–Liverpool with each change of connection a minute later. A word near a change that is missing in one run and right in the other was lost by the change. |
| How is delay compared without word times? | Both paths hear the same recording on the same clock. For each word that both confirmed, compare when it was confirmed, as P1-M39 did for 6 and 12 seconds. This shows which is sooner, but not how long after the word was spoken. |
| Who marks the word times? | ChatGPT Astra, run by the owner in P1-M64. Claude writes the prompts and shows them then. |
| Which sample gets word times? | About four minutes: EPL-0003 from 01:00 to 03:00, which is noisy, and two minutes of Hull City–Liverpool, which is clear. Both have reference transcripts and saved runs. |
| How far can those times be trusted? | They are estimates. At least 20 are checked by ear, and differences between the paths smaller than the errors found count as no difference. |
| Which library opens the WebSocket? | `tokio-tungstenite`, as a development dependency for the test. It joins the app only if Voxtral passes, and is removed if it does not. Confirm its license first. |
| What does Voxtral compete with? | The 12-second Cohere runs saved in P1-M39. They hold the time of every change on screen, so Cohere is not replayed if oMLX and the models are unchanged. |
| When does Voxtral pass? | When it meets every limit below. A tie means staying with Cohere, which is already built. |

## Proposed limits

On 2026-12-31 the owner left these open until the first check passes. They must be approved before scoring. They follow the [P1-M39 limits](../../phase-1/milestone-39-english-caption-qualification-overview.md#limits), and hold for all four recordings together and for Hull City–Liverpool alone.

| Measure | Proposed limit against rolling 12 seconds |
|---|---|
| Correct words that both paths confirmed | Confirmed at least 1 second sooner at the median, and at most 5% of them more than 1 second later |
| Share of reference words that were correct and confirmed | At most 2 points lower |
| WER | At most 3 points higher |
| Correct names among those shown | At most 2 points fewer |
| Longest stretch of speech without text | At most 10 seconds |
| Words lost at a change of connection | None in the four recordings |
| Stop | Within 3 seconds |

## Order of work

1. Confirm the license, build the test client and run the first check.
2. Record the result. If it failed, record the decision to stay with Cohere, remove the test client and library, and stop here.
3. Agree the limits, and fix the settings.
4. Run the comparison.
5. Record the decision. Build the adapter only if it passes.
6. Hand the saved runs over to P1-M64 for the word times.

## Risks and open points

- In P1-M64, sending commentary audio to ChatGPT leaves the Mac. The [privacy rules](../../product-spec.md#privacy-and-data) cover the app, not this one-off test, but the owner decides which recording is sent.
- The time between a word and its caption stays unknown until P1-M64. If the word times then show that neither path meets the P1-M39 limits, bring that to the release decision.
- Voxtral adds text without revising it, so its first text is also its final text. Compare it with Cohere's confirmed words, not provisional ones.
- The token limit was read from the source of the installed oMLX 0.8.9 and has not been seen in a run. Check it again after an oMLX update.
- The longest recording is 20 minutes. If Voxtral passes, a full match with it comes only in P1-M64.
- After the token limit or an end-of-text token, the connection stays open and sends no more text. The client must notice a stall by itself.
- Settings already offers both Voxtral models, because oMLX lists them for speech. Until this milestone passes, choosing one sends it 12-second files like Cohere, which was never qualified.
