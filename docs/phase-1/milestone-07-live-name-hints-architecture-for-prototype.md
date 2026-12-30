# P1-M7 Name hints for live transcription architecture

Status: Active

P1-M7 replaced the P1-M5 realtime session with phrase uploads. The GUI sends unprompted uploads to the selected speech-to-text model. The [optional correction model](milestone-06-live-correction-architecture-for-prototype.md) receives the roster.

## Model selection

The model picker reads oMLX's authenticated `/v1/models` catalog and lists entries marked `audio_stt`. The app defaults to `cohere-transcribe-2.0-bf16` at launch and passes the selected ID to the alt-ai profile when a session starts. That profile handles the session's warmup and every phrase upload.

## Flow

1. Start sends half a second of silence to oMLX. This loads the model and reports server or credential problems before recording begins.
2. `src/gui/phrase.rs` ends a phrase after 0.7 seconds without speech. By default, speech is audio at least 1.3 times as loud as the background. The **Sensitivity** slider sets this between 2.0 (setting 1) and 1.1 (setting 10). The background is the quietest tenth of the last 30 seconds, so the threshold adapts to input level ([P1-M8](../archive/milestone-08-noisy-commentary-overview-for-prototype.md)). Speech without a pause is cut at its quietest point between 10 and 15 seconds.
3. `src/gui/live.rs` uploads phrases in order with `Client::transcribe_file`. Recording continues during an upload.
4. The window shows **Transcribing…** at the next caption position while a phrase request is active. The caption replaces the marker when ready. An empty result or a failed session clears it.
5. Stop releases the selected audio source, then transcribes the audio already recorded.

A failed phrase request ends the session and shows the error. The app cancels a reply longer than 60 bytes plus 40 for each second of audio and skips that caption.

## Sentences cut in two

The model ends every upload like a finished sentence, so a cut in nonstop speech would add a false full stop and capital. After a cut, the app also transcribes the two seconds on each side of it:

- If the sentence runs on, the captions join on one line. Up to two words lost at the cut are restored.
- If a sentence ends there, or the words around the cut do not match, the captions stay separate.

This adds one short request per cut. Correction still works on each phrase, and the corrected column joins the same way.

## Copied names with Qwen

The P1-M7 Qwen model could answer with the name list when a phrase was short or faint. The app repeated a request without names in two cases:

- The reply contained six consecutive words of the list. The app stopped it and used the second reply, or skipped it if that was a single word such as “Oh.”
- The reply contained only listed names. The app kept it if the second reply sounded similar.

A commentator reading out a lineup in the match sheet's order also triggered the first case and lost the name hints for that phrase.

See the [name measurements](../research/live-name-hints-for-prototype.md) and [noise measurements](../research/noisy-commentary-for-prototype.md).
