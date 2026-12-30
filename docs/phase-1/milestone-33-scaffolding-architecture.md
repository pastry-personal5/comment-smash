# P1-M33 Architecture

Status: Done

How the first version of the app is arranged, and where it departs from earlier findings about Iced. The design is in [UX GUI](../ux-gui.md).

[Milestone overview](milestone-33-scaffolding-overview.md)

## Modules

One package at the repository root. `src/app/settings.rs` holds the saved settings and their port, and `src/adapters/settings_file.rs` keeps them in a file. `domain` comes with its first code. [Layers](../software-architecture.md#layers)

| File in `src/ui/` | Holds |
|---|---|
| `mod.rs` | State, messages, updates, windows and shortcuts |
| `workspace.rs` | Where each panel is, as plain rules without Iced widgets |
| `measure.rs` | Finding a widget's place on screen |
| `problems.rs` | Problem counts and list |
| `quit.rs` | Holding back a quit that macOS asks for |
| `sample.rs` | All made-up content |
| `shell.rs`, `panels.rs`, `info.rs`, `status.rs`, `style.rs` | Views and colors |

## Decisions

| Question | Decision |
|---|---|
| `pane_grid` or our own grid? | Our own. [P1-M23](milestone-23-refine-ux-architecture.md#iced-findings) found that `pane_grid` cannot cancel a drag or outline a whole cell. Rows and columns of equal cells need little code. |
| Placing help messages, and scrolling to a caption | One small Iced `Operation` reads widget positions. It needs Iced's `advanced` feature, which adds no crate. |
| Tracking a drag | Listen for the pointer all the time, and report moves only while the button is down. Listening only during a drag can miss a quick release. |
| Asking before ⌘Q | Iced has no event for it. The app adds `applicationShouldTerminate:` to the window library's application delegate, so the menu, the Dock and logging out are all covered. It uses `objc2`, at the version Iced already includes, and a few lines of `unsafe`. Recheck it when Iced is updated. |
| Icons | `image-without-codecs` with the `image` crate's PNG decoder alone |
| Font | Helvetica Neue by name, because Iced's generic sans-serif falls back to a monospaced font for bold |
| Korean line breaks | Word joiners between the letters of a word, because Unicode allows a break between any two syllables |
| Debug builds | Dependencies are optimized. Without this, drawing kept one CPU core about 97% busy with a dialog open. With it, a session used about 3 to 5%. |
