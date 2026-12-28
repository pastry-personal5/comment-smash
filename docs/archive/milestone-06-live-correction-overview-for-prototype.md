# P1-M6 Live transcription correction

Status: Archived

Add an opt-in switch that uses a second local model to correct live transcription, and show the original and corrected text side by side in resizable columns.

## Scope

- One row near the top of the window holds the **Correct transcription** switch. It is off at launch.
- Below it, three columns show the transcription, the corrected transcription while the switch is on, and an empty column reserved for later use. The columns have no headers. Two splitters resize them, and each column always shows a vertical and a horizontal scrollbar.
- The window no longer shows the fixture or competition.
- `Qwen4-35B-A3B-oQ6e-mtp` on the local oMLX server corrects each transcribed chunk through alt-ai: misheard words, names, grammar, and punctuation. Code rejects changes that do not sound like the recognized words.
- Cloud models, summaries, and correction of chunks received while the switch was off are out of scope.

## Completion checklist

- [x] Measure whole-text correction and name-only fixes on saved transcripts, including an unrelated roster. Record the [findings](../research/live-correction-for-prototype.md).
- [x] Show the switch in its own row near the top, off by default.
- [x] Show three columns without headers, with both scrollbars always visible, and resize them with both splitters.
- [x] Test accepted and rejected changes and the corrected column with the switch on and off.
- [x] Observe a corrected chunk during a live session.
- [x] Verify that a failed correction leaves the live session working.
- [x] Pass the [prototype validation commands](../phase-1/milestone-05-live-gui-prototype-architecture-for-prototype.md#validation).

## Verification

On December 28, 2026, synthesized speech played through the MacBook Pro speakers into the built-in microphone with the switch on. While the session was listening, the second column corrected “Matzels” to “Matz Sels”, “Telemens” to “Tielemans”, and “Milinkovic” to “Milenković”. Four other misheard names stayed uncorrected. The model proposed the right name for two of them, and the acceptance rules rejected both. Comparing like sounds was added afterward and accepts one of the two. In a repeat live run of the second sentence, all four names were corrected: Tielemans, Mazraoui, Milenković, and Zirkzee.

A build with an unavailable correction model showed `ModelUnavailable` in the switch row. Two chunks still appeared in both columns while the session kept listening.

Match commentary and long sessions were not tested.

See the [architecture](../phase-1/milestone-06-live-correction-architecture-for-prototype.md).
