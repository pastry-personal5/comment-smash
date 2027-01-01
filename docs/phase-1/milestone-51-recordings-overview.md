# P1-M51 Recordings

Status: Planned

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

- [ ] The owner approved the plan.
- [ ] A throwaway program shows that `AVAudioPlayer` plays, pauses and seeks without changing the sample rate of the output device.
- [ ] Tests show that timestamps match the audio when Record is turned on during a session, after a quiet start and after missed audio.
- [ ] Tests show that Off then On makes two recordings, and that late corrections and translations reach the right one.
- [ ] Tests show that unsafe and equal match names give safe, separate folders that only this account can read.
- [ ] Tests show that a failed write or a slow disk stops the recording with a reason, while captions carry on.
- [ ] Tests show that keys, Guardian posts, Match info and matchday lineups never reach a recording, and that logs get no folder or match names.
- [ ] Tests show that an M50 database keeps its data when upgraded, and that unlisted folders are added back.
- [ ] Tests show the Recordings screen with missing files and a running recording, and that Delete never reaches outside `data/recordings/`.
- [ ] The toolbar fits at 1200 × 700 with a long match name.
- [ ] On the reference Mac, recordings are complete after Stop, a restart of the session and quitting, and lose at most about 10 seconds after a forced quit.
- [ ] On the reference Mac, playback, seeking, **Show in Finder** and **Delete…** work, and a recording plays with `--replay`.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Limits to know

- Captions are the app's own output, mistakes included. They need correcting by hand before they can score accuracy.
- Once P1-M51 has upgraded the database, a P1-M50 build runs without saving.
