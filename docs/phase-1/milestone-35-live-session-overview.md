# P1-M35 Live Session

Status: Active

Run a real session behind the English panel: states, caption assembly and snapshots, driven by a recording. [Architecture](milestone-35-live-session-architecture.md)

## Scope

In scope: audio positions, caption assembly, the session coordinator with its ports, WAV replay, and the English panel, toolbar and message bar on real snapshots. Corrected English, Korean and Info keep sample content with a “Sample” label.

Out of scope: buttons in the message bar, and name checking and translation work.

## Completion checklist

Checked on 2026-12-31.

- [x] Tests cover agreement, repeated words, words that leave the window, silence, gaps and long sentences.
- [x] Tests cover Stop, Stop during startup, startup failures, a lost source, a replay's end, the finishing deadline and restart.
- [x] A snapshot from an earlier session is ignored.
- [x] The running app shows confirmed, provisional and unconfirmed captions from a replayed recording.
- [x] The formatting, Clippy, test and build gate passes.
- [ ] The owner reviewed the result.
