# P1-M19 Refined architecture decisions

Status: Done

This plan records what P1-M19 changed in the P1-M17 design and why. The [software architecture](../software-architecture.md) holds the resulting design.

[Milestone overview](milestone-19-refine-software-architecture-overview.md)

## Decisions

| Problem in the earlier design | Decision |
|---|---|
| Module boundaries were listed, but no rule said which way dependencies point. | Use four layers in one package, with dependencies pointing inward and wiring in `main`. |
| The session coordinator owned audio history and window scheduling as well as the session. Voxtral needs neither, so adding it would have put branches in the coordinator. | Move both into the rolling recognizer, behind a port that takes frames and a finish request. |
| Timing and state rules were mixed with async work, which makes them hard to change safely. | Keep decisions in plain functions or state machines that take the time as an input. |
| Traits for every component would add code without helping any planned change. | Add ports only for a second implementation or a test stub. |
| Rosters had a provider but no component or storage. | Add a roster library, two readers and a file store. Keep one file per club, with no database. |
| Diagnostics were described only as sanitized log entries. | Add spans with shared IDs, a list of excluded content, hourly files and deletion after one day. |

The 24-hour roster freshness rule and hourly log rotation are design choices made in this milestone. The owner set the one-day log retention.

## Handoff

- **P1-M21 UX Design** covers club selection, refresh, loading a match sheet, the date of an old roster, roster failures, and Wikipedia attribution. It also covers the separate Korean window: when it opens and closes, and how the viewer matches a Korean caption to its English source. Restored settings that are no longer available need a visible state.
- **P1-M33 Scaffolding** follows the [implementation order](../software-architecture.md#implementation-order) and creates a module only when it has code. The owner later limited it to the window and panels, so the approved [logging libraries](../architecture/logging.md#libraries) come with the session work.
- **Roster fetching** sends the project URL from the local config in the [Wikipedia User-Agent](../architecture/rosters-and-storage.md#wikipedia-source). The page must be public before the first request.
