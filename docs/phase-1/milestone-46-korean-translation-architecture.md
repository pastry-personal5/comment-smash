# P1-M46 Architecture

Status: Active

How a caption is translated without holding up English.

[Milestone overview](milestone-46-korean-translation-overview.md)

## Modules

New file names are proposals.

| File | Change |
|---|---|
| `src/domain/translation.rs` | Which English to send, the names in it, and the reply checks |
| `src/domain/session.rs` | A translation state for each caption in the snapshot |
| `src/domain/roster.rs` | `korean_names` is used at last, so its “dead code” mark goes |
| `src/app/translation.rs` | The queue, modeled on `Checker` in `name_checking.rs` |
| `src/app/name_checking.rs` | A `translate` request on the `TextModel` port, which has only `find_names` today |
| `src/app/session.rs` | Takes the mode, match and squads at Start, apart from name checking. Sends captions, or waits for their name check, and takes back results. |
| `src/app/rosters.rs` | Gives out the full squads. `full` is private today. |
| `src/app/settings.rs`, `src/adapters/settings_file.rs` | The values of the Translate page |
| `src/domain/status.rs`, `src/app/status.rs` | Response times and tokens for translation, and its problems |
| `src/adapters/omlx.rs` | The Hy-MT3 request settings |
| `src/ui/mod.rs` | Passes the mode, match and squads to the session at Start |
| `src/ui/panels.rs`, `src/ui/settings.rs`, `src/ui/status.rs`, `src/ui/sample.rs` | The Korean panel, the Translate page and the Status rows. `sample.rs` is deleted. |
| `src/qualify.rs`, `src/qualify/translation.rs` | Replays that save when each caption was confirmed and translated, the review sheet and the provisional counts |
| `data/p1-m46/` | Saved replays, the sheet and its key |

## Decisions

| Question | Decision |
|---|---|
| Which model and prompt? | `Hy-MT3-7B-MLX-8bit`, with the [tested prompt](../research/translation-settings.md#prompt). Every setting is sent, because the defaults saved in oMLX are wrong for translation. |
| What does the prompt say about the match? | The two clubs, and the competition if the match list gave one. The tested prompt names the Premier League, which would be wrong for a cup match. |
| What if there is no match? | The prompt leaves out the clubs and names. **From transcription** still works. |
| What if the squads are not ready at Start? | The clubs are sent, but no names. **From transcription** runs. **After correction** cannot, because name checking does not run, and the panel says so. |
| Which squads are used? | The full squads from Start, also after a lineup arrives. Commentators name players who are not in the lineup, and their Korean names are still right. |
| Which earlier captions are sent? | The confirmed captions just before it in the transcript, up to the number in Settings. **From transcription** sends their original English. **After correction** sends the corrected English where there is some. |
| How are names found in a caption? | As whole words with the same capitals, longest first, so “Rice” is found and “rice” is not. A full name also covers its surname. |
| Which Korean names does the reply check look for? | Those of roster members not named in the caption, as whole words that may end in a Korean particle. A name found only in an earlier caption counts as not named. Skip names of one syllable, such as “우”, because they occur inside ordinary words. |
| Is a failed translation tried again? | No. It is marked unavailable. Reconsider only if the replays miss the limit for captions without Korean. |
| What if translations fall behind? | One runs at a time, with a deadline of 5 seconds, and up to 5 captions wait. The earliest waiting caption in the transcript goes next. When a sixth arrives, the earliest is marked unavailable. A caption waiting for its name check does not take a place in the queue. |
| Do later captions wait for a slow name check? | No. A caption joins the queue when its English is settled. A caption with no doubtful name settles at once, so it can overtake an earlier one. Each has its own place in the panel, so nothing moves. |
| What about the first request? | As in P1-M45, one short request at Start loads the model without holding up listening. |
| What happens on Stop? | As in [P1-M45](milestone-45-name-checking-architecture.md#decisions), Stop does not wait, so the last caption is usually unavailable. |
| How is the review kept blind? | A script writes the English and both Korean versions in random order, with the key in a separate file. Each row has boxes for meaning, names, scores and negation. |
| Who reviews, and when? | The owner, in P1-M64. This milestone prepares the sheet and gives provisional counts, so a clear failure still shows early. |
| Which commentary is reviewed? | The 104 confirmed captions of Hull City–Liverpool in the [saved 12-second run](../../data/p1-m39/epl-0006-hull-city-vs-liverpool--rolling-12.json), because the prompt was tuned on another match. No new replay is needed. |
| Which Korean names are used in qualification? | The [Wikipedia squads](../../data/p1-m45/README.md) saved in P1-M45. The team sheets have no Korean names. Only 10 of 34 people at Hull City have one, against 25 of 36 at Liverpool, so count names with and without one separately. |
| How are the two modes compared? | The sheet also has the 22 captions that name checking changed in the [P1-M45 replay](../../data/p1-m45/epl-0006-hull-city-vs-liverpool--rolling-12--names-working.json), each translated by Hy-MT3 from the original and from the corrected English. |

## Order of work

1. Write the input rules and reply checks with tests.
2. Add the queue and both modes, tested with a stub.
3. Connect saved settings, the panel, the settings page and Status.
4. Prepare the sheet, the counts and the provisional reading. Bring a clear failure to the owner before the replays.
5. Run the paired replays and the live check, then record the result.
6. Hand the sheet over to P1-M64.

## Risks and open points

- Hy-MT3 working without a pause doubled Cohere's response time in a short test, to 0.35 seconds. The replays, and later the full match in P1-M64, must confirm that captions stay on time.
- Three models were never loaded together. Qwen4 and Cohere used 55.7 GB in the P1-M45 replays, and Hy-MT3 needs 8.6 GB. That is about 64 GB, below the 91 GB that oMLX allowed on 2026-12-31, but that limit changes while it runs.
- At Start, up to three models load at once. Captions confirmed before Hy-MT3 is ready wait, and all but the newest 5 stay without Korean. Report them apart from the 2% limit if a replay starts cold.
- When an earlier caption helps the model replace “he” with a name, the reply check rejects a right translation. Count these in the replays before loosening the check.
- 16 of the 104 captions to review have three words or fewer. Short captions give the model little to go on, so report them separately.
- The Qwen4 side of the review needs its own prompt settings, already [tested](../research/translation-settings.md#recommended-starting-settings).
- The review now comes after the feature is built. If Hy-MT3 fails it, a new model needs the owner's approval, its own prompt, and these replays again.
