# P1-M23 Refine UX

Status: Done

Add **Match setup**, a pane for choosing the match and checking settings before a session, and make dragging the main way to move panels. This milestone changes documents only.

## Scope

In scope: the pane's contents, names, layout, states and match list; the source of the fixtures; squads for cup and European opponents; and dragging a panel by its header.

Out of scope: application code, new dependencies and the frozen GUI prototype.

The owner exempted this milestone from [tests and other automated validation](../archive/phase-1/phase-1-historical-notes.md#milestone-notes).

## Completion checklist

- [x] Compare fixture sources, including web search, and check Highlightly with real requests. [Match list check](../research/live-match-info.md#check-of-the-match-list)
- [x] Check that Wikipedia pages can be found for opponents outside the Premier League. [Check](../research/roster-providers.md#opponents-outside-the-premier-league)
- [x] Record the owner's choices and the design decisions. [Decisions](milestone-23-refine-ux-architecture.md)
- [x] Design Match setup: contents, layout, competitions, both kickoff times, selection, states and keyboard. [UX GUI](../ux-gui.md#match-setup) · [Information architecture](../ux-information-architecture.md#match-setup) · [Terms](../ux-terms.md#match-setup)
- [x] Define panel dragging and check what Iced supports. [Moving panels](../ux-gui.md#moving-panels) · [Iced findings](milestone-23-refine-ux-architecture.md#iced-findings)
- [x] Define the match list's data flow, request budget and privacy. [Match list](../architecture/match-info.md#match-list)
- [x] Update the product specification, contributor rules, documentation index and phase records, and check relative links.
- [x] The owner approved the design on 2026-12-31, after adding **Change…** for a wrong opponent page.

## Handoff

- **P1-M33 Scaffolding** builds the panels and dragging, but not Match setup. Try the whole-cell outline, its label and Esc early, because Iced does not supply them.
- **Match setup work** comes with [Match info](../software-architecture.md#implementation-order). It needs the owner's approval for a time zone library, and time zones for this season's European opponents.
- **Name checking work** adds the search for opponents' pages.
