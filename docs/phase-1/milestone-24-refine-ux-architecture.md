# P1-M24 UX decisions

Status: Done

This plan records the owner's choices for **Status**, the More dialog and help buttons, what the services can report, and what Iced allows. The design itself is in [UX GUI](../ux-gui.md#status).

[Milestone overview](milestone-24-refine-ux-overview.md)

## Owner's choices

- The sidebar has Transcribe, Status and Settings, with Settings at the bottom.
- Status is part of v1.0.0. It has a second sidebar with bitmap icons, for Overall and Problems.
- Group values as cards: Highlightly requests used and the daily limit, tokens per second, and response time as latest, 1, 3 and 15 minutes for transcription, correction and translation.
- Show the Problems card in both pages. Problems also lists problems as text in a scrollable control, with a **Clear** button.
- Averages only, without the slowest reply.
- Show the number of new problems beside Status in the sidebar.
- Status stays in the main pane and does not float.
- Show oMLX's status in both Settings → General and Status.
- More opens a dialog. Bitmap help buttons sit to the right of a label where needed, and open on a click.
- P1-M33 includes all of this with sample content.

## Design decisions

| Question | Decision |
|---|---|
| “Correction” in the cards | Labeled **Name checking**, the name used everywhere else |
| Tokens per second for transcription | Not available. Show speed against real time. |
| “Skipped windows” as a problem | Replaced by **Missed audio**. Replacing an unsent window is normal in the recognition design and usually loses nothing. |
| Daily use | Taken from the services, not counted by the app, so other use of the same key is included |
| Wikipedia, which has no reported limit | Counted since launch, and labeled so |
| Does Clear reset the counts? | No. They are measurements and expire by themselves. |
| Help on the Session card, Caption size, Show times, Reset layout | None. They explain themselves. |
| Help in Match setup and Settings | None. Settings already has one-line explanations. The owner asked for help only in Status and More. |
| Icon source | Drawn for this project, so the license stays Apache-2.0 |

## What can be measured

Checked on 2026-12-31.

| Source | Finding | How |
|---|---|---|
| Highlightly | Every reply has the daily limit (100) and the requests left | One real request |
| Guardian | Every reply has the daily limit (500) and the requests left, and the same per minute | One real request |
| oMLX chat replies | `usage` has token counts, `generation_duration` and `generation_tokens_per_second` | Source of the installed oMLX 0.8.9, and two real requests |
| oMLX audio replies | Only text, language, duration and segments. oMLX records audio requests with zero tokens. | Same |
| oMLX `GET /api/status` | Version, loaded models, memory used and allowed, active and waiting requests. Needs the API key. | Same, read twice |

In the live oMLX check:

- Hy-MT3-7B wrote 19 tokens in 0.30 s, or 63 tokens per second. The whole reply took 0.35 s, and 2.6 s the first time, when the model was loading.
- The Cohere reply to six seconds of silence had the four fields above and no timing. Its response time says nothing about real speech.
- The status reply took 1 to 11 ms. The memory oMLX allows fell from 107 to 91 GB as models loaded, so read it each time.

Neither web service's headers say when the daily count resets.

## Iced findings

Read in the source of Iced 0.14. Nothing was built.

| Need | Finding |
|---|---|
| More dialog | `stack` and `opaque` can place it over the captions and block clicks behind it |
| Help message on a click | `tooltip` opens only on hover. `float` can draw a message above its neighbors, so the app keeps track of which one is open. Try this early in P1-M33. |
| Bitmap icons | The `image` widget needs Iced's `image` feature, which is off in the prototype and adds an image library. It does not recolor a bitmap, so light and dark need separate files. |
| Scrolling list in a card | `scrollable` supports it. Keeping the reader's place when a line is added at the top is the app's job, as in Info's Events. |

## Order of work

1. Check what can be measured. 2. Contents and names. 3. Layout, states and help messages. 4. Measurement design. 5. Owner review.
