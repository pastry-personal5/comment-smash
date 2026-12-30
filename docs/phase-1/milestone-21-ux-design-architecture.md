# P1-M21 UX decisions

Status: Active

This plan records the owner's direction for P1-M21, the choices made while designing, and what Iced allows. The design itself is in [UX GUI](../ux-gui.md).

[Milestone overview](milestone-21-ux-design-overview.md)

## Owner's direction

- A main window with a left sidebar: Transcribe and Settings.
- Transcribe has a one-row compact toolbar and a grid of 1 × 1, 1 × 2, 2 × 1, 1 × 3, 3 × 1 or 2 × 2.
- English, Corrected English and Korean each have their own “window”, which can be shown, hidden, floated on the Mac's screens or docked in a cell.
- English or Corrected English and Korean are not shown together in one window. The owner confirmed that this means one panel. The panels can sit side by side in the grid.
- Settings is 1500 × 900 with its own sidebar: General, Transcribe with its adjustable values, and more pages as needed.
- VoiceOver is not in v1.0.0.

## Design choices

| Question | Choice |
|---|---|
| “3x1” can mean columns or rows | Name layouts in words, with a picture |
| Matching Korean to English without showing both together | The same elapsed time in every panel, and a click highlights the caption everywhere |
| What happens when no cell is free | The grid grows, so showing a panel always works |
| Closing a floating panel | It hides. It does not end the session or turn the feature off. |
| Two sidebars in Settings | The main sidebar stays, so Transcribe is one click away |
| Settings values | Short lists with a Restore button. The choices bracket the values already tested or recommended. |
| Changing settings during a session | Disabled, because the architecture fixes them at Start |

## Iced constraints

Checked in the source of the Iced 0.14 crates used by the prototype. Nothing was built.

| Need | Finding |
|---|---|
| Several windows | `iced::daemon` supports them, with open, close, move and resize |
| Grid and dragging panels | `pane_grid` supports splits and drag to swap. Empty cells and drags from a floating window are not built in, so floating panels return with the **Dock** button. |
| Menus over content | Overlays are available |
| macOS menu bar | Not provided. Shortcuts are handled inside the app's windows. |
| VoiceOver | Not provided, and not in v1.0.0 |
| Reduce Motion, opening links and system settings, file chooser | Not checked. These may need macOS calls or a new dependency, which needs the owner's approval. |

## Order of work

1. Contents and names. 2. Layout, interaction and states. 3. Clickable prototype and visual check. 4. Owner review. 5. Build in P1-M33 and later milestones.
