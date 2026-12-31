# P1-M36 Rolling Transcription

Status: Active

Turn audio into text with Cohere through local oMLX, using overlapping windows. [Architecture](milestone-36-rolling-transcription-architecture.md)

## Scope

In scope: the local config file, the oMLX client, window scheduling, failure rules and request logs.

Out of scope: a choice of model, window length or interval, which come in P1-M40.

## Completion checklist

Checked on 2026-12-31 on the reference Mac.

- [x] Scheduling tests cover growing and replaced windows, missed audio, gaps and the last window.
- [x] Tests against a local stub cover the request, long and broken replies, a refused key, a missing model, an unreachable service, a timeout and cancellation.
- [x] A 75-second passage of EPL-0001 gave captions from real Cohere at normal speed. New words appeared about 1 to 2 seconds after they were spoken, by eye.
- [x] Requests took about 0.1 to 0.2 seconds, and none waited.
- [x] The logs of that run hold no caption text.
- [x] The formatting, Clippy, test and build gate passes.
- [ ] The owner reviewed the result.
