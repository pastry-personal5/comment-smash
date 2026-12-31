# P1-M42 Match Info

Status: Active

Show the score, events, lineups and statistics of the chosen match without giving away goals early. [Architecture](milestone-42-match-info-architecture.md)

Design: [Match info](../architecture/match-info.md) · [Info panel](../ux-gui.md#info)

## Scope

In scope: the Match info switch, the request schedule, the Info delay, the match strip and all six Match data pages.

Out of scope: the Live text tab (P1-M43), which keeps its “Sample” label, and using lineups for name checking (P1-M45).

## Completion checklist

- [x] Tests cover the schedule in each period, spreading requests when few are left, and stopping after the match.
- [x] Tests cover the delay, including a longer delay chosen later and a cancelled goal.
- [x] Tests cover the start and end times, unusable lineups, unknown states and missing fields.
- [x] A test shows that the chosen match never appears in the Form games.
- [x] A test shows that a late reply for an earlier match is ignored.
- [x] With the switch off, only the match list sends requests.
- [x] Captions of the same replay are identical with Match info off, working and failing.
- [x] The switch, delay, tab and sidebar item return after a relaunch.
- [ ] One Premier League match was followed from an hour before kickoff to full time. The record holds when lineups appeared, the score's delay against the video and the requests used.
- [x] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Needed from the owner

- [ ] Watch one match on the reference Mac, and say how the score compares with the video.

## Notes

- Checked in the app on 2026-12-31 with a local server that replayed the real replies of Aston Villa – Liverpool, while captions came from a recording. All six pages, the score, the state and the empty states were viewed. No live match was followed yet.
- With the switch off, the only other request to a web source is the one for [squads](milestone-44-rosters-overview.md).
- The last five games can show four, because the chosen match is taken out.
