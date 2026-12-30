# Software architecture

Status: Active

This is the production design for Comment Smash. A Rust app captures audio on macOS, submits overlapping audio windows directly to local oMLX, and displays stable captions alongside a revisable tail. Rolling Cohere is the first path to implement and qualify.

## Data flow

```mermaid
flowchart LR
    Source["macOS capture or paced replay"] --> Session["Session coordinator"]
    Session --> Recognition["Direct oMLX recognition"]
    Recognition --> Captions["Caption assembly"]
    Captions --> UI["Iced presentation"]
    UI -->|Start and Stop| Session
    Captions -->|Finalized spans| Names["Optional name checking"]
    Names -->|Separate proposals| UI
```

## Module boundaries

| Component | Responsibility |
|---|---|
| Audio capture and replay | Supply timestamped mono PCM16 frames and explicit gaps. A saved-file replay uses the same frame contract as capture. [Audio and session lifecycle](architecture/audio-and-session.md#audio-frame-contract) |
| Session coordinator | Own the source, session ID, audio history, scheduling, cancellation and terminal outcome. Allow one active session. [Session lifecycle](architecture/audio-and-session.md#session-lifecycle) |
| Recognition adapter | Discover models, submit WAV windows, and return interval-tagged results or typed failures. [Direct oMLX recognition](architecture/recognition-and-omlx.md) |
| Caption assembly | Align overlapping recognition results, confirm agreed text and keep uncertain text replaceable. [Caption assembly](architecture/caption-assembly.md#rolling-agreement) |
| Name checking | Check finalized spans when enabled, keep the raw text accessible and bind proposals to the original session and span. [Name checking](architecture/caption-assembly.md#optional-name-checking) |
| Iced presentation | Send user intents and render ordered snapshots on the UI thread through Iced’s Tokio integration. [Presentation contract](architecture/caption-assembly.md#presentation-contract) |

Keep audio device handles, oMLX transport types and Iced types outside caption assembly and replay evaluation. Use one monotonic time base per session. Audio is indexed by sample position; asynchronous work carries the session ID and a request sequence or span identity. Capture never waits on network requests, caption assembly or rendering.

## Implementation order

Verify the module boundaries with paced replay through a stub recognizer. Then connect direct HTTP recognition and Mac capture. Apply the [approved build and validation gate](contribution-guide.md#required-validation).

The [qualification protocol](architecture/qualification.md) measures whether rolling recognition improves timely, stable captions. Enable the Voxtral WebSocket path only after it meets that protocol.
