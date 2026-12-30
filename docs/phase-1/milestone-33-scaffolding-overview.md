# P1-M33 Scaffolding

Status: Active

Build the first version of the main app: the window, panels, Status screen, More dialog and help buttons, all on sample content. [Architecture](milestone-33-scaffolding-architecture.md)

## Scope

In scope: the full sidebar, the toolbar, six layouts, moving and floating panels, caption panels, Info, both Status pages, the More dialog, help buttons and shortcuts.

Out of scope: audio, web and oMLX connections, Match setup, the Settings pages, saved choices and window positions, logging, working links and the Guardian logo.

## Completion checklist

Checked on the reference Mac on 2026-12-31 unless noted.

- [x] The owner approved the plan, the 1500 × 900 minimum size and the `iced` and `image` dependencies.
- [x] `cargo fmt --check`, Clippy with warnings denied, `cargo test` and `cargo build` pass at the repository root.
- [x] Panel placement rules have tests: show, hide, float, dock, swap, next cell, grid growth and layouts that are too small.
- [x] Dragging a header swaps two panels, with the whole cell outlined and labeled. Esc cancels a drag in a test only.
- [x] A floating panel opens, docks, hides when closed and reopens in the same place.
- [x] Caption panels show times, provisional and unconfirmed text, gaps, changed names and missing translations. They follow new captions, stop when scrolled up, and highlight and scroll to a clicked caption in every panel.
- [x] Info works at full width, below 420 points and in 3 rows.
- [x] Both Status pages, the More dialog, a help message, and the light and dark looks match the [design](../ux-gui.md).
- [x] ⌘R, ⌘4 and Esc work in the running app. The other shortcuts share their handler. Caption size has a test.
- [x] Closing the main window during a session asks first.
- [ ] The main window stops shrinking at 1500 × 900. The size is set, but the check could not resize the window.
- [ ] The owner reviewed the running app, including a drag by hand, Esc during a drag, and ⌘1 to ⌘3, ⌘+, ⌘− and ⌘,.

## Handoff

- **Session work** replaces the sample session in `src/ui/sample.rs` with snapshots from the coordinator, and adds the Starting, Finishing and Interrupted states and the message bar.
- **Status** needs the [status service](../architecture/status.md). Until then its problem counts cover the whole run, not 15 minutes, and a new problem can move the list being read.
- ⌘Q uses the macOS menu that Iced's window library adds. Check whether it skips the “Stop and quit” question before sessions hold real captions.
- Scrolling always jumps. Smooth scrolling, and the Reduce Motion setting that turns it off, are not built.
- Reopening a floating panel on the main display when its own display is gone is not built.
