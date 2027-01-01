# Software architecture

Status: Active

This is the production design for Comment Smash ahead of implementation. The planned Rust app captures audio on macOS, submits overlapping audio windows directly to local oMLX, and displays confirmed captions alongside a provisional caption. An optional Info panel shows match information from the web. Rolling Cohere is the first path to implement and qualify.

[Product specification](product-spec.md) · [UX terms](ux-terms.md)

## Layers

The app is one Cargo package with four layers. Source dependencies point inward, so a change to a device, service, file format or screen stays at the edge.

```mermaid
flowchart LR
    Main["main: wiring"] --> UI["ui"]
    Main --> Adapters["adapters"]
    UI --> App["app"]
    Adapters --> App
    App --> Domain["domain"]
    UI --> Domain
    Adapters --> Domain
```

| Layer | Holds | Must not depend on |
|---|---|---|
| `domain` | Caption assembly, session states, roster rules, match info rules, sample intervals and the values passed between components. Plain synchronous code with no I/O. | Any other layer, Tokio, Iced, HTTP, files, device APIs or the system clock |
| `app` | Session coordinator, name checking, Korean translation, roster library, match info service, match list, status service and the ports they call. | `adapters`, `ui`, or the libraries those layers wrap |
| `adapters` | Audio capture, replay, oMLX, Wikipedia, Highlightly, the Guardian, link opening, match-sheet files, the database, recordings and their playback, configuration and log output. | `ui` |
| `ui` | Iced windows, user intents and the wording of states and errors. | `adapters` |

`main` is the only place that chooses concrete adapters and passes them in.

## Data flow

```mermaid
flowchart LR
    Source["Audio source"] -->|Frames and gaps| Session["Session coordinator"]
    Session -->|Frames, gaps and finish| Recognition["Recognizer"]
    Recognition -->|Results, coverage and failures| Session
    Session -->|Ordered results and boundaries| Captions["Caption assembly"]
    Captions -->|Caption state| Session
    Session -->|Session snapshots| UI["Iced presentation"]
    UI -->|Start and Stop| Session
    Session -->|Confirmed caption spans| Names["Optional name checking"]
    Names -->|Name check results| Session
    Session -->|Selected English text| Translation["Optional Korean translation"]
    Translation -->|Korean captions| Session
    UI -->|Clubs or match-sheet file| Rosters["Roster library"]
    Rosters -->|Match roster or failure| UI
    Rosters <-->|Club rosters| Store["Roster store"]
    Rosters <-->|Club pages| Wikipedia["Wikipedia"]
    Highlightly["Highlightly"] -->|Match observations| Info["Match info service"]
    Guardian["Guardian"] -->|Live posts| Info
    Highlightly -->|Day's matches| List["Match list"]
    List -->|Matches without scores| UI
    UI -->|Switch, clubs and delay| Info
    Info -->|Match info snapshots| UI
    Info -->|Usable lineup| Rosters
    Rosters -->|Roster revision| Session
```

The UI passes the chosen match roster to the coordinator with Start. During a session, the roster library can send a newer revision of that roster when a [lineup arrives](architecture/rosters-and-storage.md#matchday-lineup). `ui` holds these parts and passes the values between them, so the match info service, roster library and coordinator do not depend on one another. Every component also emits [traces and logs](architecture/logging.md).

## Module boundaries

| Component | Layer | Responsibility |
|---|---|---|
| Audio capture and replay | `adapters` | Supply timestamped mono PCM16 frames and explicit gaps. A saved-file replay uses the same frame contract as capture. [Audio and session lifecycle](architecture/audio-and-session.md#audio-frame-contract) |
| Session coordinator | `app` | Own the session ID, state changes, cancellation, deadlines and terminal outcome. Route values between components and publish snapshots. Allow one active session. [Session lifecycle](architecture/audio-and-session.md#session-lifecycle) |
| Recognizer | `adapters` | Turn frames into interval-tagged results or typed failures. The rolling recognizer owns its audio history, window scheduling and oMLX requests. [Direct oMLX recognition](architecture/recognition-and-omlx.md) |
| Caption assembly | `domain` | Align overlapping recognition results, confirm agreed text and keep uncertain text replaceable. [Caption assembly](architecture/caption-assembly.md#rolling-agreement) |
| Name checking | `app` | Check confirmed caption spans when enabled, keep the original English accessible and bind proposals to the original session and span. [Name checking](architecture/caption-assembly.md#optional-name-checking) |
| Korean translation | `app` | Translate confirmed English captions to Korean in v1.0.0 using the selected translation mode. [Korean translation](architecture/caption-assembly.md#optional-korean-translation) |
| Roster library | `app` | Build a match roster from two clubs or a match-sheet file, and decide when to fetch or reuse a stored copy. [Rosters and storage](architecture/rosters-and-storage.md) |
| Roster source and match-sheet reader | `adapters` | Read squads and Korean names from Wikipedia, and read the viewer's YAML. [Rosters and storage](architecture/rosters-and-storage.md) |
| Match info service | `app` | Follow the chosen match while its switch is on, within the request quota and viewing delay. Publish its own snapshots, separate from the session's. [Match info](architecture/match-info.md) |
| Match list | `app` | Fetch the day's matches for Match setup and keep them for the day, whether or not Match info is on. [Match list](architecture/match-info.md#match-list) |
| Match info source | `adapters` | Read the day's matches, observations and lineups from Highlightly. [Match info](architecture/match-info.md#components) |
| Live text source | `adapters` | Read live-blog posts from the Guardian. [Live text](architecture/match-info.md#live-text) |
| Status service | `app` | Collect response times, speeds, web request use and problems, and publish snapshots for the Status screen. [Status measurements](architecture/status.md) |
| Recorder | `adapters` | Write the audio and captions of a session on a thread of its own, and never hold it back. [Recordings](architecture/rosters-and-storage.md#recordings) |
| Recordings library and player | `adapters` | List, read, play, show and delete recordings. |
| Database | `adapters` | Load and save settings, auto-correction entries and club rosters between launches. [Database](architecture/rosters-and-storage.md#database) |
| Logging | `adapters` | Write trace and log records to rotating local files and delete them after one day. [Traces and logs](architecture/logging.md) |
| Iced presentation | `ui` | Send user intents and render ordered snapshots in the docked and floating panels on the UI thread through Iced’s Tokio integration. [Presentation contract](architecture/caption-assembly.md#presentation-contract) |

Use one monotonic clock for elapsed time and use sample positions to identify audio coverage. The coordinator owns mutable session state, and the match info service owns its observations. The coordinator publishes snapshots after applying results for the active session. Capture never waits on network requests, caption assembly, rendering, storage or logging.

## Ports

A port is a small Rust trait in `app`, named for what the app needs. Add one only when the design has a second implementation or a test needs a stub.

| Port | Implementations |
|---|---|
| Audio source | Microphone, system audio, paced replay |
| Recognizer | Rolling Cohere and stub |
| Text model | oMLX text requests for name checking and translation, stub |
| Roster source | Wikipedia, stub |
| Roster store | SQLite database, in-memory stub |
| Match info source | Highlightly, stub |
| Live text source | Guardian, stub |
| Model service status | oMLX, stub |
| Settings store | SQLite database, in-memory stub |
| Auto-correction store | SQLite database, in-memory stub |
| Recorder | File recorder, in-memory stub |
| Recordings index | SQLite database, in-memory stub |
| Recordings library | Folders on disk, empty stub |
| Player | `AVAudioPlayer`, stub |
| Link opener | macOS, recording stub |

Ports exchange domain values and typed failures. HTTP statuses, JSON, wikitext, file paths and library errors stay inside the adapter.

The recognizer accepts frames, gaps and a finish request with a deadline. It returns either replaceable readings or committed text, plus the intervals it decoded or missed. The coordinator therefore has no rolling or realtime branches.

## Maintainability rules

- **One owner for each piece of mutable state.** Other components receive values or snapshots.
- **Decisions apart from effects.** Session transitions, window scheduling, caption agreement and roster freshness are plain functions or state machines that take the time as an input. Thin async code carries out their decisions.
- **Settings fixed at Start.** Validate configuration once at launch, and pass each component only the values it needs. The one exception is a newer revision of the session's own match roster.
- **Typed failures.** Each port defines the failures its caller can act on. The adapter logs the sanitized cause, and `ui` alone turns a failure into viewer text.
- **Optional work stays optional.** A failure in rosters, match info, name checking, translation, status, storage or logging leaves English captions running.
- **Modules before crates.** Create a module when it gets its first code. Split the package only if layer violations or build times become a real problem.

## Where changes land

| Change | Expected to touch |
|---|---|
| Change the choices of window length or cadence | The settings values in `app` |
| Add a saved setting | The settings values in `app`, and `ui` |
| Replace Wikipedia or parse a new squad template | The roster source |
| Replace Highlightly or the Guardian | A new source in `adapters`, and `main` |
| Change how often match info is requested, or the delay | The match info rules in `domain` |
| Change what the database holds | A new upgrade step in the database adapter |
| Change the Korean translation model | Configuration, and the translation prompt |
| Change log rotation, retention or format | Logging |
| Reword text, or change panels and layouts | `ui` |

If a change reaches well beyond its row, review the boundary before adding a workaround.

## Implementation order

1. Build the main window and panels with sample content, including docking, floating, hiding and layouts, and the Status screen, More dialog and help buttons. This is [P1-M33](phase-1/phase-1.md#milestones).
2. Set up logging. Drive the session coordinator with paced replay and a stub recognizer. Exercise overlap, gaps, Stop and restart while observing the same snapshots the UI consumes.
3. Add the rolling recognizer and its direct HTTP client. Cover discovery, response handling and cancellation against a local stub. Connect Mac capture through the same frame contract. Add the [status service](architecture/status.md) here, and connect each later source to it.
4. Apply the [approved build and validation gate](contribution-guide.md#required-validation) and record reference-Mac checks for capture, display and shutdown.
5. Build the [match info](architecture/match-info.md) rules and service with a stub source, and connect the Info panel. Build [Match setup](ux-gui.md#match-setup) and its match list. Until then the app opens on the panels. Add the club list and the Highlightly and Guardian sources, then make the [whole-match check](architecture/match-info.md#tests). This work must not hold up the caption path.
6. Add the roster library with its store, match-sheet reader and Wikipedia source, then name checking, including the matchday lineup. Add the settings store with the controls it saves.

The [qualification protocol](architecture/qualification.md) measures whether rolling recognition improves caption accuracy and time to confirmation.

Build opt-in Korean translation on the confirmed-span contract after the English caption path is in place. Qualify both translation modes for v1.0.0. [Translation qualification](architecture/qualification.md#translation-qualification)
