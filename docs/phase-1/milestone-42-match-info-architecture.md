# P1-M42 Architecture

Status: Planned

How observations are requested, held back and shown.

[Milestone overview](milestone-42-match-info-overview.md)

## Modules

New file names are proposals.

| File | Change |
|---|---|
| `src/domain/match_info.rs` | Match values, request schedule, delay, start and end times, and lineup checks |
| `src/app/match_info.rs` | The service that owns the switch, match, observations and snapshots |
| `src/adapters/highlightly.rs` | Match state, lineups, table, last five and head-to-head |
| `src/app/status.rs` | Highlightly failures and request counts |
| `src/ui/info.rs` | Real content in place of the samples |

## Decisions

| Question | Decision |
|---|---|
| How does Info stay apart from captions? | It has its own service, snapshots and requests. The session coordinator knows nothing about it. |
| Where is the delay applied? | In the service, before a snapshot is published. The UI never holds information it must hide. |
| Who decides the next request? | A plain function that takes the match state, the time and the requests left. |
| Is the match found by ID or by clubs? | By ID when it was chosen from the list. Clubs chosen by hand need a search of up to two requests. |
| What happens to the current match in Form? | The adapter removes it before anything else sees it, because the source includes its live score. |

## Order of work

1. Write the schedule and delay rules with tests.
2. Build the service with a stub source.
3. Extend the Highlightly adapter against the stub server.
4. Replace the sample content in Info.
5. Follow a real match.

## Risks and open points

- A match needs about 80 of 100 daily requests. Keep that day's quota free for the live check.
- The free source can be a few minutes late or incomplete. If it proves unusable, take the [recorded alternative](../research/live-match-info.md#sources-ruled-out) to the owner.
- The time of the quota's daily reset is not known. Record it during the live check.
