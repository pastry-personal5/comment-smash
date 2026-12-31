# Phase 1 historical notes

Status: Archived

Validation exemptions, milestone notes and the P1-M1 checklist moved from the [Phase 1 plan](../../phase-1/phase-1.md).

## Milestone notes

P1-M1, P1-M17, P1-M18, P1-M19, P1-M20, P1-M21, P1-M22, P1-M23, and P1-M24 are exempt from linting, builds, tests, and other automated validation. Scaffolding (P1-M33) requires the standard gate.

P1-M33 delivers the main window and its panels with sample content: docking, floating, hiding and layouts. It also includes the full sidebar, both Status pages, the More dialog and help buttons. It has no audio, web or oMLX connection, and no Match setup, so the app opens on the panels. Later milestones are not planned yet.

P1-M4 was dropped because [caption qualification](../../architecture/qualification.md#metrics) covers its remaining name annotation and scoring.

Prototype work after P1-M5 is tracked in [Phase 1 follow-ups](phase-1-follow-ups.md).

## P1-M1 completion checklist

- [x] Document [capture and streaming options](../../research/audio-and-captions.md) with primary sources.
- [x] Identify [vocabulary sources and a way to measure name recognition](../../research/football-names.md).
- [x] Reconcile the [exported conversation](../../research/match-feasibility.md) with project decisions and document corrections.
- [x] Trace player-name context and live audio through [oMLX](../../research/omlx-and-models.md) and its pinned runtime.
- [x] Prioritize unresolved questions in the [comparison plan](../../research/match-feasibility.md#further-research-in-decision-order).

### [Reopened review](../../research/model-review.md)

- [x] Compare saved WER and live failures with published contextual ASR work.
- [x] Rank models and specify roster controls, settings and evaluation criteria.

### [Alternative live ASR models](../../research/alternative-live-asr-models.md)

- [x] Compare Voxtral Realtime and other candidates using published benchmarks and documented Mac runtime and roster support.
- [x] Document a paced replay against the existing baselines and link the research from the documentation index.
- [x] Verify the installed Mac runner and the alt-ai audio interface from source, then [document recommended runners and the gaps by layer](../../research/mac-asr-runners.md).
