# P1-M51 Recordings

Status: Active

Save a session's audio, captions and translations when the viewer turns **Record** on, and browse them in a new **Recordings** screen. The recordings are for later work on transcription and translation accuracy. [Architecture](milestone-51-recordings-architecture.md)

## Scope

In scope:

- A **Record** switch in the toolbar and in Match setup → Session settings
- One folder for each recording in `data/recordings/`, with the audio, the captions and a metadata file
- An index of the recordings in the app's database
- A **Recordings** screen to list, play, show in Finder and delete recordings

Out of scope: editing captions into a reference text, search, export, automatic deletion, raw model readings, and running models again on a recording in the app.

## Decisions

The owner decided these on 2027-01-01.

- Record can be switched at any time. Each On makes a new recording, and its timestamps count from its own start.
- The app remembers the switch, which is off at first launch.
- The audio is what the model hears: 16 kHz mono WAV, about 115 MB an hour.
- The models, settings, squads and auto-correction entries are saved too.
- Captions and metadata are YAML. Folder names begin with the date, in kebab-case.
- Recordings comes last in the sidebar and opens with ⌘3. ⌘1 and ⌘2 do not change.
- Captions are shown while listening, with a column for each language, so that Korean and English stay apart.
- Delete asks first, then moves the folder to the Trash.
- A recording whose files were removed outside the app stays in the list as **Missing**.
- A folder that is not in the index is added back.

## User tasks

| Task | What the viewer sees |
|---|---|
| Record a session | The Record switch. Before Start it arms recording. While recording, the toolbar shows it. |
| Find a recording | The **Recordings** card: date, match, length and size, and the size of all recordings. When empty, it says how to record. |
| Listen to it | The **Player** card: play, pause and a position slider. |
| Find a mistake | The **Captions** card: a column for each language the session produced. The row being spoken is highlighted and kept in view. A click on a row jumps to it. |
| Manage it | The **Details** card: the models, **Show in Finder** and **Delete…** |

- A running recording is listed as **Recording**. It cannot be played or deleted.
- Play is disabled during a session, because the app would caption the playback. Start stops playback, and leaving the screen pauses it.
- If only the audio is missing, the captions can still be read. **Delete…** on a Missing recording only removes it from the list.
- If recording fails, the message bar says why and captions carry on.

## Completion checklist

- [x] The owner approved the plan.
- [x] A throwaway program shows that `AVAudioPlayer` plays, pauses and seeks without changing the sample rate of the output device.
- [x] Tests show that timestamps match the audio when Record is turned on during a session, after a quiet start and after missed audio.
- [x] Tests show that Off then On makes two recordings, and that late corrections and translations reach the right one.
- [x] Tests show that unsafe and equal match names give safe, separate folders that only this account can read.
- [x] Tests show that a failed write or a slow disk stops the recording with a reason, while captions carry on.
- [x] Tests show that keys, Guardian posts, Match info and matchday lineups never reach a recording, and that logs get no folder or match names.
- [x] Tests show that an M50 database keeps its data when upgraded, and that unlisted folders are added back.
- [x] Tests show the Recordings screen with missing files and a running recording, and that Delete never reaches outside `data/recordings/`.
- [x] The toolbar fits at 1200 × 700 with a long match name.
- [x] On the reference Mac, recordings are complete after Stop, a restart of the session and quitting, and lose at most about 10 seconds after a forced quit.
- [x] On the reference Mac, playback, seeking, **Show in Finder** and **Delete…** work, and a recording plays with `--replay`.
- [x] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Results

On 2027-01-01, on the reference Mac:

- `make check` passed with 338 tests. `cargo test` then passed 5 more times in a row.
- `AVAudioPlayer` played, paused and moved in a 16 kHz file while the output device stayed at 48 kHz.
- The live checks used `--replay`, a copy of the owner's database in another home folder, and local oMLX. The copy was upgraded and kept its data. System audio and the microphone were not recorded live.
- Stop, Record off and on, a restart and quitting each left complete files. A forced quit after 18.8 seconds of audio kept all of it in the file, with the header and captions saved up to 10.2 seconds. The Recordings screen then listed 0:18.
- A recording was captioned again with `--replay`. Play, Pause, a click on a row, **Show in Finder** and **Delete…** worked, and the deleted folder was in the Trash.
- At 1200 × 700, “Leeds United – Everton” was cut off and every button after it stayed visible.
- The logs held no folder name, and the recorder's own lines no match.
- With 3,000 captions, the screen took 0.15 seconds to open and 12 ms to update in a debug build.
- Two faults were found and fixed: the Record switch moved when its red dot appeared, and the question before quitting had no background, which is older than P1-M51.

## Limits to know

- Captions are the app's own output, mistakes included. They need correcting by hand before they can score accuracy.
- Once P1-M51 has upgraded the database, a P1-M50 build runs without saving.
