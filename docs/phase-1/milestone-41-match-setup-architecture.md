# P1-M41 Architecture

Status: Active

How the match list is fetched, kept free of scores and shown.

[Milestone overview](milestone-41-match-setup-overview.md)

## Modules

| File | Change |
|---|---|
| `src/domain/clubs.rs` | Our own ID and name for each Premier League club |
| `src/domain/matches.rs` | List entries, grouping, status, and which match is selected |
| `src/app/match_list.rs` | The list for the day, and the match info source port |
| `src/adapters/web.rs` | One HTTPS client with deadlines and size limits, for all web sources |
| `src/adapters/highlightly.rs` | Requests, JSON, team IDs and quota headers |
| `src/adapters/config.rs` | The Highlightly key from the local config |
| `src/adapters/settings_file.rs`, `src/ui/settings.rs` | The Highlightly key typed in Settings → General |
| `src/ui/setup.rs` | The Match setup screen |

## Decisions

| Question | Decision |
|---|---|
| How are web requests encrypted? | `reqwest` with its `rustls` feature. The oMLX client stays separate, without redirects or proxies, so local text cannot take a web route. |
| Which library handles time zones? | `jiff`. Confirm its license and where it gets zone data on macOS before adding it. |
| Where do team IDs live? | In the adapter. `domain` knows only our own club IDs, so another provider changes nothing else. |
| How is stadium time found? | London for home clubs in the list, and a checked-in zone for known European clubs. Otherwise it shows “–”. |
| Who works out the match status? | A plain function, from kickoff, last known state and the clock. |
| Where does the Highlightly key come from? | From Settings, or else from the local config, in the same way as the [oMLX key](milestone-40-settings-architecture.md#decisions). It has its own private file. The owner chose this on 2026-12-31. |
| Are redirects followed? | No. A redirect counts as a failure, so a key is never sent to another address. |

## Order of work

1. Check the licenses of `rustls`, `jiff` and what they bring in, then add them.
2. Write the list rules with plain values and times.
3. Add the adapter against a local stub server.
4. Build the screen with a stub source, then connect the real one.
5. Fill in team IDs and European time zones, and check the real list.

## Risks and open points

- Every launch uses two to four of the 100 daily requests. Use the stub while developing.
- The club list must be updated each season.
- The European opponents' time zones can be filled in only for clubs known at the time.
