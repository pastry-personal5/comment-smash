# P1-M41 Match Setup

Status: Active

Open the app on a list of the day's matches, so the viewer can pick one and start. [Architecture](milestone-41-match-setup-architecture.md)

Design: [Match setup](../ux-gui.md#match-setup) · [Match list](../architecture/match-info.md#match-list)

## Scope

In scope: the Match setup screen, the Premier League club list, the match list from Highlightly, both kickoff times, **Choose clubs…**, **No match**, **Last used**, the toolbar's **Match** button, a Highlightly key field in Settings and Highlightly's request count in Status.

Out of scope: squads, **Change…** and **Load match sheet…** (P1-M44), and working switches for Match info (P1-M42), Name checking (P1-M45) and Korean translation (P1-M46). Those switches are shown disabled until then.

## Completion checklist

- [x] Tests cover grouping, order, the UK date near midnight, the move to tomorrow, a half-failed fetch, further pages, youth and women's teams, and both kickoff times across a clock change.
- [x] A test shows that no score leaves the Highlightly adapter.
- [x] Tests cover automatic selection, and that a late list never changes the viewer's choice.
- [x] **Start** works while the list loads, after it fails and with **No match**.
- [x] A missing or refused key, an unreachable service and a used-up quota each show their own message.
- [x] A Highlightly key typed in Settings is hidden, is saved in a private file, and wins over the config key. Removing it goes back to the config key.
- [x] The key appears in no log or problem line.
- [ ] The real list matches the day's published fixtures, checked on a day with matches.
- [x] At 1200 × 700 the list scrolls and **Start** stays visible.
- [x] The chosen clubs are offered as **Last used** after a relaunch when the list cannot load.
- [x] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Notes

- Checked in the app on 2026-12-31 with a separate home folder. The real list showed Leeds United – Everton for 1 January, because no match was left on 31 December. The full comparison with published fixtures needs a day with several matches, such as 2 January 2027.
- The 1200 × 700 check used a local server with 12 made-up matches in four competitions.
- The licenses of `rustls`, `jiff` and what they bring in are MIT, Apache-2.0, ISC, BSD, Unlicense, CC0 or similar, and are compatible with Apache-2.0. `jiff` reads the time zones that come with macOS.
- Shakhtar Donetsk and Hapoel Beer Sheva have no stadium time, because they play at home in other countries.
