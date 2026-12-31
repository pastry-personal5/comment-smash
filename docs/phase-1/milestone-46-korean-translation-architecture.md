# P1-M46 Architecture

Status: Planned

How a caption is translated without holding up English.

[Milestone overview](milestone-46-korean-translation-overview.md)

## Modules

New file names are proposals.

| File | Change |
|---|---|
| `src/domain/translation.rs` | Which English to send, the names in it, and the reply checks |
| `src/app/translation.rs` | The queue and settings, using the text model port from P1-M45 |
| `src/app/session.rs` | Translation state for each caption |
| `src/adapters/omlx.rs` | The Hy-MT3 request settings |
| `src/ui/panels.rs`, `src/ui/settings.rs` | The Korean panel and the Translate page |

## Decisions

| Question | Decision |
|---|---|
| Which model and prompt? | Hy-MT3-7B, 8-bit, with the [tested prompt](../research/translation-settings.md#prompt). Every setting is sent, because the defaults saved in oMLX are wrong for translation. |
| What if there is no match? | The prompt leaves out the clubs and names. **From transcription** still works. |
| Is a failed translation tried again? | No. It is marked unavailable. Reconsider only if the review finds many failures. |
| What if translations fall behind? | One runs at a time, in caption order, from a short queue. The oldest waiting caption is marked unavailable. |
| How is the review kept blind? | A script writes the English and both Korean versions in random order, with the key in a separate file. Each row has boxes for meaning, names, scores and negation. |
| Which commentary is reviewed? | Real Cohere captions from Hull City–Liverpool, because the prompt was tuned on another match. |

## Order of work

1. Write the input rules and reply checks with tests.
2. Add the queue and both modes.
3. Connect the panel, settings and Status.
4. Run the paired replays and the full match.
5. Prepare the sheet for the owner, then record the result.

## Risks and open points

- Hy-MT3 working without a pause doubled Cohere's response time in a short test, to 0.35 seconds. A full match must confirm that captions stay on time.
- The Qwen4 side of the review needs its own prompt settings, already [tested](../research/translation-settings.md#recommended-starting-settings).
- If Hy-MT3 fails, changing the model needs the owner's approval.
