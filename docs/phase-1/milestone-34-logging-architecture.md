# P1-M34 Architecture

Status: Active

How logging starts, what it leaves out, and how the last records reach the disk. The rules are in [Traces and logs](../architecture/logging.md).

[Milestone overview](milestone-34-logging-overview.md)

## Modules

`src/adapters/logging.rs` holds everything: opening the files, the queue, the filter and the cleanup. `main` calls `start` first and `finish` last. Other layers use only the `tracing` macros.

## Decisions

| Question | Decision |
|---|---|
| How are the last records saved when macOS ends the app? | With ⌘Q, the Dock or logging out, macOS can end the app before `main` returns. `main` passes `finish` to the UI, and `quit.rs` calls it just before it lets macOS quit. A second call does nothing. |
| What about messages from other libraries? | They are left out by module name, because they can hold addresses or other text the [log rules](../architecture/logging.md#logs) forbid. |
| How is a failure logged? | By its kind only, never its text. |
| How does a span reach the file? | One line when it closes, with its duration and fields. Records inside a span repeat its fields. Each request span must carry the session ID itself, because its line does not include spans around it that are not open at that moment. |
| Queue size | 8,192 records. New records are dropped when it is full, and the count is written at quit. |
| Who deletes old files? | A small thread at launch and every hour, by the time each file was last written. |
