# Phase 1 follow-ups

Status: Archived

This list tracks work done after P1-M5 on the GUI prototype and its move to the archive. Unchecked items were still open when this list was archived. [Phase 1](../../phase-1/phase-1.md)

## P1-M5 GUI prototype model follow-up

- [x] Use `cohere-transcribe-2.0-bf16` for unprompted phrase uploads through the existing oMLX connector and document how the GUI uses the match roster.
- [x] Pass the automated GUI gate.
- [x] Verify the Cohere request with the local oMLX speech smoke test and faint commentary recording.
- [ ] Verify microphone capture and caption display in the GUI on the reference Mac.

## P1-M5 GUI prototype audio source follow-up

- [x] Show **Audio source** in the top row, default to **Microphone**, and allow selecting **System audio** between sessions.
- [x] Route both sources through the existing caption pipeline and document macOS playback capture permissions and supported output devices.
- [x] Pass the automated GUI gate.
- [ ] Verify microphone and system playback captions in separate GUI sessions on the reference Mac.

## P1-M5 GUI prototype transcription model picker

- [x] Open a model picker from the top row and list the speech-to-text models reported by the local oMLX server.
- [x] Use the selected model for the next caption session, with Cohere as the launch default.
- [x] Pass the automated GUI gate.
- [x] Verify live model discovery and the default model with the local oMLX speech smoke test.
- [ ] Select an alternate model in the GUI and verify captions on the reference Mac.

## P1-M5 GUI prototype caption activity

- [x] Mark the next transcript position while a phrase is being transcribed and remove the mark when the request ends.
- [x] Mark pending corrections in caption order while correction is enabled and replace the marks with completed text.
- [x] Pass the automated GUI gate.

## Prototype archive preparation

- [x] Relocate the CLI and GUI prototype, tests, and evaluation data to `assets/archive/prototype/`.
- [x] Update documentation links and keep the shared credential config and local recordings ignored.
- [x] Pass the prototype's automated GUI gate from the archive and score a saved transcript with the CLI.
