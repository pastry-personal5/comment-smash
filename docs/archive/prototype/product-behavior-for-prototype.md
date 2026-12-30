# Product behavior

Status: Archived

Comment Smash displays English football commentary from the Mac’s default audio input or system playback. The [live prototype](ux-gui-for-prototype.md) sends each detected phrase to the selected speech-to-text model on local oMLX and defaults to Cohere Transcribe 2.0 BF16. Captions appear after a pause or a phrase cut.

The original transcription stays visible alongside optional corrections, which use a fixed match roster. Both models can introduce names that were never spoken. Captions stay in memory until the next session or app exit.

The [file CLI](../../../assets/archive/prototype/README.md#file-transcription-cli) evaluates saved WAV recordings with optional match prompts. [P1-M4](../phase-1/milestone-04-match-context-overview-for-prototype.md) tracks how accurately the models recognize spoken names.
