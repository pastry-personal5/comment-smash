# P1-M44 Rosters

Status: Active

Get both clubs' players, managers and Korean names before Start. [Architecture](milestone-44-rosters-architecture.md)

Design: [Rosters and storage](../architecture/rosters-and-storage.md) · [Decision to use Wikipedia](../research/roster-providers.md#decision)

## Scope

In scope: Wikipedia squads and managers, Korean names, saved club rosters, match-sheet files, opponents outside the league, and the squad line, credits, **Refresh squads**, **Change…** and **Load match sheet…** in Match setup.

Out of scope: using a roster to correct captions, and matchday lineups. Both are P1-M45.

## Completion checklist

- [x] Tests cover both squad templates, skipped reserve and loan sections, an unreadable page, and size limits.
- [x] Tests cover spoken forms, shared surnames and the Korean name rules, including Japanese and Chinese names.
- [x] Tests cover the 24-hour rule, a failed fetch with and without a saved copy, an interrupted save and an unknown file version.
- [x] Tests cover a late reply after a new choice, HTTP 429 and a missing contact setting.
- [x] All four saved match sheets load. A broken one names the file and the problem.
- [x] Every club in the club list gives a squad and a manager from the real page.
- [x] The [coverage check](../research/roster-providers.md#coverage-check) and the count of Korean names are repeated with the real parser and recorded.
- [x] An opponent outside the league can be found, changed and set to **None of these**.
- [x] Credits link to each page used and to the license.
- [x] **Start** never waits for a roster.
- [x] `make check` passes, and affected docs are updated.
- [ ] A match sheet was picked in the file chooser. Only opening the chooser was checked.
- [ ] The owner reviewed the result.

## Notes

- All 20 club pages gave a squad and a manager on 2026-12-31. The [coverage check](../research/roster-providers.md#check-with-the-real-parser) holds the counts. Repeat it with `cargo test every_club_page -- --ignored --nocapture`.
- `rfd` 0.18 and what it brings in on macOS use MIT, Apache-2.0 or Zlib, which are compatible with Apache-2.0.
- A search request also returns the pages it finds, so an opponent takes one request and needs no waiting between requests. Four requests in quick succession were accepted with the contact set.
- **Change…** is shown whenever a page was found, even if it is the only one, because that page can be the wrong club.
- The Korean pages showed that Hungarian names put the family name first too, so they follow the rule for Japanese and Chinese names.
- Checked in the app: a league match, a cup opponent, the Korean page list, a saved match sheet through **Last used**, a broken sheet, and a 1200 × 700 window.
