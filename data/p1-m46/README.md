# P1-M46 Korean translation data

Status: Active

The blind review sheet and the replays used to qualify [Korean translation](../../docs/phase-1/milestone-46-korean-translation-overview.md).

The owner exempted the second review on 2027-01-01, so `review-2.csv` is not filled in. If it is ever used, open `key-2.csv`, which tells which column is the new version, only afterwards.

- `review-2.csv` has the 107 confirmed captions of Newcastle United–Manchester City, translated by Hy-MT3 before and after the [football terms](../../docs/phase-1/milestone-46-korean-translation-overview.md#second-review). Where B says “(same as A)”, fill in only the boxes for A.
- `review.csv` is the first review, filled in on 2027-01-01. `key.csv` tells which model wrote which column, and `counts.md` holds the counts made before it.

- `review.csv` has 126 rows. Each has the English, two Korean versions, A and B, and boxes for meaning, names, score and negation. Put an `x` in a box for a serious mistake: a wrong player, club or score, or a meaning turned around. Leave it empty otherwise.
- The first 104 rows are the confirmed captions of Hull City–Liverpool from the [saved 12-second run](../p1-m39/epl-0006-hull-city-vs-liverpool--rolling-12.json). The last 22 compare something else, which the key explains.
- The `.json` files are replays with name checking on, and translation off, from transcription and after correction. Those with `stop-101.3` stop in the middle of speech. The EPL-0003 run from transcription was repeated after a [fix to the wrong-name check](../../docs/phase-1/milestone-46-korean-translation-overview.md#results). The other runs with translation used the first version of that check. `src/qualify.rs` describes their fields.
