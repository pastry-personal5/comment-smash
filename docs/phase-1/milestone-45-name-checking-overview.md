# P1-M45 Name Checking

Status: Planned

Correct misheard player and manager names in their own panel, without touching or slowing the original English. [Architecture](milestone-45-name-checking-architecture.md)

Design: [Name checking](../architecture/caption-assembly.md#optional-name-checking) · [Matchday lineup](../architecture/rosters-and-storage.md#matchday-lineup)

## Scope

In scope: the Name checking switch, the Corrected English panel, the Name checking settings page, acceptance rules, matchday lineups, measurements in Status, and qualification.

Out of scope: correcting other words, and changing the original English.

## Completion checklist

- [ ] Tests cover each acceptance rule, including shared surnames, names missing from the roster, and changes to scores, negation or actions.
- [ ] Tests cover late, failed, slow and out-of-order replies, Stop, and a restart with checks outstanding.
- [ ] Tests cover building a lineup roster, and that only later checks use it.
- [ ] The original English and its timing are the same with name checking off, working and failing, in paired replays.
- [ ] The owner approved the limits below before scoring, and the results are recorded.
- [ ] The same passages were scored with no roster, the right roster and an unrelated roster, including one-word calls and crowd noise.
- [ ] Qwen4 and Cohere ran together for a full match, with caption delay and memory recorded.
- [ ] A live session showed corrected names underlined, and “Not checked” where a check could not finish.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Needed from the owner

- [ ] Approve the limits: how many names must be fixed, and how many may be made wrong. Wrong names matter most, so the proposal will allow none with an unrelated roster.
