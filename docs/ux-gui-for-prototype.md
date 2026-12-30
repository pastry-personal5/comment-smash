# UX GUI

Status: Active

The [live prototype](product-behavior-for-prototype.md) uses the control labels and layout below. Use these labels for accessibility names as well.

## Live GUI prototype

The window opens at 1500 × 900 by default.

- One top row holds the **Audio source** dropdown, **Transcription model**, **Start**, **Stop**, the **Correct transcription** switch, the **Sensitivity** slider, and the status.
- **Audio source** defaults to **Microphone** at launch. Choose **System audio** to capture playback. The selected source is shown during capture and finalization, and the dropdown returns when the session ends.
- **Transcription model** opens an overlay with the current selection and the speech-to-text models available in oMLX. Select a model to close the overlay and use it for the next session. **Close** or Escape dismisses it. The launch default is Cohere Transcribe 2.0 BF16.
- The switch is off at launch. If a correction fails, the status shows the reason.
- **Sensitivity** runs from 1 to 10 and starts at 8. Higher settings caption fainter speech and more crowd noise. Changes apply while listening and reset at launch.
- Three columns without headers fill the rest of the window. The first shows each transcribed chunk. The second shows the corrected chunks while the switch is on and is empty otherwise. The third is empty.
- A small **Transcribing…** marker appears where the next caption will go while a phrase is being processed. **Correcting…** marks pending text in the second column in caption order. The markers clear when the work ends, and finished text takes their place.
- Two vertical splitters resize the columns. Every column always shows a vertical and a horizontal scrollbar.
- Columns scroll to the newest line as text arrives. Scrolling up stops this for that column until it is scrolled back to the bottom or a new session starts.
- **Start** captures the selected source and clears the columns. **Stop** ends capture and finalizes the text. The status beside them shows connection, listening, finalization, and any capture or backend error.

See the [phrase upload design](archive/phase-1/milestone-07-live-name-hints-architecture-for-prototype.md), the [noise plan](archive/phase-1/milestone-08-noisy-commentary-overview-for-prototype.md), the [correction plan](archive/phase-1/milestone-06-live-correction-overview-for-prototype.md), and the [prototype plan](archive/phase-1/milestone-05-live-gui-prototype-overview-for-prototype.md).
