# P1-M44 Rosters

Status: Planned

Get both clubs' players, managers and Korean names before Start. [Architecture](milestone-44-rosters-architecture.md)

Design: [Rosters and storage](../architecture/rosters-and-storage.md) · [Decision to use Wikipedia](../research/roster-providers.md#decision)

## Scope

In scope: Wikipedia squads and managers, Korean names, saved club rosters, match-sheet files, opponents outside the league, and the squad line, credits, **Refresh squads**, **Change…** and **Load match sheet…** in Match setup.

Out of scope: using a roster to correct captions, and matchday lineups. Both are P1-M45.

## Completion checklist

- [ ] Tests cover both squad templates, skipped reserve and loan sections, an unreadable page, and size limits.
- [ ] Tests cover spoken forms, shared surnames and the Korean name rules, including Japanese and Chinese names.
- [ ] Tests cover the 24-hour rule, a failed fetch with and without a saved copy, an interrupted save and an unknown file version.
- [ ] Tests cover a late reply after a new choice, HTTP 429 and a missing contact setting.
- [ ] All four saved match sheets load. A broken one names the file and the problem.
- [ ] Every club in the club list gives a squad and a manager from the real page.
- [ ] The [coverage check](../research/roster-providers.md#coverage-check) and the count of Korean names are repeated with the real parser and recorded.
- [ ] An opponent outside the league can be found, changed and set to **None of these**.
- [ ] Credits link to each page used and to the license.
- [ ] **Start** never waits for a roster.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.
