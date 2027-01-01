# P1-M51 Architecture

Status: Planned

How a session is recorded without slowing its captions, what the files hold, and how recordings are listed and played.

[Milestone overview](milestone-51-recordings-overview.md)

## Modules

File names for new modules are proposals.

| File | Change |
|---|---|
| `src/domain/recording.rs` | New. Which captions belong to a recording, their times, and safe folder names |
| `src/app/session.rs` | Passes audio, captions and newer snapshots to the recorder while Record is on |
| `src/app/recordings.rs` | New. Traits for the recorder, the index, playback and the Trash, and the state of the list |
| `src/app/settings.rs`, `src/adapters/settings_file.rs` | Save the Record switch |
| `src/adapters/recorder.rs` | New. Writes the folder on its own thread, and reads it back |
| `src/adapters/pcm.rs` | Shares its WAV header with the recorder |
| `src/adapters/database.rs` | The `recordings` table, as a second step in `UPGRADES` |
| `src/adapters/player.rs` | New. Plays the WAV file |
| `src/adapters/links.rs` | Shows a recording in Finder, and moves it to the Trash |
| `src/ui/recordings.rs` | New. The screen and its cards |
| `src/ui/shell.rs`, `setup.rs`, `shortcuts.rs`, `mod.rs` | The switch, the sidebar item, ⌘3 and the messages |
| `src/main.rs` | Connects the parts, and finishes the files before quitting |
| `.gitignore` | Ignores `data/recordings/` |

## Files

```text
data/recordings/2027-01-01-2005-hull-city-vs-liverpool/
  audio.wav
  captions.yaml
  metadata.yaml
```

`data/` is in the project folder, found like the local config. Without a match, the name ends in `no-match`. If a name is taken, `-2` is added, then `-3`.

| File | Holds |
|---|---|
| `audio.wav` | 16 kHz mono PCM16. Jumps in the sample position are filled with silence. |
| `captions.yaml` | For each caption: start in ms, English, corrected English, Korean, whether it was confirmed, missing audio before it in ms, and the results of its name check and translation |
| `metadata.yaml` | Format version, start and time zone, length, match, audio source or replay, app version, models and their settings, the full squads with their Wikipedia source, and the auto-correction entries |

Never save keys, Guardian posts or Match info.

## Decisions

| Question | Decision |
|---|---|
| Where is time zero? | At the first audio after On. System audio sends nothing until something plays, and its first position then counts the wait. No audio means no folder. |
| Which captions belong to a recording? | Those that start between On and Off. A sentence already being spoken at On is left out. Starts are approximate, and the app knows no end times. |
| Who records? | The session coordinator passes its audio and captions on, so both share one sample clock. A second capture would drift, and saving only at Stop would lose the match in a crash. |
| What if the disk is slow or full? | The recorder writes on its own thread behind a bounded queue. A full queue or a failed write stops the recording. The session never waits for it. |
| When is a recording finished? | Its audio ends at Off. Its captions are updated until the session ends, because corrections and translations can come late. So two recordings of one session can be open at once. |
| What does a crash lose? | The WAV header and captions are saved every 10 seconds. Captions are replaced through a temporary file. Quitting saves what is there, without the unfinished last sentence. |
| Which squads are saved? | The full ones from Wikipedia or the match sheet, also with Name checking off if they were loaded. Never the matchday lineup, because it comes from Highlightly. Entries are saved apart, so the squads keep their own Korean names. |
| Why save the results of checks? | “Nothing to correct” and “could not be checked” look the same in the text alone. |
| How are folder names made safe? | Club names can come from the web or a match sheet. Only plain lowercase letters, digits and hyphens are kept, up to a fixed length. Folders and files can be read only by this account. |
| What is in the index? | The folder name, start, match and length. Sizes and missing files are read from disk when the screen opens. Folders not in the index are added from their `metadata.yaml`. |
| How is a folder deleted? | With `/usr/bin/trash`, only for a folder directly inside `data/recordings/` that is not being recorded. |
| What plays the audio? | `AVAudioPlayer` of macOS, through `objc2`, which the app already uses. It can pause, seek and convert the sample rate. `cpal` tries to switch the output device to the file's 16 kHz, which could disturb a TV, and cannot seek. |
| New dependencies? | None. |

## Sequence

1. Try `AVAudioPlayer` in a throwaway program. If it fails, ask the owner before choosing another way.
2. Build the recorder, the files and the index with their tests.
3. Add the Record switch in both places, and check the toolbar at 1200 × 700.
4. Build the Recordings screen, then the player.
5. Update the affected docs with the code they describe:
   - `AGENTS.md`: the sidebar in the interaction model, and storage
   - `product-spec.md`: saving and browsing sessions is out of scope there, and captions stay in memory only
   - `rosters-and-storage.md` and `audio-and-session.md`: both keep audio and captions in memory only
   - the three UX documents, `software-architecture.md` and `README.md`
6. Run `make check`, then the live check on the reference Mac.
