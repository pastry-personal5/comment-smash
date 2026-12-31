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

- [x] Tests cover the English sent in each mode, including when a name check changes, keeps or cannot finish a caption.
- [x] Tests cover each reply check, and late, failed and slow replies, and a full queue.
- [x] Tests cover a caption that needs no name check and so is ready before an earlier one that is still being checked. Each Korean caption stays in its own place.
- [x] Tests cover Stop and a restart with translations outstanding. No caption is left as “Translating…”.
- [x] Tests show that only names in the caption are sent, that earlier captions are sent in English only, and that nothing from an earlier session is sent.
- [x] Tests cover a session without a match, and a match sheet, which has no Korean names.
- [x] Tests cover the saved mode and Translate page values, and **Restore**.
- [x] With the model missing, the panel says so and English captions still start.
- [x] The result for each limit is recorded, except the blind review.
- [x] The same commentary was replayed with **Off**, **From transcription** and **After correction**, with name checking on in both modes.
- [x] The blind review sheet and its separate key are saved in `data/p1-m46/`, ready for the owner.
- [x] A script counted, for every row and both models, listed names spelled as listed, numbers kept, and replies that failed a check. Claude also read the Hy-MT3 rows for serious mistakes. Both are recorded as provisional, and do not replace the review.
- [x] Delay and memory with Hy-MT3, Qwen4 and Cohere together are recorded for the paired replays.
- [x] Tests show that an unconfirmed caption is not sent, keeps its place with “(not confirmed)”, and does not count as No Korean.
- [x] Both modes worked in a live session on the reference Mac.
- [x] Korean no longer shows sample content, and the “Sample” label is gone from the app.
- [x] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Results

Measured on 2026-12-31 on the reference Mac with oMLX 0.8.9, with name checking on in every replay. [Saved runs and the review sheet](../../data/p1-m46/README.md)

| Limit | Result |
|---|---|
| Serious mistakes, at most 10% | **Missed:** 14 of 104 (13.5%) in the owner's [blind review](#blind-review) on 2027-01-01. The owner keeps Hy-MT3, with a [fix and a second review](#second-review). |
| Captions without Korean, at most 2% | Passed after a fix: at most 2 of 106 (1.9%) in any replay |
| From transcription, p95 at most 3 s | Passed: 1.6 s |
| After correction, p95 at most 4 s | Passed: 1.6 s |
| Original English | Passed: the same text in all paired replays, with median and p95 time to confirm at most 0.01 seconds later, no audio missed, and no request waited |
| Stop, at most 0.2 s longer | Passed: at most 0.05 s longer |

| Recording | Mode | Confirmed captions | Without Korean | To Korean, median / p95 | Time to confirm English, median / p95 | Stop |
|---|---|---:|---:|---:|---:|---:|
| Hull City–Liverpool | Off | 103 | – | – | 4.24 / 13.23 s | 0.17 s |
| | From transcription | 103 | 1 | 0.61 / 1.62 s | 4.24 / 13.23 s | 0.18 s |
| | After correction | 103 | 0 | 0.70 / 1.60 s | 4.24 / 13.20 s | 0.22 s |
| EPL-0003, noisy | Off | 106 | – | – | 6.21 / 13.48 s | 0.24 s |
| | From transcription | 106 | 0 | 0.47 / 1.43 s | 6.21 / 13.49 s | 0.24 s |
| | After correction | 106 | 2 | 0.52 / 1.47 s | 6.21 / 13.48 s | 0.25 s |

The counts leave out the last caption after Stop, which never has Korean in a replay. Hy-MT3, Qwen4 and Cohere together used 64.1 GB in oMLX.

### Blind review

The owner filled in the sheet without the key. A caption counts once, however many boxes are marked.

| Model | Captions with a serious mistake | Rows |
|---|---:|---|
| Hy-MT3 | 14 of 104 (13.5%) | 14, 23, 29, 30, 39, 40, 41, 45, 46, 51, 65, 66, 90, 94 |
| Qwen4 | 28 of 104 (26.9%) | 3, 4, 5, 10, 14, 20, 22, 24, 28, 29, 35, 38, 40, 41, 45, 47, 48, 50, 51, 53, 59, 63, 74, 79, 86, 89, 92, 103 |

For Hy-MT3, 13 marks are for meaning and 1, row 51, is for names. Of its 14 captions, 4 are among the 16 with three words or fewer. Rows 105 to 126, which compare corrected with original English, have no marks. Claude's provisional reading had found 6 to 10, and only rows 14, 23, 51, 66 and 90 are in both.

### Second review

On 2027-01-01 the owner chose to keep Hy-MT3 and to try a fix, tested on another match. The first limit stays recorded as missed.

- **Football terms:** a caption with one of 33 phrases, such as “swings it in”, is sent with its Korean, as names are. This applied to 17 captions of the three tuning recordings. It corrected wrong events, such as a cross that became a shot, and Claude saw none that became clearly worse. Instructions in the prompt, such as never to add a goal, made no clear difference and were left out.
- **Captions that are only a name:** the app removes “입니다” from “아이작입니다.” The prompt could not do this. “Isaac again.” is not covered.
- **Not covered:** misheard English, cut-off sentences and idioms outside the list.

The second sheet, `review-2.csv`, has the 107 confirmed captions of Newcastle United–Manchester City. No prompt was tuned on them, and nobody read the new translations before the review. Only 9 captions differ between the old and the new version, so the result mostly shows how often Hy-MT3 is wrong on another match, and less what the fix changed. The limit is the same: at most 10%, so at most 10 captions.

**The wrong-name fix:** at first, From transcription on EPL-0003 lost 4 of 106 captions (3.8%) and missed the limit. The wrong-name check had rejected right names: the recognizer writes “Dan Byrne” for Dan Burn, and the model spells both the same way in Korean. A player whose surname sounds like another capitalized word of the caption now passes. That replay was repeated and lost none. The other three replays that translated to the end were not, because the new check only accepts more.

**Live session:** both modes worked with System audio, one after the other in the same run of the app, with corrected names, Korean spellings from the squads, Stop and a restart. No problem was counted.

## Needed from the owner

- [x] Approve or change the limits.
- [x] Decide what Korean shows for a caption that was never confirmed: its place says “(not confirmed)”, without a translation.
- [ ] Only if a speed, delay or missing-caption limit fails: decide whether Hy-MT3 stays.

## Moved to P1-M64

These need the owner, so they do not hold up this milestone.

- [x] Fill in the blind review sheet, about 126 rows, without opening the key or the provisional counts.
- [x] Record the result against the 10% limit: [missed](#blind-review).
- [x] The limit was missed, so the owner decides whether Hy-MT3 stays: it stays, with a fix.
- [ ] Fill in the [second blind review sheet](#second-review), 107 rows, without opening its key.
- [ ] Record the second result against the 10% limit.
