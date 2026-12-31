# P1-M40 Settings

Status: Planned

Let the viewer change the transcription settings and appearance, and keep choices between launches. [Architecture](milestone-40-settings-architecture.md)

Design: [Settings](../ux-gui.md#settings) · [Saved settings](../architecture/rosters-and-storage.md#saved-settings)

## Scope

In scope: the General and Transcribe pages, **Restore**, and saving the audio source, appearance, caption size, Show times, layout, panel places and window places.

Out of scope: the Name checking page (P1-M45), the Translate page (P1-M46), shortcuts (P1-M48), and saving choices for features that do not exist yet.

## Completion checklist

- [ ] Every choice in scope returns after a relaunch. Tests cover saving and loading, and a check in the app covers windows and layout.
- [ ] The settings file from P1-M33 still loads and keeps its choice. A missing or unreadable file gives the first-launch values.
- [ ] A test shows that a session uses the model, window length and interval chosen before Start.
- [ ] The Transcribe page is disabled during a session and says why.
- [ ] A saved model that oMLX no longer lists is marked as missing and is not replaced.
- [ ] A floating panel whose display is gone opens on the main display.
- [ ] Match macOS, Light and Dark work in every window.
- [ ] **Check again** updates the oMLX status, and **Show in Finder** opens the log folder.
- [ ] A session with a 12-second window and one with a 2-second interval give captions from real Cohere.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.
