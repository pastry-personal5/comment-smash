# P1-M38 Status Measurements

Status: Active

Replace the made-up numbers on the Status screen with measurements. [Architecture](milestone-38-status-measurements-architecture.md)

## Scope

In scope: transcription response times and speed, problems with a 15-minute window, and oMLX's state.

Out of scope: name checking, translation and web requests, which show “Off” or “–” until their features exist.

## Completion checklist

Checked on 2026-12-31 on the reference Mac.

- [x] Tests cover averages, periods without samples, merged problems, the limit of 200 lines and Clear.
- [x] A full queue drops reports without waiting.
- [x] Tests against a stub cover oMLX's state and a failed answer. Failed requests are counted.
- [x] During a replay, Overall showed real times and speed, and oMLX as ready with its version and memory.
- [x] The formatting, Clippy, test and build gate passes.
- [ ] The owner reviewed the result.

oMLX was not stopped during a session. Its state is read separately from captions, but that was not tried live.
