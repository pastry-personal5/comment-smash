# P1-M24 Refine UX

Status: Done

Add a **Status** screen to v1.0.0, move Settings to the bottom of the sidebar, turn More into a dialog and add bitmap help buttons. This milestone changes documents only.

## Scope

In scope: the Status pages, their cards, the problem list, the More dialog, help buttons and their messages, and where each measurement comes from.

Out of scope: application code, icon files, new dependencies and the frozen GUI prototype.

The owner exempted this milestone from [tests and other automated validation](../archive/phase-1/phase-1-historical-notes.md#milestone-notes).

## Completion checklist

- [x] Find what can be measured for each value, and check the web services' limit headers with real requests. [Findings](milestone-24-refine-ux-architecture.md#what-can-be-measured)
- [x] Check oMLX's timing and status fields in real replies. [Live check](milestone-24-refine-ux-architecture.md#what-can-be-measured)
- [x] Record the owner's choices and the design decisions. [Decisions](milestone-24-refine-ux-architecture.md)
- [x] Design both Status pages: contents, layout, empty and off states, refresh and the count of new problems. [UX GUI](../ux-gui.md#status) · [Information architecture](../ux-information-architecture.md#status-pages) · [Terms](../ux-terms.md#status)
- [x] Design the More dialog and help buttons, and write every help message. [More dialog](../ux-gui.md#more-dialog) · [Help buttons](../ux-gui.md#help-buttons)
- [x] Define the measurements, averages, problem rules and tests. [Status measurements](../architecture/status.md)
- [x] Check what Iced supports. [Iced findings](milestone-24-refine-ux-architecture.md#iced-findings)
- [x] Update the product specification, contributor rules, documentation index and phase records, and check relative links.
- [x] The owner approved the design on 2026-12-31.

## Handoff

- **P1-M33 Scaffolding** builds the sidebar, both Status pages with sample content, the More dialog and help buttons. It needs three icons drawn, and Iced's `image` feature turned on, which adds an image library. Confirm that with the owner first.
- **Session work** adds the status service with the first real requests.
