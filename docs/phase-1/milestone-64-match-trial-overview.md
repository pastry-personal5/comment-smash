# P1-M64 v1.0.0 Match Trial

Status: Planned

Finish the checks that need the owner, follow two real matches, and give the owner what is needed for the v1.0.0 release decision. [Architecture](milestone-64-match-trial-architecture.md) · [Execution plan](milestone-64-match-trial-execution-plan.md)

Design: [Release decision](../product-spec.md#release-decision) · [Live checks](../architecture/qualification.md#promotion-and-live-checks)

## Scope

In scope:

- The open checks of [P1-M37](milestone-37-audio-capture-overview.md#completion-checklist), [P1-M40](milestone-40-settings-overview.md#completion-checklist) and [P1-M48](milestone-48-ux-finish-overview.md#moved-to-p1-m64)
- A first live recording of System audio and the microphone, which [P1-M51](milestone-51-recordings-overview.md#results) did not try
- Match 1, which also finishes the open checks of [P1-M41](milestone-41-match-setup-overview.md#completion-checklist), [P1-M42](milestone-42-match-info-overview.md#completion-checklist) and [P1-M43](milestone-43-live-text-overview.md#completion-checklist)
- Match 2, a full match with every feature on, with delay and memory measured
- A small change to the replay test, so that it can use a recording made in the app
- Fixes for faults that [block the trial](milestone-64-match-trial-architecture.md#faults)

Out of scope: new features, other models, word times, new accuracy scores, a second blind Korean review, installers and notarization.

## Limits

These were approved in earlier milestones. They inform the release decision and [do not block it](../product-spec.md#release-decision).

| Measure, in match 2 | Limit | From |
|---|---|---|
| Missed audio | None | [P1-M39](milestone-39-english-caption-qualification-overview.md#limits) |
| Recognition requests | 95% wait under 1 second | P1-M39 |
| Stop | Finishes within 3 seconds | P1-M39 |
| Captions without Korean, apart from the last one after Stop | At most 2% | [P1-M46](milestone-46-korean-translation-overview.md#limits) |
| After correction, from confirmed English to Korean | p95 at most 4 seconds | P1-M46 |

Two more figures have no limit: how request times and memory change from the first to the last 15 minutes, and the time to confirm English.

## Open questions

The owner has not answered these. The plan uses the proposal until then.

| Question | Proposal |
|---|---|
| How many full matches? | Two. Add a third only if match 2 leads to a fix in audio or captions. |
| What does a release include? | After a yes: version 1.0.0 in `Cargo.toml`, a release build and a local `v1.0.0` git tag. Pushing is asked separately. |

## Needed from the owner

- [ ] Approve this plan and answer the open questions.
- [ ] Review P1-M51, so that the trial runs on accepted code.
- [ ] Choose both matches, on different days.
- [ ] Run the checks by hand, and watch both matches.
- [ ] Make the release decision.

## Completion checklist

- [ ] The replay test takes the match and squads from an app recording, with a test.
- [ ] Microphone: captions, refused permission, Stop and restart, and a changed or removed device are checked, and P1-M37 is closed.
- [ ] Settings: a new port and key, **Check again** and **Show in Finder** are checked, and the owner reviewed P1-M40.
- [ ] Every check by hand from P1-M48 is done.
- [ ] A live recording of each audio source plays, and its captions match its sound.
- [ ] Match 1 was followed from an hour before kickoff to full time. Its figures are recorded, and the owner reviewed P1-M41, P1-M42 and P1-M43.
- [ ] Match 2 was followed to full time with every feature on, and each limit has a recorded result.
- [ ] Every fault found is fixed and checked again, or listed for the release decision.
- [ ] `make check` passes on the code that is released, and affected docs are updated.
- [ ] The owner made the release decision, and it is recorded.

## Results

None yet.
