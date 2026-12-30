# Phase 1 changelog

Status: Active

This log records Phase 1 planning decisions.

- 2026-12-31 — The owner approved P1-M21, limited P1-M33 to the window and panels, and deferred planning of later milestones. The GUI prototype is no longer updated. The Info delay starts at 60 seconds. [Scope](phase-1.md#milestones)
- 2026-12-31 — The owner asked for further items, and P1-M22 added **Table** and **Form** to the Info sidebar. The owner's keys allowed a [check during live matches](../research/live-match-info.md#delay-during-live-matches). P1-M22 is complete.
- 2026-12-31 — The owner asked for a sidebar inside Info's Highlightly tab. Info now has **Match data** and **Live text** tabs, and match statistics are in v1.0.0. [Info](../ux-gui.md#info)
- 2026-12-31 — The owner added P1-M22 Additional Research and an Info panel to v1.0.0, using free sources only. Name checking will use the matchday lineup, even when it arrives during a session. Guardian posts were first dropped over its terms, then restored when the owner supplied a developer key. [Decisions](milestone-22-additional-research-architecture.md)
- 2026-12-31 — The owner moved Scaffolding from P1-M23 to P1-M33. Earlier entries keep the numbers used at the time.
- 2026-12-31 — The owner set the direction for P1-M21: a left sidebar with Transcribe and Settings, a one-row toolbar, and separate English, Corrected English and Korean panels that can be docked in a grid, floated or hidden. Korean is not shown together with English in one panel. Settings has its own sidebar at 1500 × 900, and VoiceOver is not in v1.0.0. This replaces the fixed separate Korean window. [Decisions](milestone-21-ux-design-architecture.md)
- 2026-12-31 — The owner downloaded Hy-MT3-7B and asked for tests through oMLX. The [results](../research/korean-translation-models.md#local-test) favored it over Qwen4, and the owner chose it for Korean translation, with Korean Wikipedia as the source of [Korean names](../architecture/rosters-and-storage.md#korean-names).
- 2026-12-31 — The owner added P1-M20 for research on translation models, their settings and live caption UX before P1-M21, and exempted it from tests. [Overview](milestone-20-translation-and-ux-research-overview.md)
- 2026-12-31 — The owner chose to show Korean captions in a separate window, to [remember the viewer's settings](../architecture/rosters-and-storage.md#saved-settings) between launches, and to work on P1-M21 UX Design next.
- 2026-12-31 — The owner chose the project URL as the contact in Wikipedia requests, kept in the ignored local config. [Wikipedia source](../architecture/rosters-and-storage.md#wikipedia-source)
- 2026-12-31 — The owner approved `tracing`, `tracing-subscriber` and `tracing-appender` for [traces and logs](../architecture/logging.md#libraries).
- 2026-12-31 — The owner requested P1-M19 Refine Software Architecture, restoring its earlier number from P1-M22, and exempted it from tests. The design adds layers, roster storage, and traces and logs. The owner set one-day log retention with automatic rotation. [Decisions](milestone-19-refine-software-architecture-architecture.md#decisions)
- 2026-12-30 — The owner chose Wikipedia as the v1.0.0 roster provider over the recommended TheSportsDB trial. The viewer picks two clubs because Wikipedia supplies no structured fixtures. [Decision](../research/roster-providers.md#decision)
- 2026-12-30 — The owner added P1-M18 Additional Research for [roster providers](../research/roster-providers.md) and moved UX Design to P1-M21, Refine Software Architecture to P1-M22, and Scaffolding to P1-M23. Earlier entries keep the numbers used at the time.
- 2026-12-30 — The owner set the v1.0.0 [product scope](../product-spec.md): personal use on the reference Mac, a separate caption window, captions kept in memory, match rosters from an online provider with a local file as fallback, and release at the owner's judgment. The provider choice awaits research.
- 2026-12-30 — The owner dropped P1-M4. [Caption qualification](../architecture/qualification.md#metrics) covers the remaining name annotation and scoring.
- 2026-12-30 — The owner added opt-in English-to-Korean captions to the Phase 1 v1.0.0 design, with selectable inputs from transcription or correction. [P1-M17 translation design](../architecture/caption-assembly.md#optional-korean-translation)
- 2026-12-30 — The owner chose “Refine Software Architecture” as the P1-M19 theme, deferred planning, and moved Scaffolding to P1-M20.
- 2026-12-30 — The owner chose direct local oMLX for new work, with rolling Cohere first and a direct Voxtral WebSocket adapter after paced qualification. The owner approved Cargo, rustfmt, Clippy, tests, a debug build and a separate reference-Mac live check. [P1-M17 architecture](milestone-17-software-architecture-architecture.md)
- 2026-12-30 — The owner requested moving the CLI and GUI prototypes into the [prototype archive](../../assets/archive/prototype/README.md) in preparation for main app development.
- 2026-12-28 — The owner requested the [P1-M10 Voxtral Realtime experiment](../archive/phase-1/milestone-10-voxtral-realtime-overview.md) for the FP16 and 4-bit checkpoints.
- 2026-12-28 — The owner chose “Strategies” as the P1-M9 theme and deferred planning.
- 2026-12-28 — The owner requires [explicit approval](../development-process.md#document-lifecycle) before archiving milestone plans.

- 2026-12-28 — Reopened P1-M1 to [reassess models and football name input](../research/model-review.md) after the match experiments.
- 2026-12-28 — The owner designated the OpenAI Astra 6.3 high transcripts as ground truth for [P1-M4 word error rates](../archive/phase-1/milestone-04-match-context-architecture-for-prototype.md#ground-truth-scoring).
- 2026-12-28 — The owner reported that noisy live commentary did not work. P1-M8 detects speech relative to the background and stops runaway replies. [Milestone plan](../archive/phase-1/milestone-08-noisy-commentary-overview-for-prototype.md)
- 2026-12-28 — Live tests with long sentences led P1-M7 to join sentences cut in nonstop speech, and to stop polling for captions because the redraws froze the window. [Findings](../research/live-name-hints-for-prototype.md#long-sentences)
- 2026-12-28 — The owner asked to give footballer names to the transcribing model if possible. P1-M7 replaces the P1-M5 realtime session with phrase uploads because the live route accepts no names. [Milestone plan](../archive/phase-1/milestone-07-live-name-hints-overview-for-prototype.md)
- 2026-12-28 — The owner requested opt-in correction of live transcription by a second model, covering whole chunks as well as names. The owner also replaced the single caption area and fixture heading with three resizable columns without headers. [Milestone plan](../archive/phase-1/milestone-06-live-correction-overview-for-prototype.md)
- 2026-12-28 — P1-M5 completed the live caption prototype and verified two microphone sessions on the reference Mac. The owner set the default window size to 1500 × 900. [Verification](../archive/phase-1/milestone-05-live-gui-prototype-overview-for-prototype.md#verification)
- 2026-12-28 — The owner approved Cargo, Iced, CPAL, and alt-ai realtime for P1-M5. The prototype proceeds while P1-M4 annotation and accuracy scoring remain open. [Milestone plan](../archive/phase-1/milestone-05-live-gui-prototype-overview-for-prototype.md)
- 2026-12-27 — The CLI gained opt-in file transcription prompts from run YAML or match YAML. The Aston Villa–Leeds experiment pairs file runs on the same recording and keeps a separate realtime control. [M4 experiment](../archive/phase-1/milestone-04-match-context-overview-for-prototype.md#aston-villa-vs-leeds-united)
- 2026-12-27 — The owner requested P1-M4 preparation for match context in the CLI, starting with research on supplying teams and player names to the backend. [Milestone plan](../archive/phase-1/milestone-04-match-context-overview-for-prototype.md)
- 2026-12-27 — P1-M3 added result validation, word comparisons, and live WAV replay. At the owner's direction, the existing Qwen results use the paired Whisper results as the agreement baseline. [Verification](../archive/phase-1/milestone-03-transcription-evaluation-overview-for-prototype.md#verification)
- 2026-12-27 — M2 completed the Rust CLI and verified a full commentary WAV and a same-passage two-model run on the reference Mac. [Verification](../archive/phase-1/milestone-02-file-transcription-cli-overview-for-prototype.md#verification)
- 2026-12-27 — The owner chose a YAML run config and kept stock alt-ai and oMLX for P1-M2. The CLI rejects unsupported decoder overrides and records the options it sent. [Run config contract](../archive/phase-1/milestone-02-file-transcription-cli-architecture-for-prototype.md#run-config)
- 2026-12-27 — The owner added P1-M2 for a Rust file transcription CLI to evaluate oMLX models through alt-ai and approved Cargo, clap, Cargo formatting/lint/test checks, one WAV and model per run, and approximate chunk timing via the file API in alt-ai 6.4.0 or later. [Milestone plan](../archive/phase-1/milestone-02-file-transcription-cli-overview-for-prototype.md)
- 2026-12-27 — The owner moved Software Architecture to P1-M17, UX Design to P1-M18, and Scaffolding to P1-M19.
- 2026-12-26 — The owner selected the local alt-ai checkout and oMLX as the primary backend. [Connector findings](../research/omlx-and-models.md#local-connector)
- 2026-12-26 — The owner chose Iced for the GUI and Tokio for async work.
- 2026-12-26 — The owner chose Rust for Comment Smash.
- 2026-12-26 — The project owner exempted the three planning milestones from automated validation.
