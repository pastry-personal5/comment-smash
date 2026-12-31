# P1-M22 Additional Research

Status: Done

Research web sources for match information, and add an **Info** panel to the v1.0.0 UX and architecture.

## Scope

In scope: lineups with the starting formation, live score, events, live commentary, BBC live pages, and match start and end times. Also the panel's design, its place in the layers, and the use of lineups in name checking.

Out of scope: application code and purchases. The owner first chose to use documentation only, then supplied keys for both services, which allowed a check during live matches.

The owner exempted this milestone from [tests and other automated validation](../archive/phase-1/phase-1-historical-notes.md#milestone-notes).

## Completion checklist

- [x] Compare sources by data, timing, cost and terms, and state what was not confirmed. [Research](../research/live-match-info.md)
- [x] Check both services during live matches: data, delay, requests used and player names. [Live check](../research/live-match-info.md#check-with-a-live-match)
- [x] Compare further items for the panel's sidebar and choose which to include. [Items](../research/live-match-info.md#items-for-the-info-sidebar)
- [x] Record the owner's choices and the design decisions. [Decisions](milestone-22-additional-research-architecture.md)
- [x] Define the components, port, data flow, request schedule and delay within the four layers. [Match info](../architecture/match-info.md)
- [x] Define how a lineup reaches name checking during a session. [Matchday lineup](../architecture/rosters-and-storage.md#matchday-lineup)
- [x] Add the panel's contents, layout, states and names. [UX GUI](../ux-gui.md#info) · [Information architecture](../ux-information-architecture.md) · [Terms](../ux-terms.md#match-info)
- [x] Update the product specification, contributor rules, documentation index and phase records, and check relative links.

## Handoff

- **P1-M33 Scaffolding** builds the window and panels only, so the Info panel holds sample content.
- **Match info work** follows later. Both keys are in the local config. The owner still needs to supply the “Powered by The Guardian” logo file. Finish with a [whole-match check](../architecture/match-info.md#tests). If the data is too late or incomplete, return to the [alternatives](../research/live-match-info.md#sources-ruled-out).
- **Name checking work** adds the lineup once name checking itself exists.
