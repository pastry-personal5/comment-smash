# UX terms

Status: Draft

This is the first draft of the production UX vocabulary for P1-M21, based on the [software architecture](software-architecture.md). Use the proposed labels consistently in UI text and accessibility names during design, and use the mapped snake_case names for code-facing identifiers where applicable.

## Session controls

| Proposed UI label | Identifier | Meaning |
|---|---|---|
| Audio source | `audio_source` | Where the app captures commentary. |
| Microphone | `microphone` | Audio captured through a microphone. |
| System audio | `system_audio` | Audio from supported macOS playback. |
| Transcription model | `transcription_model` | The speech-to-text model used for English transcription. |
| Start | `start` | Begin a session with the selected settings. |
| Stop | `stop` | End capture and let the app finish the captions it can. During startup, Stop cancels the attempt. |
| Name checking | `name_checking` | Optional check of names in confirmed English captions using the selected match roster. Defaults to off. |
| Korean translation | `korean_translation` | Optional English-to-Korean translation. Select a mode before Start. |

[Session lifecycle](architecture/audio-and-session.md#session-lifecycle) · [Name checking](architecture/caption-assembly.md#optional-name-checking)

## Korean translation modes

| Proposed UI label | Identifier | Meaning |
|---|---|---|
| Off | `off` | Default mode. The app produces English captions only. |
| From transcription | `from_transcription` | Translate the original English when its caption is confirmed. |
| After correction | `after_correction` | Requires **Name checking**. Use corrected English if the check accepts a change, or the original English if the check completes and keeps it. If the check cannot complete, the Korean caption is unavailable. |

[Translation contract](architecture/caption-assembly.md#optional-korean-translation)

## Caption terms

| Term | Identifier | Meaning |
|---|---|---|
| Caption | `caption` | Text shown for a portion of commentary. The architecture uses **caption span** for the ordered unit that carries this text and any associated results. |
| Caption history | `caption_history` | Captions accumulated in the current or most recent session. |
| Provisional caption | `provisional_caption` | The newest English text that can still change. The architecture calls the revisable end of the history the **provisional tail**. |
| Confirmed caption | `confirmed_caption` | English text that caption assembly has settled. Name checking and Korean translation use confirmed captions. |
| Unconfirmed caption | `unconfirmed_caption` | Readable English text retained after its segment closes before confirmation, such as after a gap or Stop. |
| Original English | `original_english` | English transcription before an accepted name correction. It stays accessible alongside optional results. |
| Corrected English | `corrected_english` | English text with an accepted name correction. |
| Korean caption | `korean_caption` | Korean translation attached to the corresponding English caption. Its translation state is pending, available or unavailable. |

Use **transcription** for converting speech to English text and **translation** for converting English text to Korean. Use **transcript** for the resulting English text taken together and **caption** for the text shown as commentary progresses.

[Caption presentation contract](architecture/caption-assembly.md#presentation-contract)

## Session states and outcomes

| Term | Identifier | Meaning |
|---|---|---|
| Idle | `idle` | Ready for Start. Captions and the outcome from the last session can still be shown. |
| Starting | `starting` | Preparing the selected audio source and transcription model. |
| Listening | `listening` | Capturing audio and updating captions. |
| Finishing | `finishing` | Capture has ended and the app is processing the last accepted audio. |
| Interrupted | `interrupted` | The audio source failed during a session. Existing captions remain available with the reason. |
| Incomplete finalization | `incomplete_finalization` | The app could not finish processing the last accepted audio. Existing captions remain available. |

P1-M21 can use these terms when drafting control labels, status messages and accessibility names. [Session lifecycle](architecture/audio-and-session.md#session-lifecycle)
