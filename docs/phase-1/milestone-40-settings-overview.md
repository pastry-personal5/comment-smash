# P1-M40 Settings

Status: Active

Let the viewer change the transcription settings and appearance, and keep choices between launches. [Architecture](milestone-40-settings-architecture.md)

Design: [Settings](../ux-gui.md#settings) · [Saved settings](../architecture/rosters-and-storage.md#saved-settings)

## Scope

In scope: the General and Transcribe pages, **Restore**, the oMLX host, port and API key, a connection test with a short-lived message, and saving the audio source, appearance, caption size, Show times, layout, panel places and window places.

Out of scope: remote hosts, HTTPS, several saved servers, showing a saved key, the Name checking page (P1-M45), the Translate page (P1-M46), shortcuts (P1-M48), and saving choices for features that do not exist yet.

## Completion checklist

- [x] Every choice in scope returns after a relaunch. Tests cover saving and loading, and a check in the app covers windows and layout.
- [x] The settings file from P1-M33 still loads and keeps its choice. A missing or unreadable file gives the first-launch values.
- [x] A test shows that a session uses the model, window length and interval chosen before Start.
- [x] The Transcribe page is disabled during a session and says why.
- [x] A saved model that oMLX no longer lists is marked as missing and is not replaced.
- [x] A floating panel whose display is gone opens on the main display.
- [x] Tests show that only this Mac's two loopback addresses and real ports are accepted, that the key file is private, and that the key stays out of `settings.yaml` and debug output.
- [x] Tests show that a key typed in the app wins over the config key, and that removing it goes back to the config key.
- [x] **Save and test** shows “Testing…” and then the result, each failure has its own message, and an older test cannot change or close a newer message.
- [ ] A new port and key work without reopening the app, and return after a relaunch.
- [x] Quick changes are saved in order, and quitting right after a change keeps it.
- [x] Match macOS, Light and Dark work in every window.
- [ ] **Check again** updates the oMLX status, and **Show in Finder** opens the log folder.
- [x] A session with a 12-second window and one with a 2-second interval give captions from real Cohere.
- [x] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

Checked on 2026-12-31 on the reference Mac with a temporary home folder and the recorded Hull City–Liverpool match: saved layout, panels and window places, a panel saved off screen, light and dark, a missing model, a refused key, removing a key, oMLX not running at `::1`, and sessions with 1- and 2-second intervals.

On 2026-12-31 the owner deferred the open items to P1-M64, so this milestone stays Active until then. They are typing a new port and key, **Show in Finder**, and the owner's review.
