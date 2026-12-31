# P1-M48 Architecture

Status: Active

How shortcuts, smooth scrolling and the remaining window fixes fit into the current UI code.

[Milestone overview](milestone-48-ux-finish-overview.md)

## Modules

No new dependency is needed. New file names are proposals.

| File | Change |
|---|---|
| `src/ui/shortcuts.rs` | One table of shortcuts: keys, the text shown, and the action. `App::key` and the settings page both read it. |
| `src/ui/glide.rs` | One panel's scroll in progress: start, target and time, as plain rules without Iced widgets |
| `src/ui/motion.rs` | Reads Reduce Motion from macOS |
| `src/ui/mod.rs` | The window a key was pressed in, scrolling, and new messages |
| `src/ui/setup.rs`, `src/app/match_list.rs` | The previous and next match, and keeping the chosen row in view |
| `src/ui/settings.rs` | The Keyboard Shortcuts page |
| `src/ui/shell.rs` | Message bar buttons |
| `src/app/links.rs`, `src/adapters/links.rs` | Opening the macOS audio setting. `open` accepts only HTTPS addresses, so this is a separate method with fixed addresses. |
| `src/ui/status.rs` | An ID and a scroll position for the Problem list |

## Decisions

| Question | Decision |
|---|---|
| Can the viewer change shortcuts? | No. The page is a list to read. Changing them needs saving, conflict checks and a way to restore, which nobody asked for. |
| How does the app know which window ⌘W is for? | `keyboard::listen` does not say, so keys come through `event::listen_with`, which gives the window. It must keep skipping keys that a text field has used, as `keyboard::listen` does. |
| Does ⌘W need its own way to close a panel? | No. It hides the panel as the header button does, so the workspace and saved place stay right. |
| When do ↑ and ↓ work? | Only in Match setup with no dialog, help message or question open, and no session running. They send the existing `ChooseMatch`, so squads load as with a click. Iced does not say when a drop-down list is open, so they also work then, which does no harm. |
| What do shortcuts do while the quit question is open? | Nothing, as now. This includes ⌘W and ⌘M. |
| Do held arrow keys repeat? | No. Each step fetches squads, so a held key would send many requests to Wikipedia. |
| What moves the panel? | Iced has no smooth scrolling, but it has `Animation` for timing and `window::frames` for redraws. The app sends `scroll_to` for each frame, and listens for frames only during a scroll. |
| Which scrolls glide? | `follow`, **Latest** and a clicked caption. Restoring a place after a panel moves, and opening a window, still jump. |
| What if a caption arrives during a scroll? | The scroll continues from where it is to the new end, without starting over from the old place. |
| What if the viewer scrolls during a scroll? | The viewer wins, and the scroll ends at once. An offset that the app did not send during this scroll marks this. Two rules in `Message::Scrolled` must ignore offsets the app sent itself: a smaller offset stops following, and a panel that follows but is not at its end snaps there. The second would cut every glide short. |
| How does a scroll to the newest caption end? | At an exact offset, not with `snap_to_end`. After `snap_to_end`, Iced holds the panel at its end while the text grows, so the next caption would jump. Iced reports each change of the text's height, and that starts the next scroll. Restoring a place and Reduce Motion still use `snap_to_end`. |
| How is Reduce Motion read? | From `NSWorkspace` through `objc2`, as `displays.rs` reads displays. It is read at the start of each scroll, so no notification is needed. |
| What does **Check again** do after a failed Start? | It asks oMLX for its status. If oMLX answers, the message says “oMLX is running. Press Start.” It does not start a session. |
| Which problem gets which button? | Audio permission denied opens the macOS page for the audio source in use. oMLX not reachable gets **Check again**. A missing transcription model links to Settings → Transcribe. No other problem gets one. |
| How does the Problem list stay in place? | Like Info: keep the distance from the end when the content grows. At 200 lines each new line removes the last, so the height hardly changes. So follow one line near the top instead: measure how far down it is, as `measure.rs` does for captions, and move by the change. This also covers a line that repeats and grows. |

## Order of work

1. Test the toolbar clicks in code, and record the request times of a `--replay` run in the app before anything changes.
2. Measure drawing with 800 captions in three panels and a trial scroll. This decides what may glide before the rest is built.
3. Write the scrolling rules with tests, then connect them and Reduce Motion.
4. Add the shortcut table, window-aware keys, ⌘W, ⌘M, the arrow keys and the page.
5. Add the message bar buttons and keep the Problem list in place.
6. Repeat the `--replay` run, do the live check, and update the docs. The replays in `src/qualify.rs` have no window, so they cannot show what scrolling costs.

## Docs to update when it ships

- [UX GUI](../ux-gui.md): current behavior, the shortcut table, and the line that says shortcuts come later
- [UX information architecture](../ux-information-architecture.md) and [UX terms](../ux-terms.md): the Keyboard Shortcuts page is no longer empty
- [README](../../README.md), if it lists shortcuts by then

## Risks and open points

- Iced draws in software here, and a caption panel builds every caption for each redraw. Redraws froze the window in the [P1-M7 prototype](../research/live-name-hints-for-prototype.md#long-sentences). A long session may be too slow to glide, so step 2 comes first.
- Drawing only the visible captions would help, but it is a larger change to the panels. It needs the owner's approval and is not planned here.
- Provisional text changes with every request. Following should glide only when the text grows taller, or the panel would never rest.
- The double toolbar clicks may come from the click tool and not the app. If the code gives no cause, change nothing. P1-M64 tries them by hand.
- `window::frames` reports the frames of every open window, so a floating panel adds extra ones. Work out positions from the time and never from the number of frames.
- The address of the macOS audio setting is not a documented interface. Claude checks that it opens System Settings, and the owner checks the page in P1-M64. If it is wrong, open Privacy & Security.
- P1-M46 comes first and changes the same UI files. Check this plan against the code again before starting.
