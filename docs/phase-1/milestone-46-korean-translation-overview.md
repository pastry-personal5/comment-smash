# P1-M46 Korean Translation

Status: Active

Show each confirmed English caption in Korean, in its own panel. [Architecture](milestone-46-korean-translation-architecture.md)

Design: [Korean translation](../architecture/caption-assembly.md#optional-korean-translation) · [Translation settings](../research/translation-settings.md)

## Scope

In scope: both translation modes, the Korean panel, the Translate settings page, Korean names, reply checks, measurements in Status, and qualification.

Out of scope: a choice of translation model, other languages, cloud translation, and translating unconfirmed captions. The full-match run and the owner's blind review are in P1-M64. [Moved checks](#moved-to-p1-m64)

## Limits

The owner approved these on 2026-12-31, before the review and the replays. A serious mistake is a wrong player, club or score, or a meaning turned around.

| Measure | Limit |
|---|---|
| Serious mistakes by Hy-MT3 in the blind review, checked in P1-M64 | At most 10% of captions, whatever Qwen4 scores |
| Captions without Korean, apart from the last one after Stop | At most 2% |
| **From transcription**, from confirmed English to Korean | p95 at most 3 seconds |
| **After correction**, from confirmed English to Korean | p95 at most 4 seconds |
| Original English | The [limits of P1-M45](milestone-45-name-checking-overview.md#limits), compared with translation off |
| Stop | At most 0.2 seconds longer than with translation off |

## Completion checklist

- [ ] Tests cover the English sent in each mode, including when a name check changes, keeps or cannot finish a caption.
- [ ] Tests cover each reply check, and late, failed and slow replies, and a full queue.
- [ ] Tests cover a caption that needs no name check and so is ready before an earlier one that is still being checked. Each Korean caption stays in its own place.
- [ ] Tests cover Stop and a restart with translations outstanding. No caption is left as “Translating…”.
- [ ] Tests show that only names in the caption are sent, that earlier captions are sent in English only, and that nothing from an earlier session is sent.
- [ ] Tests cover a session without a match, and a match sheet, which has no Korean names.
- [ ] Tests cover the saved mode and Translate page values, and **Restore**.
- [ ] With the model missing, the panel says so and English captions still start.
- [ ] The result for each limit is recorded, except the blind review.
- [ ] The same commentary was replayed with **Off**, **From transcription** and **After correction**, with name checking on in both modes.
- [ ] The blind review sheet and its separate key are saved in `data/p1-m46/`, ready for the owner.
- [ ] A script counted, for every row and both models, listed names spelled as listed, numbers kept, and replies that failed a check. Claude also read the Hy-MT3 rows for serious mistakes. Both are recorded as provisional, and do not replace the review.
- [ ] Delay and memory with Hy-MT3, Qwen4 and Cohere together are recorded for the paired replays.
- [ ] Tests show that an unconfirmed caption is not sent, keeps its place with “(not confirmed)”, and does not count as No Korean.
- [ ] Both modes worked in a live session on the reference Mac.
- [ ] Korean no longer shows sample content, and the “Sample” label is gone from the app.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Needed from the owner

- [x] Approve or change the limits.
- [x] Decide what Korean shows for a caption that was never confirmed: its place says “(not confirmed)”, without a translation.
- [ ] Only if a speed, delay or missing-caption limit fails: decide whether Hy-MT3 stays.

## Moved to P1-M64

These need the owner, so they do not hold up this milestone.

- [ ] Fill in the blind review sheet, about 126 rows, without opening the key or the provisional counts.
- [ ] Record the result against the 10% limit. If it fails, the owner decides whether Hy-MT3 stays.
