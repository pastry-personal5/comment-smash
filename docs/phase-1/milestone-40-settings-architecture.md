# P1-M40 Architecture

Status: Planned

How choices are stored and reach a session.

[Milestone overview](milestone-40-settings-overview.md)

## Modules

New file names are proposals.

| File | Change |
|---|---|
| `src/app/settings.rs` | All saved choices, with first-launch values |
| `src/adapters/settings_file.rs` | Versioned YAML with nested values, still written in one step |
| `src/app/session.rs`, `src/adapters/rolling.rs` | Take the transcription settings at Start |
| `src/domain/windows.rs` | Window length and interval as inputs |
| `src/app/links.rs`, `src/adapters/links.rs` | The link opener port and its macOS version |
| `src/ui/settings.rs` | The Settings pages, moved out of the shared screen code as they grow |

## Decisions

| Question | Decision |
|---|---|
| How is the file written? | With `serde-saphyr`, which the app already uses for reading. Writing needs its serialize feature. The current code marks its own line format as too small for more settings. |
| What if one value is invalid? | Only that value returns to its first-launch value. An unknown schema version resets the whole file, as designed. |
| Which window length is the default? | The one P1-M39 chooses. Until then it stays at 6 seconds. |
| How do settings reach a session? | As one value passed at Start. The recognizer keeps no settings of its own. |
| How are Finder and links opened? | With the macOS `open` command, so no library is needed. Only fixed addresses and paths from our own code are passed in P1-M40. |
| What happens to averages when the model changes? | Status discards that feature's samples, as [designed](../architecture/status.md#averages). |

## Order of work

1. Extend the settings values and file, with tests.
2. Pass transcription settings through Start.
3. Build the General and Transcribe pages.
4. Save layout, panels and windows.
5. Check on the reference Mac.

## Risks and open points

- Turning on the `serde-saphyr` serialize feature changes a dependency. Confirm it with the owner before this milestone starts.
- P1-M39 must finish before the default window length and its “Recommended” label are final.
- Iced may not report which display a window is on. Check this first, because restoring window places depends on it.
