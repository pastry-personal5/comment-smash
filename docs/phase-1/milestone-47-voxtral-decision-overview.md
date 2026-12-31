# P1-M47 Voxtral Realtime Decision

Status: Dropped — on 2026-12-31 the owner chose to stay with Cohere without testing Voxtral further. Nothing below was run or built.

Find out whether Voxtral gives better live captions than Cohere, and enable it only if it does. [Architecture](milestone-47-voxtral-decision-architecture.md)

Design: [Caption qualification](../architecture/qualification.md) · [Conditional realtime adapter](../architecture/recognition-and-omlx.md#conditional-realtime-adapter)

## Scope

In scope: a first check that Voxtral 4-bit works at all on match audio, a paced comparison with the best Cohere setup, the decision, and the app adapter only if Voxtral passes.

Out of scope: word times, which need the owner and are in P1-M64 ([moved checks](#moved-to-p1-m64)), other speech models, the FP16 version of Voxtral, changes to oMLX, and prompts with player names.

## First check

Two known problems could settle the question early:

- **No text on noisy audio.** In [P1-M10](../archive/phase-1/milestone-10-voxtral-realtime-overview.md), Voxtral returned nothing for two minutes of EPL-0003, even with more gain. The cause was not found. One possible cause is in the source of oMLX 0.8.9: a single end-of-text token ends decoding for good, while the connection stays open and says nothing.
- **It stops after about 5½ minutes.** The installed oMLX 0.8.9 starts Voxtral with a limit of 4,096 tokens and offers no way to raise it over the live connection. Voxtral uses one token for every 80 ms of audio, also in silence. A match needs a new connection at least every 5 minutes.

Voxtral goes on to the comparison only if it gives text for that passage of EPL-0003, with new connections after silence if needed, and can change connections during Hull City–Liverpool without losing words. Otherwise the work stops there and the app stays with Cohere, as the owner decided on 2026-12-31. The word times are then not made in P1-M64 either, and the P1-M39 delay limits stay unchecked.

## Completion checklist

- [ ] Both parts of the first check have a recorded result, with the oMLX version. Words near each change of connection were compared with the reference, and with a second run that changes a minute later.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The decision is recorded with the result for each limit that was checked.
- [ ] The owner reviewed the result.

Only if the first check passes:

- [ ] The owner approved the limits and the run settings were fixed before scoring.
- [ ] Voxtral ran on the four recordings at normal speed, with accuracy, delay, names and continuity recorded beside the saved Cohere runs.
- [ ] Words lost at each change of connection, and memory, are recorded for those runs. The full match is in P1-M64.
- [ ] If Voxtral passes: the adapter has stub tests for readiness, stalls, a change of connection, conflicts in the final text and Stop, and a live session works.
- [ ] If it does not: no Voxtral code or WebSocket library is left in the repository. The saved runs and results stay.

## Needed from the owner

- [x] Decide what happens if the first check fails: stop, and stay with Cohere.

Only if it passes:

- [ ] Approve or change the [proposed limits](milestone-47-voxtral-decision-architecture.md#proposed-limits) before scoring.
- [ ] Confirm the decision.

## Moved to P1-M64

Only if the first check passes. These need the owner, so they do not hold up this milestone or its decision.

- [ ] Review the word-time prompts, choose the recording that may be sent to ChatGPT, and run them in ChatGPT Astra.
- [ ] Check at least 20 word times by ear, and record the size of the errors found.
- [ ] Check the delay limits left open in [P1-M39](milestone-39-english-caption-qualification-overview.md#limits) with these times, on the saved runs.
