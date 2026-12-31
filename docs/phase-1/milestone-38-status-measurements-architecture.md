# P1-M38 Architecture

Status: Active

How measurements reach the Status screen, and what differs from the [design](../architecture/status.md).

[Milestone overview](milestone-38-status-measurements-overview.md)

## Decisions

| Question | Decision |
|---|---|
| How do reports arrive? | The recognizer puts them in a bounded queue, which never waits. The UI takes them in once a second during a session or while Status is open, and at each caption update. No separate status snapshots are needed, because only the UI reads them. |
| Where are the rules? | In `src/domain/status.rs`. `src/app/status.rs` holds the queue and the port for oMLX's state. |
| Repeated problems | Two in a row of the same kind share a line, and their durations add up. |
| Memory | Shown in units of 1,000,000,000 bytes. oMLX's own page uses 1,073,741,824, so its number is smaller. |
