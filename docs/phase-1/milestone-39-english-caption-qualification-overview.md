# P1-M39 English Caption Qualification

Status: Planned

Measure accuracy and delay on recordings, choose the default window, and follow one live match. [Protocol](../architecture/qualification.md)

## Scope

In scope: the three scored recordings and the unseen Hull City–Liverpool recording, each through phrases, fixed windows, and rolling 6 and 12 seconds.

Out of scope: Voxtral, which is P1-M47.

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
- [ ] Follow one live match.
