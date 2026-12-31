# P1-M46 Architecture

Status: Planned

How a caption is translated without holding up English.

[Milestone overview](milestone-46-korean-translation-overview.md)

## Modules

New file names are proposals.

| File | Change |
|---|---|
| `src/domain/translation.rs` | Which English to send, the names in it, and the reply checks |
| `src/domain/session.rs` | A translation state for each caption in the snapshot |
| `src/app/translation.rs` | The queue, using the text model port from P1-M45 |
| `src/app/session.rs` | Sends captions, or waits for their name check, and takes back results |
| `src/app/settings.rs`, `src/adapters/settings_file.rs` | The values of the Translate page |
| `src/domain/status.rs`, `src/app/status.rs` | Response times and tokens for translation, and its problems |
| `src/adapters/omlx.rs` | The Hy-MT3 request settings |
| `src/ui/panels.rs`, `src/ui/settings.rs`, `src/ui/status.rs`, `src/ui/sample.rs` | The Korean panel, the Translate page and the Status rows. The sample content is removed. |
| `src/qualify.rs` | Replays with translation, and the review sheet |

## Decisions

| Question | Decision |
|---|---|
| Which model and prompt? | `Hy-MT3-7B-MLX-8bit`, with the [tested prompt](../research/translation-settings.md#prompt). Every setting is sent, because the defaults saved in oMLX are wrong for translation. |
| What does the prompt say about the match? | The two clubs, and the competition if the match list gave one. The tested prompt names the Premier League, which would be wrong for a cup match. |
| What if there is no match? | The prompt leaves out the clubs and names. **From transcription** still works. |
| How are names found in a caption? | As whole words with the same capitals, longest first, so “Rice” is found and “rice” is not. A full name also covers its surname. |
| Which Korean names does the reply check look for? | Those of roster members not named in the English, as whole words that may end in a Korean particle. Skip names of one syllable, such as “우”, because they occur inside ordinary words. |
| Is a failed translation tried again? | No. It is marked unavailable. Reconsider only if the replays miss the limit for captions without Korean. |
| What if translations fall behind? | One runs at a time, in caption order, with a deadline of 5 seconds, and up to 5 captions wait. The oldest waiting caption is marked unavailable. A caption waiting for its name check does not take a place in the queue. |
| Do later captions wait for a slow name check? | No. A caption joins the queue when its English is settled. Checks run one at a time in order, so captions still arrive in order. |
| What about the first request? | As in P1-M45, one short request at Start loads the model without holding up listening. |
| What happens on Stop? | As in [P1-M45](milestone-45-name-checking-architecture.md#decisions), Stop does not wait, so the last caption is usually unavailable. |
| How is the review kept blind? | A script writes the English and both Korean versions in random order, with the key in a separate file. Each row has boxes for meaning, names, scores and negation. |
| Which commentary is reviewed? | The confirmed captions of Hull City–Liverpool in the [saved 12-second run](../../data/p1-m39/epl-0006-hull-city-vs-liverpool--rolling-12.json), because the prompt was tuned on another match. No new replay is needed. |
| Which Korean names are used in qualification? | The Wikipedia squads saved in P1-M45. The team sheets have no Korean names. |
| How are the two modes compared? | The sheet also has the captions that name checking changed, translated from the original and from the corrected English. |

## Order of work

1. Write the input rules and reply checks with tests.
2. Add the queue and both modes, tested with a stub.
3. Connect saved settings, the panel, the settings page and Status.
4. Prepare the sheet for the owner. The review needs no live run, so a failure shows before the replays.
5. Run the paired replays and the live check, then record the result.

## Risks and open points

- Hy-MT3 working without a pause doubled Cohere's response time in a short test, to 0.35 seconds. The replays, and later the full match in P1-M64, must confirm that captions stay on time.
- Three models were never loaded together. Their sizes add up to about 61 GB, below the 91 GB that oMLX allowed on 2026-12-31, but that limit changes while it runs.
- 16 of the 104 captions to review have three words or fewer. Short captions give the model little to go on, so report them separately.
- The Qwen4 side of the review needs its own prompt settings, already [tested](../research/translation-settings.md#recommended-starting-settings).
- If Hy-MT3 fails, changing the model needs the owner's approval.
