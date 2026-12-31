# P1-M21 UX Design

Status: Done

Design the v1.0.0 windows, caption panels, settings and states before scaffolding, from the owner's initial ideas.

## Scope

In scope: starting and stopping a session, choosing a match, reading and matching captions, arranging panels, changing settings, and what the viewer sees when something fails.

Out of scope: application code, VoiceOver support, and anything the [product specification](../product-spec.md#out-of-scope-for-v100) excludes.

This milestone is exempt from [tests and other automated validation](../archive/phase-1/phase-1-historical-notes.md#milestone-notes).

## Completion checklist

- [x] Define what each window, screen, panel and Settings page contains. [Information architecture](../ux-information-architecture.md)
- [x] Define the toolbar, six layouts, docking, floating and hiding. [UX GUI](../ux-gui.md#layouts)
- [x] Define how a viewer matches a caption across panels and windows. [Captions](../ux-gui.md#captions)
- [x] Cover first launch, empty, loading, failure and recovery states, including every item in the [P1-M19 handoff](milestone-19-refine-software-architecture-architecture.md#handoff). [States](../ux-gui.md#states-and-messages)
- [x] Name every control, with an identifier. [UX terms](../ux-terms.md)
- [x] Check the design against what Iced provides. [Constraints](milestone-21-ux-design-architecture.md#iced-constraints)
- [x] Make a clickable prototype and check its main screens as rendered images. It is a private page for the owner: [Comment Smash UX design](https://claude.ai/artifact/L6pgukrdNekMKNGiBaVjpR).
- [x] Update the product specification, architecture, documentation index, contributor rules and phase records, and check relative links.
- [x] The owner approved the design on 2026-12-31, including the Info panel.

## Handoff

- **P1-M22** added the [Info panel](../ux-gui.md#info) after this design was drawn, so the clickable prototype does not show it. The owner decided not to update the prototype any more. The UX documents take precedence.
- **P1-M33 Scaffolding** builds the main window and panels only. Try docking and floating early, because they depend most on Iced.
- **Name checking work** must choose a default model and measure it. The Settings page has a place for it, but no document has chosen one for the main app.
- **First live check** should confirm the starting caption size at the real viewing distance.
