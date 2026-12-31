# P1-M44 Architecture

Status: Active

How a match roster is built, saved and offered.

[Milestone overview](milestone-44-rosters-overview.md)

## Modules

| File | Change |
|---|---|
| `src/domain/roster.rs` | Club and match rosters, spoken forms, ambiguous names and Korean name rules |
| `src/app/rosters.rs` | The roster library, with the roster source and store ports |
| `src/adapters/wikipedia.rs` | Pages, Korean links and opponent search |
| `src/adapters/wikitext.rs` | Squad templates and managers |
| `src/adapters/match_sheet.rs` | The match-sheet reader |
| `src/adapters/roster_files.rs` | One YAML file for each club |
| `src/ui/setup.rs` | The squad line and its controls |

## Decisions

| Question | Decision |
|---|---|
| How is a match sheet picked? | With the macOS file chooser through the `rfd` library. Its license was checked. |
| How is wikitext read? | By our own small parser for the two known squad templates and the manager field. It handles nothing else on the page. |
| Where are page titles kept? | In the Wikipedia adapter, keyed by our own club ID. |
| What if only one club can be read? | The library reports that club. Name checking needs both, and a partial roster is never saved. |
| How are quick repeated requests avoided? | Both clubs share one request, and an opponent search returns its pages in the same reply. HTTP 429 is honored and never retried in the background. |
| How are files written? | The same way as settings: a temporary file, then a rename. |

## Order of work

1. Write the roster and name rules with tests.
2. Add the parser with short saved samples of both templates.
3. Add the store and match-sheet reader.
4. Add opponent search.
5. Connect Match setup, then check every club.

## Risks and open points

- Wikipedia text is under CC BY-SA. Keep test samples short and credit their pages, or write made-up ones.
- Page layouts can change at any time. A failure must name the club, and match sheets remain the way around it.
- 396 of 595 people have a Korean name, so the translation model spells about one name in three.
- A match sheet has no Korean names and no nationalities. The translation model spells every name, and a family name written first, as in “Hwang Hee-chan”, is taken for a first name.
- `MatchRoster` has no revision number yet. P1-M45 adds it with the lineups, which are its first use.
