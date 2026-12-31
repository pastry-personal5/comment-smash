# P1-M45 Architecture

Status: In progress

How a confirmed caption is checked, and why code has the last word.

[Milestone overview](milestone-45-name-checking-overview.md)

## Modules

| File | Change |
|---|---|
| `src/domain/names.rs` | Acceptance rules, with the prototype's [similarity measure](../../assets/archive/prototype/src/gui/correct.rs) |
| `src/domain/roster.rs` | A revision number for the match roster, and the lineup roster |
| `src/domain/session.rs` | A check result for each caption in the snapshot |
| `src/app/name_checking.rs` | The queue of checks and the text model port |
| `src/app/session.rs` | Takes the roster and model at Start and newer rosters later, sends confirmed captions and takes back results |
| `src/app/rosters.rs` | Builds the new revision from a lineup |
| `src/app/settings.rs`, `src/adapters/settings_file.rs` | The switch, the model and the Korean translation mode. The switch and mode exist only in `ui` today and are not saved. |
| `src/domain/status.rs`, `src/app/status.rs` | Response times and tokens for name checking, and its problems |
| `src/adapters/omlx.rs` | Chat requests with token counts, and the list of text models |
| `src/ui/mod.rs` | Passes usable lineups from Match info to the roster library, and new rosters to the session |
| `src/ui/panels.rs`, `src/ui/settings.rs`, `src/ui/status.rs`, `src/ui/sample.rs` | The Corrected English panel, the settings page and the Status rows. Its sample content is removed. |
| `src/qualify.rs`, `src/qualify/names.rs`, `src/qualify/score.rs` | Replays with name checking, saved squads, and scores for fixed and spoiled names |

## Decisions

| Question | Decision |
|---|---|
| Which model? | `Qwen4-35B-A3B-oQ6e-mtp` as the default. It is the only one [measured for this](../research/live-correction-for-prototype.md#local-measurements). |
| Which request settings? | Thinking off, temperature 0, no penalties, and a limit on tokens. Send all of them, because the [defaults saved in oMLX](../research/translation-settings.md#why-the-defaults-are-wrong) are slow and wrong for this. |
| Which models does the page offer? | Those oMLX lists as `llm` or `vlm`. Qwen4 is listed as `vlm`. The list can hold models that cannot chat, such as SpeechBrain, so a failed request must be harmless. |
| What does the model return? | A short JSON list of fixes: the words heard and the roster name. Code applies them. In earlier tests this took 0.24 seconds against 0.5 for rewriting the caption, and it cannot change other words. |
| When is a fix accepted? | When the heard words are in the caption exactly once, the name is a form in the match roster that belongs to one person, and the two are similar enough. Otherwise the original words stay. [All rules](../architecture/caption-assembly.md#optional-name-checking) |
| Which form is shown? | The form of that person's name that sounds closest to the heard words. The model often gives the full name when only the surname was said. |
| Why is a single word held to 0.68? | At 0.6, tuning with another match's squads changed “Barnett” to “Barnes” and “Rodio” to “Rodon”. The higher limit loses one right fix, “Zambi” to “Manzambi”. |
| Why is “Fernandez” never changed to “Fernandes”? | They sound the same, so text cannot tell a spelling mistake from another player. |
| Is every confirmed caption sent? | No. Code first checks whether any words in it could pass the rules. If not, it counts as checked and kept. On Hull City–Liverpool 36 captions were sent. |
| What if the squads are not ready at Start? | That session runs without name checking, and the panel says so. |
| What if no match is chosen? | The switch shows off and cannot be used, but the saved choice stays for the next match. |
| Does a match sheet take a lineup? | No. The viewer's own file is used as it is. |
| What if the model's fix uses a shared surname? | It is rejected, because the text does not tell who it is. |
| What if one fix is rejected? | The others still count. If none is accepted, the check is complete and keeps the original. An unreadable reply means the check could not complete. |
| How is a caption identified? | By session and its place in the caption list. Finished captions are only added, never changed or moved. |
| Are unconfirmed captions checked? | No. The panel shows the original in its place, marked “(not confirmed)”. |
| What if checks fall behind? | One runs at a time, with a deadline of 5 seconds, and up to 5 captions wait. The oldest waiting caption is marked “Not checked”. In P1-M39 a caption came every 3 to 5 seconds on average, so this should be rare. |
| What about the first request? | oMLX may have to load the model, so one short request goes out at Start with a deadline of 60 seconds. It never holds up listening. |
| What happens on Stop? | Checks may finish while the last captions do, and the rest are marked “Not checked”. Finishing took at most 0.23 seconds in P1-M39 and the last sentence closes at its very end, so the last caption is usually not checked. This is not a problem in Status. |
| How does a lineup arrive? | `ui` owns Match info and the roster library, so it passes the lineup from one to the other, and the new roster to the session. A lineup must pass `are_usable`, because Match info also keeps incomplete ones for display. |

## Recordings

| Use | Recording |
|---|---|
| Setting the similarity limit and the prompt | EPL-0001, EPL-0002 and EPL-0003 |
| Scoring against the limits | Hull City–Liverpool. P1-M39 already quotes two of its mistakes, “Isaac” and “Sobers lie”, so do not use them in the prompt or as test cases that set the limit. |

Save the Wikipedia squads used for scoring with their revision IDs and credits, so a later run has the same names.

## Order of work

1. Write the acceptance rules with tests, using the known mistakes from the [earlier measurements](../research/live-correction-for-prototype.md#local-measurements).
2. Add chat requests and the queue, tested with a stub.
3. Connect the session, saved settings, panel, settings page and Status.
4. Add roster revisions and lineups.
5. Set the similarity limit on the first three recordings, and fix every setting.
6. Score against the limits, and do the live check.

## Risks and open points

- Text alone cannot prove what was said. A plausible fix can still be wrong, so results are scored against the reference transcripts.
- Hull City–Liverpool has only 81 spoken names in 9 minutes, so one name moves the result by more than a point. Report counts beside percentages.
- The scorer counts players only. Check fixes to managers' names by reading them.
- The longest replay is 20 minutes, so slow growth in delay or memory may show only in the full match of P1-M64.
- Qwen4 and Cohere use 55.7 GB of the 95.7 GB that oMLX allowed on 2026-12-31. Qwen4 did not slow captions in the [paired replays](milestone-45-name-checking-overview.md#results).
