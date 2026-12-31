# P1-M39 English Caption Qualification

Status: Done

Measure accuracy and delay on recordings, and choose the default window. [Architecture](milestone-39-english-caption-qualification-architecture.md) · [Protocol](../architecture/qualification.md)

## Scope

In scope: the three scored recordings and the unseen Hull City–Liverpool recording, each through phrases, fixed windows, and rolling 6 and 12 seconds.

Out of scope: Voxtral, which is P1-M47, and following a live match, which the owner moved to P1-M49.

## Limits

The owner approved these on 2026-12-31, before scoring. WER is the share of wrong, missing and extra words.

- Rolling WER is at most 3 points above the phrase baseline.
- Correct, confirmed words within 4 seconds are at least 15 points more than the baseline.
- Correct player names among those shown are at most 2 points fewer.
- No audio is missed, and 95% of requests wait under 1 second.
- Stop finishes within 3 seconds.
- Use 12 seconds instead of 6 only if WER is at least 1 point better and confirmed words are no more than half a second later.

## Needed from the owner

- [x] Approve or change the limits.
- [x] A [reference transcript](../../data/epl-0006/output-text/epl-0006-hull-city-vs-liverpool-astra-6.3-high.yaml) of Hull City–Liverpool, made like the other three.
- [ ] Word times for a short sample. Deferred by the owner, so accuracy is scored first and the delay limits stay unchecked.

## Results

Replayed on 2026-12-31 on the reference Mac with oMLX 0.8.9, once per run. Run `cargo test -- --ignored --nocapture qualify::score` for the full tables of the [saved runs](../../data/p1-m39/).

| WER, lower is better | Phrases | Fixed 6 s | Rolling 6 s | Rolling 12 s |
|---|---:|---:|---:|---:|
| EPL-0001 | 20.93% | 28.02% | 22.24% | 21.39% |
| EPL-0002 | 41.03% | 43.51% | 45.29% | 40.34% |
| EPL-0003 | 28.56% | 35.29% | 38.00% | 32.25% |
| Hull City–Liverpool, unseen | 8.30% | 10.40% | 8.39% | 7.52% |
| **All** | **26.84%** | **31.19%** | **30.30%** | **27.16%** |

| Player names | Phrases | Fixed 6 s | Rolling 6 s | Rolling 12 s |
|---|---:|---:|---:|---:|
| Correct among those shown, all | 42.3% | 37.4% | 38.2% | 43.1% |
| Correct among those shown, unseen | 43.4% | 42.5% | 44.2% | 42.9% |
| Correct among those spoken, all | 34.9% | 29.1% | 35.3% | 40.0% |

| Limit | Rolling 6 s | Rolling 12 s |
|---|---|---|
| WER at most 3 points above phrases | **Failed**: 3.5 above. Unseen: 0.1 above | Passed: 0.3 above. Unseen: 0.8 below |
| Names at most 2 points fewer | **Failed**: 4.1 fewer. Unseen: 0.8 more | Passed: 0.8 more. Unseen: 0.5 fewer |
| Confirmed within 4 seconds, 15 points more | Not checked, needs word times | Not checked, needs word times |
| No audio missed | Passed | Passed |
| 95% of requests wait under 1 second | Passed: none waited | Passed: none waited |
| Stop within 3 seconds | Passed: at most 0.22 s | Passed: at most 0.23 s |

The rule for choosing 12 seconds over 6 is only partly met:

- **At least 1 point better WER:** 3.1 points better on all recordings, but 0.9 on the unseen one.
- **Confirmed at most half a second later:** the median word is confirmed 0.03 seconds later. The mean is 1.2 seconds, and 36% of words are more than half a second later, often by about 6. On the unseen recording the mean is 0.3 seconds, and 10% are later. These figures come from matching the words that both runs confirmed, in a one-time check outside the scorer.

The owner chose 12 seconds on 2026-12-31, although the rule is only partly met, because seeing words soon matters more than words that never change. Both windows show new words at about the same time: with 12 seconds they appear 0.02 seconds later at the median and 0.27 on average.

What the runs also show:

- On noisy audio, the start of a 12-second window keeps changing between readings. Nothing after it is confirmed until it settles or leaves the window. The words are still on screen, but as provisional text.
- Provisional text changes more often with 12 seconds: 12 to 25 times a minute, against 9 to 19.
- The errors differ in kind. Over all recordings, phrases miss 497 words and add 237 extra ones, and rolling 12 seconds misses 224 and adds 523.
- Caption start times in the saved rolling runs can be up to 12 seconds too early after a quiet stretch. This was fixed after the runs. A repeat of EPL-0003 with 12 seconds gave the same text, so the scores stand.
- More than half of the player names shown are wrong in every run, even on the clear unseen recording. Cohere writes “Isaac” for Isak and “Sobers lie” for Szoboszlai. A longer window does not fix this. [Name checking](milestone-45-name-checking-overview.md) has to.

## Completion checklist

- [x] Settings and scoring rules were fixed before scoring. [Settings](milestone-39-english-caption-qualification-architecture.md#settings)
- [x] The scorer gives the same result as the archived one on a saved transcript.
- [x] All four recordings were replayed at normal speed through all four runs.
- [x] Stop in mid-sentence was measured for both rolling windows, three times each.
- [x] Each limit that can be checked without word times has a recorded result.
- [x] The owner chose the default window: 12 seconds.
- [x] The formatting, Clippy, test and build gate passes.
- [x] The owner reviewed the result.
