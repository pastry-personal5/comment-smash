# P1-M42 Match Info

Status: Planned

Show the score, events, lineups and statistics of the chosen match without giving away goals early. [Architecture](milestone-42-match-info-architecture.md)

Design: [Match info](../architecture/match-info.md) · [Info panel](../ux-gui.md#info)

## Scope

In scope: the Match info switch, the request schedule, the Info delay, the match strip and all six Match data pages.

Out of scope: the Live text tab (P1-M43), which keeps its “Sample” label, and using lineups for name checking (P1-M45).

## Completion checklist

- [ ] Tests cover the schedule in each period, spreading requests when few are left, and stopping after the match.
- [ ] Tests cover the delay, including a longer delay chosen later and a cancelled goal.
- [ ] Tests cover the start and end times, unusable lineups, unknown states and missing fields.
- [ ] A test shows that the chosen match never appears in the Form games.
- [ ] A test shows that a late reply for an earlier match is ignored.
- [ ] With the switch off, only the match list sends requests.
- [ ] Captions of the same replay are identical with Match info off, working and failing.
- [ ] The switch, delay, tab and sidebar item return after a relaunch.
- [ ] One Premier League match was followed from an hour before kickoff to full time. The record holds when lineups appeared, the score's delay against the video and the requests used.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Needed from the owner

- [ ] Watch one match on the reference Mac, and say how the score compares with the video.
