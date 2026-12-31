# P1-M45 Name Checking

Status: Planned

Correct misheard player and manager names in their own panel, without touching or slowing the original English. [Architecture](milestone-45-name-checking-architecture.md)

Design: [Name checking](../architecture/caption-assembly.md#optional-name-checking) · [Matchday lineup](../architecture/rosters-and-storage.md#matchday-lineup)

## Scope

In scope: the Name checking switch and its saved choice, the Corrected English panel, the Name checking settings page, acceptance rules, matchday lineups, measurements in Status, and qualification.

Out of scope: correcting other words, changing the original English, and checking unconfirmed captions. The full-match run is in P1-M64.

## Limits

The owner approved these on 2026-12-31, before scoring. In P1-M39, rolling 12 seconds showed 77 player names on Hull City–Liverpool, and 33 were right.

| Measure | Limit |
|---|---|
| Wrong names fixed, Hull City–Liverpool | At least 12 of the 44 |
| Right names made wrong, all four recordings | At most 1 in each |
| Names changed with an unrelated roster | None |
| Words changed that are not names | None |
| Original English | Same text as with name checking off. Median and p95 time to confirm at most 0.2 seconds later. |
| Recognition requests | No audio missed, and 95% wait under 1 second |

## Completion checklist

- [ ] Tests cover each acceptance rule, including shared surnames, names missing from the roster, names that are also ordinary words, and changes to scores, negation or actions.
- [ ] Tests cover a reply that is not valid JSON, names words not in the caption, or gives overlapping fixes.
- [ ] Tests cover late, failed, slow and out-of-order replies, a full queue, Stop, and a restart with checks outstanding.
- [ ] Tests cover building a lineup roster, a lineup that is not usable, one for other clubs, and that only later checks use a new one.
- [ ] Tests cover the saved switch and model, a Start before squads are ready, and turning the switch off with **After correction** chosen.
- [ ] With the model missing, the panel says so and English captions still start.
- [ ] The result for each limit is recorded.
- [ ] Paired replays with name checking off, working and failing meet the limits for original English.
- [ ] The same passages were scored with no roster, the right roster and an unrelated roster, including one-word calls and crowd noise.
- [ ] The right roster was scored as full Wikipedia squads and as the matchday team sheet.
- [ ] Caption delay and memory with Qwen4 and Cohere together are recorded for the paired replays.
- [ ] Tests show that an unconfirmed caption is not sent, appears unchanged and marked “(not confirmed)”, and does not count as Not checked.
- [ ] A live session showed corrected names underlined, and “Not checked” where a check could not finish.
- [ ] Corrected English no longer shows sample content.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Needed from the owner

- [x] Approve or change the limits.
- [x] Decide what Corrected English shows for a caption that was never confirmed: the original, marked “(not confirmed)”. With 12-second windows these were 188 of 735 captions in P1-M39, nearly all on the three noisy recordings.
