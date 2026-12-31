# P1-M45 Name Checking

Status: In progress, awaiting the owner’s review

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

- [x] Tests cover each acceptance rule, including shared surnames, names missing from the roster, names that are also ordinary words, and changes to scores, negation or actions.
- [x] Tests cover a reply that is not valid JSON, names words not in the caption, or gives overlapping fixes.
- [x] Tests cover late, failed, slow and out-of-order replies, a full queue, Stop, and a restart with checks outstanding.
- [x] Tests cover building a lineup roster, a lineup that is not usable, one for other clubs, and that only later checks use a new one.
- [x] Tests cover the saved switch and model, a Start before squads are ready, and turning the switch off with **After correction** chosen.
- [x] With the model missing, the panel says so and English captions still start.
- [x] The result for each limit is recorded.
- [x] Paired replays with name checking off, working and failing meet the limits for original English.
- [x] The same passages were scored with no roster, the right roster and an unrelated roster, including one-word calls and crowd noise.
- [x] The right roster was scored as full Wikipedia squads and as the matchday team sheet.
- [x] Caption delay and memory with Qwen4 and Cohere together are recorded for the paired replays.
- [x] Tests show that an unconfirmed caption is not sent, appears unchanged and marked “(not confirmed)”, and does not count as Not checked.
- [x] A live session showed corrected names underlined, and “Not checked” where a check could not finish.
- [x] Corrected English no longer shows sample content.
- [x] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Results

Measured on 2026-12-31 on the reference Mac with oMLX 0.8.9. The request and every limit in code were fixed on EPL-0001 to EPL-0003 first. Hull City–Liverpool was then scored once. Repeat it with `cargo test -- --ignored --nocapture qualify::names::score`.

| Player names fixed, of those shown wrong | Full squads | Team sheet |
|---|---:|---:|
| EPL-0001 | 10 of 43 | 11 of 43 |
| EPL-0002 | 9 of 93 | 9 of 93 |
| EPL-0003 | 8 of 58 | 7 of 58 |
| Hull City–Liverpool, unseen | 25 of 44 | 24 of 44 |

The scorer counts each word of a name, so “Gourna-Douath” counts twice.

| Limit | Result |
|---|---|
| At least 12 of 44 wrong names fixed | Passed: 25 with full squads, 24 with the team sheet |
| At most 1 right name made wrong in each recording | Passed: none |
| No name changed with an unrelated roster | Passed: none, with three unrelated rosters on each recording |
| No other word changed | Passed: every change on Hull City–Liverpool was read against the reference, including both managers |
| Original English | Passed: the same text in all paired replays, with median and p95 time to confirm at most 0.05 seconds later |
| Recognition requests | Passed: no audio missed, and no request waited |

With no roster nothing is sent, so the captions are those of P1-M39. The recordings include one-word calls and crowd noise.

Each paired replay ran once at normal speed. [Saved runs](../../data/p1-m45/README.md)

| Recording | Name checking | Time to confirm, median / p95 | Checks | Corrected | Not checked |
|---|---|---:|---:|---:|---:|
| Hull City–Liverpool | Off | 4.22 / 13.21 s | – | – | – |
| | Working | 4.24 / 13.22 s | 36 | 22 | 0 |
| | Failing | 4.24 / 13.22 s | 36 | 0 | 36 |
| EPL-0003 | Off | 8.20 / 14.17 s | – | – | – |
| | Working, with the team sheet from 250 s | 8.13 / 14.17 s | 17 | 6 | 0 |
| | Failing | 8.23 / 14.22 s | 17 | 0 | 17 |

Time to confirm runs from the start of a caption to when all of it is confirmed, so it includes the time to say it. After the change to the team sheet, the 8 later checks used the new roster and the 9 earlier ones the full squads. oMLX used 55.7 GB in every run, because Qwen4 was already loaded in the ones without name checking.

Most names that stay wrong are too far from the real one to accept safely, such as “Engamoa” for “Ngumoha”, or were not proposed by the model. On Hull City–Liverpool a check took 0.36 seconds at the median and 0.64 at most with full squads.

A live session in the app showed corrected names underlined. A second one, with a model that oMLX does not have, showed the message in the panel, “Not checked” under each caption concerned, and the problems in Status. English captions ran in both.

## Needed from the owner

- [x] Approve or change the limits.
- [x] Decide what Corrected English shows for a caption that was never confirmed: the original, marked “(not confirmed)”. With 12-second windows these were 188 of 735 captions in P1-M39, nearly all on the three noisy recordings.
