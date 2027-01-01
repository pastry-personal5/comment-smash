# P1-M50 Architecture

Status: Active

How the stores share one SQLite database, and how earlier files move into it.

[Milestone overview](milestone-50-sqlite-storage-overview.md)

## Modules

| File | Change |
|---|---|
| `src/adapters/database.rs` | New. One connection that implements `SettingsStore`, `CorrectionStore` and `RosterStore`, with the tables, upgrades, import and setting aside |
| `src/adapters/settings_file.rs` | Turns settings into rows and back, and reads `settings.yaml`. Still keeps the key files |
| `src/adapters/correction_file.rs`, `roster_files.rs` | Read the earlier files. Only tests and the qualification still write squads as YAML |
| `src/app/storage.rs` | New. What was lost, for the dialog |
| `src/ui/set_aside.rs` | New. The dialog |
| `src/app/links.rs`, `src/adapters/links.rs` | Show the folder in Finder |
| `src/main.rs` | Opens the database before the window |

The store traits do not change, so neither do their callers.

## Tables

| Table | Columns |
|---|---|
| `settings` | `path` and `value`, which is JSON. One row for each setting |
| `corrections` | `team`, `list`, `position`, `heard`, `written` |
| `rosters` | `club_id` and `roster`, which is JSON |
| `imports` | `file`, the name of an earlier file already imported |

## Decisions

| Question | Decision |
|---|---|
| Which library? | `rusqlite`, under MIT. Without its `bundled` feature it links the SQLite of macOS, so no C code is compiled. |
| How does the schema change later? | Add a step to `UPGRADES` in `database.rs`. `PRAGMA user_version` counts the steps a database has had. All missing steps run in one transaction. |
| Why are squads JSON? | The app always reads and replaces a squad as a whole. |
| When is an earlier file deleted? | After its data is committed and reads back the same. |
| Why the `imports` table? | If a file cannot be deleted, it must not replace newer data at the next launch. |
| What if an import fails? | Nothing is deleted. The app saves nothing in this run, because newer data would be replaced by the next import. |
| What counts as damaged? | SQLite says that the file is corrupt or not a database, or its integrity check at launch fails. A journal beside it is renamed too, because SQLite would apply it to the new database. |
| What about a damaged YAML file? | Settings and entries are renamed in the same way. A squad is deleted, because it is fetched again. |
| What if the database is locked, not permitted or newer? | It is not damaged, so it stays as it is. The app runs without saving, and entries cannot change. |
