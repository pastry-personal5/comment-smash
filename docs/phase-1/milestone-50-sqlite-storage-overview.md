# P1-M50 SQLite Storage

Status: Done

Keep settings, auto-correction entries and fetched squads in one SQLite database instead of YAML files, so that storage is safer, tidier and ready for later changes. [Architecture](milestone-50-sqlite-storage-architecture.md)

Design: [Persistent storage](../architecture/rosters-and-storage.md#persistent-storage) · [Damaged data](../ux-gui.md#damaged-data)

## Scope

In scope:

- One database for the settings, the auto-correction entries and the fetched squads
- A single import of the earlier YAML files, which are then deleted
- Setting a damaged file aside, and a dialog that says so

Out of scope: a migration library, saving captions, new settings, and restoring a damaged database in the app.

## Decisions

The owner decided these on 2027-01-01.

- The oMLX and Highlightly keys stay in their own private files.
- The YAML files are deleted after their import. An older build then starts with the first-launch settings and no entries.
- A damaged database is renamed and a new one is started. A dialog tells the viewer.
- `rusqlite` is a new dependency.

## Completion checklist

- [x] The owner approved the plan and the dependency.
- [x] Tests show that settings, entries and squads load again after saving, that one bad setting resets only itself, and that a failed save keeps the earlier data.
- [x] Tests show that only this account can read the database.
- [x] Tests show that earlier files are imported once, and deleted only after their data reads back the same.
- [x] Tests show that damaged files are renamed and never deleted, and that a locked or newer database stays untouched.
- [x] A test shows that the dialog opens over Match setup, and that **Done** returns there.
- [x] On the reference Mac, the owner's own files are imported and deleted, and the data is still there after another launch.
- [x] On the reference Mac, a damaged database shows the dialog.
- [x] `make check` passes, and affected docs are updated.
- [x] The owner accepted the result on 2027-01-01.

## Results

On 2027-01-01, on the reference Mac:

- `make check` passed with 313 tests. `cargo test` then passed 15 more times in a row.
- The owner's settings, one Liverpool entry and nine squads were imported, and the 11 files were deleted. All of it was still in the database after a second launch.
- With a scrambled copy in another home folder, the database was renamed and the dialog opened over Match setup.
- The new tests changed the timing of the Guardian log test, which then failed in 7 of 8 runs. `tracing` lets a test without a logger turn a log call off for all tests while only one logger exists. The test now keeps a second one.
