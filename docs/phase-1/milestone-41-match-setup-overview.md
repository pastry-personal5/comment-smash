# P1-M41 Match Setup

Status: Planned

Open the app on a list of the day's matches, so the viewer can pick one and start. [Architecture](milestone-41-match-setup-architecture.md)

Design: [Match setup](../ux-gui.md#match-setup) · [Match list](../architecture/match-info.md#match-list)

## Scope

In scope: the Match setup screen, the Premier League club list, the match list from Highlightly, both kickoff times, **Choose clubs…**, **No match**, **Last used**, the toolbar's **Match** button and Highlightly's request count in Status.

Out of scope: squads, **Change…** and **Load match sheet…** (P1-M44), and working switches for Match info (P1-M42), Name checking (P1-M45) and Korean translation (P1-M46). Those switches are shown disabled until then.

## Completion checklist

- [ ] Tests cover grouping, order, the UK date near midnight, the move to tomorrow, a half-failed fetch, further pages, youth and women's teams, and both kickoff times across a clock change.
- [ ] A test shows that no score leaves the Highlightly adapter.
- [ ] Tests cover automatic selection, and that a late list never changes the viewer's choice.
- [ ] **Start** works while the list loads, after it fails and with **No match**.
- [ ] A missing or refused key, an unreachable service and a used-up quota each show their own message.
- [ ] The key appears in no log or problem line.
- [ ] The real list matches the day's published fixtures, checked on a day with matches.
- [ ] At 1200 × 700 the list scrolls and **Start** stays visible.
- [ ] The chosen clubs are offered as **Last used** after a relaunch when the list cannot load.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.
