# P1-M22 Match info decisions

Status: Done

This plan records the owner's choices for the **Info** panel and the design decisions that follow. The design itself is in [Match info](../architecture/match-info.md).

[Milestone overview](milestone-22-additional-research-overview.md)

## Owner's choices

- Info is part of v1.0.0. The panel is built in scaffolding with sample content, and its data sources come later.
- Use free sources only, for one match a day, refreshed about every 90 seconds.
- Use tabs to choose what Info shows, with a sidebar inside the Highlightly tab for lineups, statistics and other items, and an adjustable delay against spoilers, starting at 60 seconds because the owner's stream runs 30 to 60 seconds behind.
- Use a switch that is off at first. Updates continue while the panel is hidden.
- Use the lineup in name checking when it is available, including when it arrives during a session.
- Show events, Guardian posts and a button for the BBC page. The posts were first dropped over the [terms](../research/live-match-info.md#guardian). The owner then supplied a developer key, and a check confirmed that the API returns them.

## Design decisions

| Question | Decision |
|---|---|
| New layer or existing ones? | Keep the four layers. Add one use case, the match info service, and one port for each kind of source. |
| Part of the session? | No. It has its own state and snapshots, because it can run before Start and after Stop, and must not affect captions. |
| How does a lineup reach a running session? | Match info gives it to the roster library, which builds a new roster revision for the session. Each component sees only values, and `main` connects them. |
| Exception to “settings fixed at Start”? | One: a newer revision of the same match roster. Everything else stays fixed. |
| Who limits requests? | A plain function in `domain`, using the number of requests left that the source reports. |
| Where does the delay apply? | In `domain`, before a snapshot is published, so the UI never holds a score it must hide. |
| How are the Guardian's AI limits kept? | Live posts have their own type, which only the Info panel receives. |
| When are Table and Form fetched? | Once, when the match is found, instead of when the item is opened. The service then does not depend on what the panel is showing. |
| Store match data? | No. Fetching it again after a relaunch takes a few requests. |
| Opening the BBC page and other links | A small link opener port, because `ui` cannot depend on macOS adapters and tests must not open a browser. |
| Which BBC page? | The scores and fixtures page. Finding the exact live page would mean reading the BBC site automatically. |
| Tabs | One for each source: **Match data** for Highlightly and **Live text** for the Guardian |
| Sidebar items | **Lineups**, **Events**, **Statistics**, **Table**, **Form** and **Match details**. Table and Form cost four requests a match. [Items compared](../research/live-match-info.md#items-for-the-info-sidebar) |
