# P1-M48 UX Finish

Status: Active

Settle the shortcuts, make scrolling smooth, and close the window and message gaps left by earlier milestones. [Architecture](milestone-48-ux-finish-architecture.md)

Design: [Captions](../ux-gui.md#captions) · [States and messages](../ux-gui.md#states-and-messages) · [Appearance and keyboard](../ux-gui.md#appearance-and-keyboard)

## Scope

In scope:

- **Shortcuts:** the final set, and the Keyboard Shortcuts page that lists it. ↑ and ↓ in Match setup are designed but not built.
- **Smooth scrolling:** caption panels glide to new captions, to **Latest** and to a clicked caption. With Reduce Motion on, they jump.
- **Message bar buttons:** open the macOS audio setting, **Check again** for oMLX, and a link to Settings → Transcribe. They are designed but not built.
- **Problem list:** new problems do not move the text being read. This is designed but not built.
- **Window faults:** the toolbar clicks that registered twice at 1200 × 700 in [P1-M33](milestone-33-scaffolding-overview.md#handoff), as far as tests and the code can explain them.

Out of scope: changing shortcuts in the app, shortcuts that work while another app is active, new menus in the macOS menu bar, smooth scrolling in Info, Status and Settings, VoiceOver, and checks by hand, which are in P1-M64. [Moved checks](#moved-to-p1-m64)

## Shortcuts

Every shortcut in the [current table](../ux-gui.md#appearance-and-keyboard) stays. Two are added:

| Shortcut | Action |
|---|---|
| ⌘W | Close the active floating panel, which hides it. In the main window it does nothing, because closing that window quits the app. |
| ⌘M | Minimize the active window |

## Limits

The owner approved these on 2026-12-31.

Frame times are measured on the reference Mac with 800 captions in each of three docked panels at 1500 × 900, in a release build. Hull City–Liverpool and the three noisy recordings gave 735 captions together.

| Measure | Limit |
|---|---|
| Time between frames while scrolling | p95 at most 33 ms |
| Length of one scroll | At most 0.2 seconds |
| Recognition while the app plays a recording with `--replay` | No audio missed. Median and p95 request time, with waiting, at most 0.2 seconds more than before this milestone. |

If the first limit fails, new captions keep jumping, and only **Latest** and a clicked caption glide. If those also miss it, all scrolling jumps, and the design is changed to say so.

## Completion checklist

- [x] The owner approved the shortcuts, the limits and the scope.
- [ ] Tests cover each shortcut, ⌘W and ⌘M in the main and a floating window, and that ⌘W never quits the app.
- [ ] Tests cover ↑ and ↓ in Match setup: the first and last match, no choice yet, an empty list, a running session, and another screen or a dialog open.
- [ ] A test shows that the Keyboard Shortcuts page lists every shortcut the app handles.
- [ ] Tests show that shortcuts work with Korean input on, and that a key used by a text field does nothing else.
- [ ] Tests cover a scroll that ends at its target, one interrupted by the viewer, a new caption during a scroll, and a panel moved during a scroll.
- [ ] Tests show that following never stops by itself, that a glide to an earlier caption is not taken for the viewer scrolling up, and that no timer runs once scrolling has ended.
- [ ] Tests show that Reduce Motion is read again at each scroll, and that scrolling then jumps.
- [ ] The result for each limit is recorded.
- [ ] Tests show that each message bar button appears only with the problem it can fix, and what it asks for.
- [ ] Tests show that a new problem does not move a scrolled Problem list, also when a line repeats, when the list is full at 200 lines and after **Clear**. At the top, the newest stays visible.
- [ ] A test shows that one toolbar click sends one message. What the code explains about the double clicks is recorded.
- [ ] A live session on the reference Mac, run by Claude with System audio, covers capture, captions, smooth scrolling, Stop and a restart.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Needed from the owner

- [x] Approve or change the two new shortcuts.
- [x] Approve or change the limits.
- [x] Confirm that the message bar buttons and the Problem list belong here. They go beyond the theme, but no other milestone has them.

## Moved to P1-M64

These need the owner at the Mac, so they do not hold up this milestone. P1-M64 fixes the faults they show.

- [ ] Every shortcut, in the main and a floating window, with Korean input on, and with the cursor in a Settings field.
- [ ] At 1200 × 700, each toolbar button acts once for each click.
- [ ] During a session, ⌘Q, Quit in the Dock and logging out each ask first, and **Cancel** keeps the session running.
- [ ] Reduce Motion, turned on and off in macOS while the app runs, takes effect at the next scroll.
- [ ] The message bar button opens the right macOS page for Microphone and for System audio.
- [ ] Scrolling looks smooth and does not disturb reading.
