# P1-M7 Name hints for live transcription architecture

Status: Active

The app splits microphone audio into phrases and uploads each one with the expected names. This replaces the realtime session from P1-M5.

## Flow

1. Start sends half a second of silence to oMLX. This loads the model and reports server or credential problems before recording begins.
2. `src/gui/phrase.rs` ends a phrase after 0.7 seconds without speech. By default, speech is audio at least 1.3 times as loud as the background. The **Sensitivity** slider sets this between 2.0 (setting 1) and 1.1 (setting 10). The background is the quietest tenth of the last 30 seconds, so the threshold adapts to input level ([P1-M8](../archive/milestone-08-noisy-commentary-overview-for-prototype.md)). Speech without a pause is cut at its quietest point between 10 and 15 seconds.
3. `src/gui/live.rs` uploads phrases in order with `Client::transcribe_file` and a comma-separated name list. Recording continues during an upload.
4. The window receives each caption as it arrives. It does not poll, because Iced redraws the whole window on every message.
5. Stop releases the microphone, then transcribes the audio already recorded.

A failed request ends the session and shows the error.

## Sentences cut in two

The model ends every upload like a finished sentence, so a cut in nonstop speech would add a false full stop and capital. After a cut, the app also transcribes the two seconds on each side of it:

- If the sentence runs on, the captions join on one line. Up to two words lost at the cut are restored.
- If a sentence ends there, or the words around the cut do not match, the captions stay separate.

This adds one short request per cut. Correction still works on each phrase, and the corrected column joins the same way.

## Copied names

The model can answer with the name list when a phrase is short or faint. The app repeats a request without names in two cases:

- The reply contains six consecutive words of the list. The app stops it and uses the second reply, or nothing if that is a single word such as “Oh.”
- The reply contains only listed names. The app keeps it if the second reply sounds similar.

Crowd noise can also make the model repeat itself without end, which blocks the server. The app cancels a reply longer than 60 bytes plus 40 for each second of audio, and shows no caption if both attempts run away.

A commentator reading out a lineup in the match sheet's order also triggers the first case and loses the name hints for that phrase.

See the [name measurements](../research/live-name-hints-for-prototype.md) and [noise measurements](../research/noisy-commentary-for-prototype.md).
