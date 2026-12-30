# P1-M23 UX decisions

Status: Done

This plan records the owner's choices for **Match setup** and panel dragging, the design decisions that follow, and what Iced allows. The design itself is in [UX GUI](../ux-gui.md#match-setup).

[Milestone overview](milestone-23-refine-ux-overview.md)

## Owner's choices

- Clicking Transcribe shows a dialog-like pane for preparing, in the main pane. It lists matches automatically, using the clock, and choosing one sets the teams.
- Use Highlightly for the list, not web search.
- List any match with a Premier League club, grouped by competition. Show finished matches without scores.
- Show both the viewer's local time and the match location's local time.
- Load the list whenever Match setup opens, even with Match info off.
- Show the session settings in Match setup and also keep them in the toolbar and More.
- Do not select the last match's clubs again at launch.
- Get squads for opponents outside the Premier League from Wikipedia.
- Let the viewer pick another search result when the opponent's page is wrong.
- Keep a checked-in list of time zones for stadium time in Europe.
- Refresh the match list only on request, to save requests for the match.
- Stay on the captions after Stop.
- Move panels between cells by dragging their top row.
- Leave Match setup out of P1-M33.

## Design decisions

| Question | Decision |
|---|---|
| Name of the pane | **Match setup**. “Setup” alone is too close to “Settings”. |
| Names of the two times | **Your time** and **Stadium time**. “Local time” could mean either. |
| Pane or window? | A pane in place of the toolbar and grid, so there is only one Start button on screen |
| Transcribe clicked during a session | Shows the captions, because the match is fixed at Start |
| Several matches at the same time | Select none. A wrong guess would load the wrong squads. |
| How many requests? | Two for each day listed, one for England and one for Europe |
| Where the score is removed | In the adapter, so no other part of the app can show it by mistake |
| Who owns the list? | A small component of its own in `app`, because the match info service sends nothing while its switch is off |
| Stadium time abroad | A checked-in list of time zones, because the source gives no country or stadium beforehand |
| Saved settings that need a match | Kept but inactive until squads are ready, so opening the app never erases them |
| Opponents' rosters | Kept in memory only |
| Info panel dragging | Same as the caption panels |

## Iced findings

Read in the source of `iced_widget` 0.14.2 (`pane_grid`). Nothing was built.

| Need | Finding |
|---|---|
| Drag by the header, except its buttons | Built in |
| Telling a click from a drag | Built in, at 10 points |
| Panel follows the pointer, with a grabbing hand | Built in |
| Swap | Built in. The app calls it when a panel is dropped. |
| Empty cells | Not a feature, but an empty cell can be an ordinary pane with placeholder text. Moving to it is then a swap. |
| Outline of the whole cell | Unless the pointer is near the middle, Iced highlights only half of the target. The app needs to hide that and draw its own outline and label. |
| Drop near the grid's outer edge | Reported without a cell. Use the cell under the pointer. |
| Esc during a drag | Not handled. The app can ignore the drop, but the panel may follow the pointer until the button is released. |

## Order of work

1. Check the sources. 2. Contents and names. 3. Layout, interaction and states. 4. Data flow and request budget. 5. Owner review.
