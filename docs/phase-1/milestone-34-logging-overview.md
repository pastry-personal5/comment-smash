# P1-M34 Logging

Status: Active

Write local traces and logs that help find the cause of a problem after a match, and delete them after about one day. [Architecture](milestone-34-logging-architecture.md)

## Scope

In scope: hourly JSON files, a bounded queue, cleanup, a filter that keeps other libraries out, and records for launch, settings, failed saves and quit.

Out of scope: session and request records, which come with their features from P1-M35. The Debug switch waits for the YAML library in P1-M36, and **Show in Finder** for P1-M40.

## Completion checklist

Checked on 2026-12-31 on the reference Mac.

- [x] `cargo fmt --check`, Clippy with warnings denied, `cargo test` and `cargo build` pass.
- [x] Tests cover cleanup by age and exact name, and leave links and folders alone.
- [x] Tests cover the record format, span closing, the library filter, a full queue, an unwritable folder and a failed save.
- [x] The app writes launch, settings and quit records on the reference Mac.
- [x] A quit that macOS asks for still writes the quit record. Checked with the same request the Dock sends. ⌘Q and logging out were not tried by hand.

The work is complete. The status stays Active until the owner reviews it.
