# P1-M47 Voxtral Realtime Decision

Status: Planned

Find out whether Voxtral gives better live captions than Cohere, and enable it only if it does. [Architecture](milestone-47-voxtral-decision-architecture.md)

Design: [Caption qualification](../architecture/qualification.md) · [Conditional realtime adapter](../architecture/recognition-and-omlx.md#conditional-realtime-adapter)

## Scope

In scope: word times for a sample, a paced replay test of Voxtral 4-bit against the best Cohere setup, the decision, and the app adapter only if Voxtral passes.

Out of scope: other speech models, and prompts with player names.

## Completion checklist

- [ ] The owner saw the word-time prompts before they were used.
- [ ] Word times exist for the sample, and some were checked by ear. The size of the errors found is recorded.
- [ ] The owner approved the limits and the run settings were fixed before scoring.
- [ ] Both paths ran on the same recordings at normal speed, with accuracy, delay, names and continuity recorded.
- [ ] A full-match run shows whether Voxtral keeps going past its duration and token limits.
- [ ] The delay limits left open in [P1-M39](milestone-39-english-caption-qualification-overview.md#limits) are checked with the same word times.
- [ ] The owner made the decision, and it is recorded with the result for each limit.
- [ ] If Voxtral passes: the adapter has stub tests for readiness, stalls, conflicts in the final text and Stop, and a live session works.
- [ ] If it does not: no Voxtral code or library is left in the app.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Needed from the owner

- [ ] Run the word-time prompts in ChatGPT Astra, after reviewing them.
- [ ] Check a few word times by ear.
- [ ] Approve the limits, then make the decision.
