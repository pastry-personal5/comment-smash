# Product behavior

Status: Active

Comment Smash displays English football commentary from the default macOS audio input. The [live prototype](ux-gui-for-prototype.md) sends each detected phrase and a fixed match roster to local oMLX. Captions appear after a pause or a phrase cut.

The original transcription stays visible alongside optional corrections. Both models can introduce names that were never spoken. Captions stay in memory until the next session or app exit.

The [file CLI](../README.md#file-transcription-cli) evaluates saved WAV recordings with optional match prompts. [P1-M4](phase-1/milestone-04-match-context-overview-for-prototype.md) tracks how accurately the models recognize spoken names.
