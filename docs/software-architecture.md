# Software architecture

Status: Active

This is the production design for Comment Smash ahead of implementation. The planned Rust app captures audio on macOS, submits overlapping audio windows directly to local oMLX, and displays confirmed captions alongside a provisional caption. Rolling Cohere is the first path to implement and qualify.

[Product specification](product-spec.md) · [Draft UX terms](ux-terms.md)

## Data flow

```mermaid
flowchart LR
    Source["macOS capture or paced replay"] -->|Frames and gaps| Session["Session coordinator"]
    Session -->|WAV windows| Recognition["Direct oMLX recognition"]
    Recognition -->|Results and failures| Session
    Session -->|Ordered results and boundaries| Captions["Caption assembly"]
    Captions -->|Caption state| Session
    Session -->|Session snapshots| UI["Iced presentation"]
    UI -->|Start and Stop| Session
    Session -->|Confirmed caption spans| Names["Optional name checking"]
    Names -->|Name check results| Session
    Session -->|Selected English text| Translation["Optional Korean translation"]
    Translation -->|Korean captions| Session
```

## Module boundaries

| Component | Responsibility |
|---|---|
| Audio capture and replay | Supply timestamped mono PCM16 frames and explicit gaps. A saved-file replay uses the same frame contract as capture. [Audio and session lifecycle](architecture/audio-and-session.md#audio-frame-contract) |
| Session coordinator | Own the audio source, session ID, audio history, scheduling, cancellation and terminal outcome. Allow one active session. [Session lifecycle](architecture/audio-and-session.md#session-lifecycle) |
| Recognition adapter | Discover transcription models, submit WAV windows, and return interval-tagged results or typed failures. [Direct oMLX recognition](architecture/recognition-and-omlx.md) |
| Caption assembly | Align overlapping recognition results, confirm agreed text and keep uncertain text replaceable. [Caption assembly](architecture/caption-assembly.md#rolling-agreement) |
| Name checking | Check confirmed caption spans when enabled, keep the original English accessible and bind proposals to the original session and span. [Name checking](architecture/caption-assembly.md#optional-name-checking) |
| Korean translation | Translate confirmed English captions to Korean in v1.0.0 using the selected translation mode. [Korean translation](architecture/caption-assembly.md#optional-korean-translation) |
| Iced presentation | Send user intents and render ordered snapshots on the UI thread through Iced’s Tokio integration. [Presentation contract](architecture/caption-assembly.md#presentation-contract) |

Keep audio device handles, oMLX transport types and Iced types outside caption assembly and replay evaluation. Use one monotonic clock for elapsed time and use sample positions to identify audio coverage. The coordinator owns mutable session state and publishes snapshots after applying results for the active session. Capture never waits on network requests, caption assembly or rendering.

P1-M19 adds the component that fetches a match roster or loads one from a local file. [Roster behavior](product-spec.md#match-rosters-and-name-checking)

## Implementation order

1. Drive the session coordinator with paced replay and a stub recognizer. Exercise overlap, gaps, Stop and restart while observing the same snapshots the UI consumes.
2. Add the direct HTTP adapter and cover discovery, response handling and cancellation against a local stub. Connect Mac capture through the same frame contract.
3. Apply the [approved build and validation gate](contribution-guide.md#required-validation) and record reference-Mac checks for capture, display and shutdown.

The [qualification protocol](architecture/qualification.md) measures whether rolling recognition improves caption accuracy and time to confirmation. Enable the Voxtral WebSocket path only after it meets that protocol.

Build opt-in Korean translation on the confirmed-span contract after the English caption path is in place. Qualify both translation modes for v1.0.0. [Translation qualification](architecture/qualification.md#translation-qualification)
