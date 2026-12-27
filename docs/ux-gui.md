# UX GUI

Status: Active

This document defines the current interface and records owner-approved GUI behavior separately under a planned heading. Product scope is in [product-behavior.md](product-behavior.md); component vocabulary is in [ux-terms.md](ux-terms.md).

## Live GUI prototype

The window opens at 1500 × 900 by default.

- The top row holds the **Correct transcription** switch, which is off at launch. If a correction fails, the row shows the reason.
- Three columns without headers fill the middle. The first shows each transcribed chunk. The second shows the corrected chunks while the switch is on and is empty otherwise. The third is empty.
- Two vertical splitters resize the columns. Every column always shows a vertical and a horizontal scrollbar.
- Columns scroll to the newest line as text arrives. Scrolling up stops this for that column until it is scrolled back to the bottom or a new session starts.
- **Start** opens an oMLX session for the default macOS audio input and clears the columns. **Stop** ends capture and finalizes the text. The status beside them shows connection, listening, finalization, and any input or backend error.

See the [correction plan](archive/milestone-06-live-correction-overview.md) and the [prototype plan](archive/milestone-05-live-gui-prototype-overview.md).
