# P1-M40 Architecture

Status: Active

How choices are stored and reach a session.

[Milestone overview](milestone-40-settings-overview.md)

## Modules

| File | Change |
|---|---|
| `src/app/settings.rs` | All saved choices with first-launch values and their valid ranges, and the saver that writes them in order |
| `src/app/connection.rs` | Which address and key are in use, and the key store port |
| `src/adapters/settings_file.rs` | `settings.yaml` with nested values, and the key file |
| `src/adapters/omlx.rs` | An address and key that can change between requests, and a list of transcription models |
| `src/app/session.rs`, `src/adapters/rolling.rs` | Take the transcription settings at Start |
| `src/app/links.rs`, `src/adapters/links.rs` | The link opener port and its macOS version |
| `src/ui/settings.rs` | The Settings pages, moved out of the shared screen code, and the short-lived message |
| `src/ui/displays.rs` | Where the displays are, to bring back windows that cannot be reached |

## Decisions

| Question | Decision |
|---|---|
| How is the file written? | With `serde-saphyr`, which the app already uses for reading. Writing needs its `serialize` feature, which the owner approved on 2026-12-31. The settings types in `app` and `domain` derive `serde` traits, which saves a second copy of each type in the adapter. |
| What about the file from P1-M33? | It stays schema version 1. New values are additions, so older files still load. |
| What if one value is invalid? | Only that value returns to its first-launch value. An unknown schema version resets the whole file, as designed. |
| When are settings saved? | Half a second after a change, so moving a window is one write. One write runs at a time and takes the newest settings. Quitting writes what is still waiting. |
| Where is the oMLX key saved? | In `omlx-key` beside `settings.yaml`, readable only by this account. The owner chose this over the macOS Keychain, which needs a library and may ask again after each rebuild. The app never edits `config/global_config.yaml`. Its key is used when none is saved in the app. |
| Which hosts are allowed? | `127.0.0.1` and `::1` from a list. `localhost` is left out, because its name can be made to point elsewhere. |
| How is the connection tested? | With `GET /v1/models`, which needs the key and sends no audio. Its answer also fills the model list. Models that oMLX labels as something other than `audio_stt` are left out. |
| What happens to answers from an old address? | Each change and test has a number, and answers with an older number are ignored. The address and key change together, so a key never goes to an address it was not meant for. |
| Which window length is the default? | 12 seconds, [chosen in P1-M39](milestone-39-english-caption-qualification-overview.md#results). |
| How do settings reach a session? | As one value passed to both the check and the start of recognition. The recognizer keeps no settings of its own. |
| How are Finder and links opened? | With the macOS `open` command, so no library is needed. Only fixed addresses and paths from our own code are passed in P1-M40. |
| How are lost displays found? | Iced gives only a display's size, so `objc2` reads the display places from AppKit. A window whose title bar cannot be reached opens in the middle of the main display. |
| What happens to averages when the model changes? | Status discards that feature's samples, as [designed](../architecture/status.md#averages). |

## Order of work

1. Extend the settings values and file, with tests.
2. Let the oMLX address and key change, and pass transcription settings through Start.
3. Build the General and Transcribe pages and the test message.
4. Save layout, panels and windows.
5. Check on the reference Mac.
