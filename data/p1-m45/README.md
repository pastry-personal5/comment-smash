# P1-M45 name checking data

Status: Complete

Squads and replays used to qualify [name checking](../../docs/phase-1/milestone-45-name-checking-overview.md#results).

- `squads/` holds six club rosters from Wikipedia, fetched on 2026-12-31. Player and manager names come from each club's English page, and Korean names from Korean Wikipedia. Each file gives the page, its link and its revision. The text is by Wikipedia contributors, under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). It was changed from page tables into lists of names.
- The `.json` files are replays with name checking off, working and failing. `src/qualify.rs` describes their fields.
