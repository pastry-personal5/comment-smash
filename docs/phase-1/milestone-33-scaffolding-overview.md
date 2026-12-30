# P1-M33 Scaffolding

Status: Done

Build the first version of the main app: the window, panels, Status screen, More dialog and help buttons, all on sample content. [Architecture](milestone-33-scaffolding-architecture.md)

## Scope

In scope: the full sidebar, the toolbar, six layouts, moving and floating panels, caption panels, Info, both Status pages, the More dialog, help buttons, shortcuts, and the question before quitting with its saved choice.

Out of scope: audio, web and oMLX connections, Match setup, the other settings and saved choices, window positions, logging, working links and the Guardian logo.

## Completion checklist

Checked on the reference Mac on 2026-12-31 unless noted.

- [x] The owner approved the plan and the `iced` and `image` dependencies.
- [x] `cargo fmt --check`, Clippy with warnings denied, `cargo test` and `cargo build` pass at the repository root.
- [x] Panel placement rules have tests: show, hide, float, dock, swap, next cell, grid growth and layouts that are too small.
- [x] Dragging a header swaps two panels, with the whole cell outlined and labeled. The owner confirmed dragging and Esc by hand.
- [x] A floating panel opens, docks, hides when closed and reopens in the same place.
- [x] Caption panels show times, provisional and unconfirmed text, gaps, changed names and missing translations. They follow new captions, stop when scrolled up, and highlight and scroll to a clicked caption in every panel.
- [x] Info works at full width, below 420 points and in 3 rows.
- [x] Both Status pages, the More dialog, a help message, and the light and dark looks match the [design](../ux-gui.md).
- [x] ⌘R and Esc work in the running app. The other shortcuts share their handler. Screens, panels and caption size have tests.
- [x] Closing the main window or choosing Quit in the menu during a session asks first. Quit without a session does not ask.
- [x] **Quit without asking next time** is saved, holds after a relaunch, and shows as off in Settings.
- [x] Everything in the toolbar fits at 1200 × 700.
- [x] The owner resized the main window by hand and accepted 1200 × 700 as the minimum.
- [x] The owner chose the shortcuts for screens, panels and Settings.
- [x] The owner reviewed the running app and marked the milestone done.

## Handoff

- **Session work** replaces the sample session in `src/ui/sample.rs` with snapshots from the coordinator, and adds the Starting, Finishing and Interrupted states and the message bar.
- **Status** needs the [status service](../architecture/status.md). Until then its problem counts cover the whole run, not 15 minutes, and a new problem can move the list being read.
- **Saved settings** has one value and no YAML library. Choose a library, with the owner's approval, when more is saved. A failed save goes to standard error until [logging](../architecture/logging.md) exists.
- In automated checks at 1200 × 700, some toolbar clicks registered twice, so a panel appeared and then vanished. The same clicks registered once at 1500 × 900. The cause is unknown: the click tool or the app. Check it by hand.
- ⌘1, ⌘2, ⌘+, ⌘− and ⌘, were not all confirmed by hand. The final shortcuts will be defined later, for the empty Keyboard Shortcuts page.
- The Dock's Quit and logging out use the same macOS call as the menu, but were not tried.
- Scrolling always jumps. Smooth scrolling, and the Reduce Motion setting that turns it off, are not built.
- Reopening a floating panel on the main display when its own display is gone is not built.
