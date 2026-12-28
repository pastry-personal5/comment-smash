# P1-M7 Name hints for live transcription

Status: Archived

Give the transcribing model the match's player, manager, and club names while captions are live. The app sends each spoken phrase through alt-ai's file transcription, which accepts names.

## Scope

- Use the matchday squads, managers, and clubs from the match sheet on every phrase.
- Detect replies that copy the name list and transcribe those phrases again without names.
- Changes to alt-ai or oMLX, and other speech models, are out of scope.

## Completion checklist

- [x] Check alt-ai and oMLX for name support on the live route. Record the [findings](../research/live-name-hints-for-prototype.md).
- [x] Measure name recognition and list copying with and without names.
- [x] Test phrase splitting, copy detection, and a hinted request through oMLX.
- [x] Pass the [prototype validation commands](../phase-1/milestone-05-live-gui-prototype-architecture-for-prototype.md#validation).
- [x] Observe hinted captions, Stop during speech, and a second session with the microphone.

## Verification

On December 28, 2026, synthesized speech played through the MacBook Pro speakers into the built-in microphone with correction on.

- The two sentences from the P1-M6 live run contained seven names. The transcription had five right, writing “Bümo” for Mbeumo and “Cirksi” for Zirkzee. The corrected column had all seven.
- Stopping partway through a third sentence kept the earlier captions and added the words spoken before the stop.
- A second session cleared the columns. It transcribed “Lammens” correctly and “Dalot” as “Dallo”, which correction fixed. A sentence without names gained none.

Match commentary, crowd noise, and long sessions were not tested live.

See the [architecture](../phase-1/milestone-07-live-name-hints-architecture-for-prototype.md).
