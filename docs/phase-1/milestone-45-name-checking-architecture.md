# P1-M45 Architecture

Status: Planned

How a confirmed caption is checked, and why code has the last word.

[Milestone overview](milestone-45-name-checking-overview.md)

## Modules

New file names are proposals.

| File | Change |
|---|---|
| `src/domain/names.rs` | Acceptance rules, and the lineup roster |
| `src/app/name_checking.rs` | The queue of checks and the text model port |
| `src/app/session.rs` | Sends confirmed captions and takes back results |
| `src/adapters/omlx.rs` | Chat requests, with token counts for Status |
| `src/ui/panels.rs`, `src/ui/settings.rs` | The Corrected English panel and the settings page |

## Decisions

| Question | Decision |
|---|---|
| Which model? | Qwen4-35B-A3B as the default, with thinking off and temperature 0. It is the only one [measured for this](../research/live-correction-for-prototype.md#local-measurements). The settings page offers the text models oMLX lists. |
| What does the model return? | A short list of fixes: the words heard and the roster name. Code applies them. In earlier tests this took 0.24 seconds against 0.5 for rewriting the caption, and it cannot change other words. |
| When is a fix accepted? | When the heard words are in the caption, the name is in the match roster and belongs to one person, and the two are similar enough. Otherwise the original stays. |
| What if checks fall behind? | One runs at a time and the queue is short. The oldest waiting caption is marked “Not checked”. |
| What happens on Stop? | Checks may finish while the last captions do. Any left then are marked “Not checked”, so Stop takes no longer. |
| How does a lineup arrive? | `main` passes usable lineups from Match info to the roster library, and new roster revisions to the session. |

## Order of work

1. Write the acceptance rules with tests, using the known mistakes from the earlier measurements.
2. Add chat requests and the queue.
3. Connect the panel, settings and Status.
4. Add lineups.
5. Agree the limits, then score.

## Risks and open points

- Text alone cannot prove what was said. A plausible fix can still be wrong, so results are scored against the reference transcripts.
- Qwen4 uses about 49 GB. If it slows captions, bring the figures and a smaller model to the owner.
- The similarity limit must be set on some recordings and scored on others.
