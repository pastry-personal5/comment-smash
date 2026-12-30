# Phase 1: Foundations

Status: Active

Prepare Comment Smash for implementation through research, file transcription model evaluation, software architecture, UX design, and scaffolding.

The v1.0.0 feature scope includes opt-in English-to-Korean captions, with a choice between translating the English transcription directly and translating after correction. [Translation design](../architecture/caption-assembly.md#optional-korean-translation) It also includes an optional Info panel. [Match info](../architecture/match-info.md)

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
| P1-M18 | [Additional Research](milestone-18-additional-research-overview.md) | Done |
| P1-M19 | [Refine Software Architecture](milestone-19-refine-software-architecture-overview.md) ([architecture](milestone-19-refine-software-architecture-architecture.md)) | Done |
| P1-M20 | [Translation and UX Research](milestone-20-translation-and-ux-research-overview.md) | Done |
| P1-M21 | [UX Design](milestone-21-ux-design-overview.md) | Done |
| P1-M22 | [Additional Research](milestone-22-additional-research-overview.md) ([decisions](milestone-22-additional-research-architecture.md)) | Done |
| P1-M23 | [Refine UX](milestone-23-refine-ux-overview.md) ([decisions](milestone-23-refine-ux-architecture.md)) | Done |
| P1-M24 | [Refine UX](milestone-24-refine-ux-overview.md) ([decisions](milestone-24-refine-ux-architecture.md)) | Done |
| P1-M33 | [Scaffolding](milestone-33-scaffolding-overview.md) ([architecture](milestone-33-scaffolding-architecture.md)) | Active |

P1-M1, P1-M17, P1-M18, P1-M19, P1-M20, P1-M21, P1-M22, P1-M23, and P1-M24 are exempt from linting, builds, tests, and other automated validation. Scaffolding (P1-M33) requires the standard gate.

P1-M33 delivers the main window and its panels with sample content: docking, floating, hiding and layouts. It also includes the full sidebar, both Status pages, the More dialog and help buttons. It has no audio, web or oMLX connection, and no Match setup, so the app opens on the panels. Later milestones are not planned yet.

P1-M4 was dropped because [caption qualification](../architecture/qualification.md#metrics) covers its remaining name annotation and scoring.

Prototype work after P1-M5 is tracked in [Phase 1 follow-ups](phase-1-follow-ups.md).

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
