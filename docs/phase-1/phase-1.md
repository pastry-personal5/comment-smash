# Phase 1: Foundations

Status: Active

Prepare Comment Smash for implementation through research, file transcription model evaluation, software architecture, UX design, and scaffolding.

The v1.0.0 feature scope includes opt-in English-to-Korean captions, with a choice between translating the English transcription directly and translating after correction. [Translation design](../architecture/caption-assembly.md#optional-korean-translation)

## Milestones

| ID | Theme | Status |
|---|---|---|
| P1-M1 | Research | Active |
| P1-M2 | [File Transcription CLI](../archive/phase-1/milestone-02-file-transcription-cli-overview-for-prototype.md) | Done |
| P1-M3 | [Transcription Evaluation](../archive/phase-1/milestone-03-transcription-evaluation-overview-for-prototype.md) | Done |
| P1-M4 | [Match Context for File Transcription](../archive/phase-1/milestone-04-match-context-overview-for-prototype.md) | Dropped |
| P1-M5 | [Live GUI Prototype](../archive/phase-1/milestone-05-live-gui-prototype-overview-for-prototype.md) | Done |
| P1-M6 | [Live Transcription Correction](../archive/phase-1/milestone-06-live-correction-overview-for-prototype.md) | Done |
| P1-M7 | [Name Hints for Live Transcription](../archive/phase-1/milestone-07-live-name-hints-overview-for-prototype.md) | Done |
| P1-M8 | [Noisy Live Commentary](../archive/phase-1/milestone-08-noisy-commentary-overview-for-prototype.md) | Done |
| P1-M9 | Strategies | Planned |
| P1-M10 | [Voxtral Realtime transcription experiment](../archive/phase-1/milestone-10-voxtral-realtime-overview.md) | Done |
| P1-M17 | [Software Architecture](milestone-17-software-architecture-overview.md) ([architecture](milestone-17-software-architecture-architecture.md)) | Done |
| P1-M18 | UX Design | Planned |
| P1-M19 | Refine Software Architecture | Planned |
| P1-M20 | Scaffolding | Planned |

P1-M1, P1-M17, and P1-M18 are exempt from linting, builds, tests, and other automated validation. Scaffolding (P1-M20) requires the standard gate.

P1-M4 was dropped because [caption qualification](../architecture/qualification.md#metrics) covers its remaining name annotation and scoring.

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

## P1-M1 completion checklist

- [x] Document [capture and streaming options](../research/audio-and-captions.md) with primary sources.
- [x] Identify [vocabulary sources and a way to measure name recognition](../research/football-names.md).
- [x] Reconcile the [exported conversation](../research/match-feasibility.md) with project decisions and document corrections.
- [x] Trace player-name context and live audio through [oMLX](../research/omlx-and-models.md) and its pinned runtime.
- [x] Prioritize unresolved questions in the [comparison plan](../research/match-feasibility.md#further-research-in-decision-order).

### [Reopened review](../research/model-review.md)

- [x] Compare saved WER and live failures with published contextual ASR work.
- [x] Rank models and specify roster controls, settings and evaluation criteria.

### [Alternative live ASR models](../research/alternative-live-asr-models.md)

- [x] Compare Voxtral Realtime and other candidates using published benchmarks and documented Mac runtime and roster support.
- [x] Document a paced replay against the existing baselines and link the research from the documentation index.
- [x] Verify the installed Mac runner and the alt-ai audio interface from source, then [document recommended runners and the gaps by layer](../research/mac-asr-runners.md).

## Exit criteria

All milestones are complete, the file transcription CLI has been exercised on the reference Mac, and scaffolding passes the standard gate.
