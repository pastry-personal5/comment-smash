# Documentation index

Status: Active

This index lists the design and process docs, one line each. Read only the doc you need. The rules for writing docs are in [AGENTS.md](../AGENTS.md) under "Documentation".

| Doc | What it covers |
|-----|----------------|
| [Product specification](product-spec.md) | v1.0.0 viewer, features, privacy, exclusions and undecided items. |
| [Software architecture](software-architecture.md) | Production layers, module boundaries, ports, data flow and implementation order. |
| [Audio and session lifecycle](architecture/audio-and-session.md) | Capture, paced replay, buffering, Stop and restart. |
| [Recognition and direct oMLX integration](architecture/recognition-and-omlx.md) | Rolling requests, backpressure, and the local service. |
| [Caption assembly, name checking and translation](architecture/caption-assembly.md) | Stable and provisional text, optional name checks and Korean captions, and UI updates. |
| [Rosters and persistent storage](architecture/rosters-and-storage.md) | Roster library, Wikipedia source, match sheets, and files kept on disk. |
| [Match info](architecture/match-info.md) | Match list and Info panel data: components, ports, request schedule, live text, viewing delay and lineups. |
| [Status measurements](architecture/status.md) | Sources, averages, problem counts and the problem list for the Status screen. |
| [Traces and logs](architecture/logging.md) | Trace fields, log levels, excluded content, rotation and one-day retention. |
| [Caption qualification](architecture/qualification.md) | Paired replays, accuracy and latency measures, and reference-Mac acceptance. |
| [Archived prototypes](../assets/archive/prototype/README.md) | Setup and commands for the live GUI and file transcription CLI. |
| [Strategies for accurate live football captions](research/live-commentary-strategies.md) | WER across three recordings, estimated phrase delay, and ways to improve words and names during play. |
| [Football commentary model review](research/model-review.md) | Reopened P1-M1 model rankings, evidence and roster settings. |
| [Alternative models for live football commentary](research/alternative-live-asr-models.md) | Voxtral Realtime, Mac streaming runtimes, roster support, and a paced replay plan. |
| [Model runners for live ASR on the reference Mac](research/mac-asr-runners.md) | Installed oMLX, standalone runners and the limits of the alt-ai audio interface. |
| [Newcastle–Manchester City highlight transcription comparison](research/newcastle-manchester-city-highlight-comparison.md) | Direct oMLX file and realtime results, processing time and roster spelling examples. |
| [Match feasibility](research/match-feasibility.md) | Conversation findings, open questions and evaluation order. |
| [Experiment record](research/experiment-record.md) | Controlled comparisons and evidence to collect during match playback. |
| [Local speech recognition](research/omlx-and-models.md) | oMLX routes, name prompts and model compatibility. |
| [Audio input and live captions](research/audio-and-captions.md) | Capture sources, partial results and latency. |
| [Live transcription correction](research/live-correction-for-prototype.md) | Published work and local measurements for correcting captions with a text model. |
| [Live name hints](research/live-name-hints-for-prototype.md) | alt-ai and oMLX support, name recognition, and copied-list measurements. |
| [Noisy commentary](research/noisy-commentary-for-prototype.md) | Loudness, speech detection, and runaway-reply measurements. |
| [Recognizing football names](research/football-names.md) | Vocabulary support, roster data and accuracy comparisons. |
| [Roster providers](research/roster-providers.md) | Coverage checks, cost, timing and terms for match rosters, and the decision to use Wikipedia. |
| [Live match information sources](research/live-match-info.md) | Sources for scores, events, lineups and live text, and the choice of Highlightly and the Guardian. |
| [Korean translation models](research/korean-translation-models.md) | Local English-to-Korean candidates, licenses, a local test and the next comparison. |
| [Translation settings](research/translation-settings.md) | Temperature, top-k, penalties, context, prompts and reply checks for live translation. |
| [Live caption UX](research/live-caption-ux.md) | macOS 27 Live Captions, other products, reading research and suggestions for P1-M21. |
| [Roadmap](roadmap.md) | Phase order and active phase. |
| [Phase 1](phase-1/phase-1.md) | Milestone themes, status and exit criteria. |
| [Phase 1 historical notes](archive/phase-1/phase-1-historical-notes.md) | Validation exemptions, milestone notes and P1-M1 checklist. |
| [Phase 1 follow-ups](archive/phase-1/phase-1-follow-ups.md) | Archived GUI prototype work after P1-M5, with reference-Mac checks left open. |
| [P1-M17 Software Architecture](phase-1/milestone-17-software-architecture-overview.md) | Scope, decisions and completion evidence for the production design. |
| [P1-M17 Architecture decisions](phase-1/milestone-17-software-architecture-architecture.md) | Research and prototype evidence for the production design. |
| [P1-M18 Additional Research](phase-1/milestone-18-additional-research-overview.md) | Scope and completion evidence for the roster provider research. |
| [P1-M19 Refine Software Architecture](phase-1/milestone-19-refine-software-architecture-overview.md) | Scope and completion evidence for the refined design. |
| [P1-M19 Architecture decisions](phase-1/milestone-19-refine-software-architecture-architecture.md) | What changed from the P1-M17 design, why, and handoffs. |
| [P1-M20 Translation and UX Research](phase-1/milestone-20-translation-and-ux-research-overview.md) | Scope, completion evidence and handoffs for the research. |
| [P1-M21 UX Design](phase-1/milestone-21-ux-design-overview.md) | Scope, completion evidence and handoffs for the UX design. |
| [P1-M21 UX decisions](phase-1/milestone-21-ux-design-architecture.md) | The owner's direction, design choices and Iced constraints. |
| [P1-M22 Additional Research](phase-1/milestone-22-additional-research-overview.md) | Scope, completion evidence and handoffs for the Info panel. |
| [P1-M22 Match info decisions](phase-1/milestone-22-additional-research-architecture.md) | The owner's choices and the design decisions for match info. |
| [P1-M23 Refine UX](phase-1/milestone-23-refine-ux-overview.md) | Scope, completion evidence and handoffs for Match setup and panel dragging. |
| [P1-M23 UX decisions](phase-1/milestone-23-refine-ux-architecture.md) | The owner's choices, design decisions and Iced findings. |
| [P1-M24 Refine UX](phase-1/milestone-24-refine-ux-overview.md) | Scope, completion evidence and handoffs for Status, the More dialog and help buttons. |
| [P1-M24 UX decisions](phase-1/milestone-24-refine-ux-architecture.md) | The owner's choices, what can be measured, and Iced findings. |
| [P1-M33 Scaffolding](phase-1/milestone-33-scaffolding-overview.md) | Scope, completion evidence and handoffs for the first version of the app. |
| [P1-M33 Architecture](phase-1/milestone-33-scaffolding-architecture.md) | Modules, and decisions about Iced, dragging, fonts and icons. |
| [P1-M34 Logging](phase-1/milestone-34-logging-overview.md) | Scope and completion evidence for traces and logs. |
| [P1-M34 Architecture](phase-1/milestone-34-logging-architecture.md) | How logging starts, filters and finishes. |
| [P1-M35 Live Session](phase-1/milestone-35-live-session-overview.md) | Scope and completion evidence. |
| [P1-M35 Architecture](phase-1/milestone-35-live-session-architecture.md) | How a session runs. |
| [P1-M36 Rolling Transcription](phase-1/milestone-36-rolling-transcription-overview.md) | Scope and completion evidence. |
| [P1-M36 Architecture](phase-1/milestone-36-rolling-transcription-architecture.md) | Scheduling, requests and failure rules. |
| [P1-M37 Audio Capture](phase-1/milestone-37-audio-capture-overview.md) | Scope and completion evidence. |
| [P1-M37 Architecture](phase-1/milestone-37-audio-capture-architecture.md) | Capture decisions. |
| [P1-M38 Status Measurements](phase-1/milestone-38-status-measurements-overview.md) | Scope and completion evidence. |
| [P1-M38 Architecture](phase-1/milestone-38-status-measurements-architecture.md) | How measurements reach the screen. |
| [P1-M39 English Caption Qualification](phase-1/milestone-39-english-caption-qualification-overview.md) | Limits, results, and what is needed from the owner. |
| [P1-M39 Architecture](phase-1/milestone-39-english-caption-qualification-architecture.md) | Replay settings and scoring rules. |
| [P1-M40 Settings](phase-1/milestone-40-settings-overview.md) | Scope and completion evidence. |
| [P1-M40 Architecture](phase-1/milestone-40-settings-architecture.md) | How choices are stored and reach a session. |
| [P1-M41 Match Setup](phase-1/milestone-41-match-setup-overview.md) | Scope, checklist and notes. |
| [P1-M41 Architecture](phase-1/milestone-41-match-setup-architecture.md) | Match list, clubs, time zones and HTTPS. |
| [P1-M42 Match Info](phase-1/milestone-42-match-info-overview.md) | Scope, checklist and notes. |
| [P1-M42 Architecture](phase-1/milestone-42-match-info-architecture.md) | Request schedule, delay and Info content. |
| [P1-M43 Live Text](phase-1/milestone-43-live-text-overview.md) | Scope, checklist and notes. |
| [P1-M43 Architecture](phase-1/milestone-43-live-text-architecture.md) | Reading, showing and removing Guardian posts. |
| [P1-M44 Rosters](phase-1/milestone-44-rosters-overview.md) | Scope, checklist and notes. |
| [P1-M44 Architecture](phase-1/milestone-44-rosters-architecture.md) | Wikipedia parser, saved rosters and match sheets. |
| [P1-M45 Name Checking](phase-1/milestone-45-name-checking-overview.md) | Scope, limits, checklist and results. |
| [P1-M45 Architecture](phase-1/milestone-45-name-checking-architecture.md) | Model, acceptance rules and lineups. |
| [P1-M45 Name checking data](../data/p1-m45/README.md) | Saved Wikipedia squads and paired replays. |
| [P1-M46 Korean Translation](phase-1/milestone-46-korean-translation-overview.md) | Scope, limits, checklist and results. |
| [P1-M46 Architecture](phase-1/milestone-46-korean-translation-architecture.md) | Modes, reply checks and the blind review. |
| [P1-M46 Translation data](../data/p1-m46/README.md) | Blind review sheet and paired replays. |
| [P1-M48 UX Finish](phase-1/milestone-48-ux-finish-overview.md) | Scope, shortcuts, limits, checklist and results. |
| [P1-M48 Architecture](phase-1/milestone-48-ux-finish-architecture.md) | Smooth scrolling, shortcut table and order of work. |
| [P1-M49 GUI Polish](phase-1/milestone-49-gui-polish-overview.md) | Scope, decisions, checklist and results. |
| [P1-M49 Architecture](phase-1/milestone-49-gui-polish-architecture.md) | Caption styles, pages and how they are drawn. |
| [P1-M50 SQLite Storage](phase-1/milestone-50-sqlite-storage-overview.md) | Scope, decisions and checklist. |
| [P1-M50 Architecture](phase-1/milestone-50-sqlite-storage-architecture.md) | Tables, import of earlier files and damaged data. |
| [P1-M51 Recordings](phase-1/milestone-51-recordings-overview.md) | Scope, decisions and checklist. |
| [P1-M51 Architecture](phase-1/milestone-51-recordings-architecture.md) | Files, recorder, index and playback. |
| [P1-M64 v1.0.0 Match Trial](phase-1/milestone-64-match-trial-overview.md) | Scope, limits, open questions and checklist. |
| [P1-M64 Architecture](phase-1/milestone-64-match-trial-architecture.md) | Measurements, evidence and how faults are handled. |
| [P1-M64 Execution plan](phase-1/milestone-64-match-trial-execution-plan.md) | Steps, who does each one, and commands. |
| [P1-M47 Voxtral Realtime Decision](archive/phase-1/milestone-47-voxtral-decision-overview.md) | Dropped. The plan for a first check and a comparison. |
| [P1-M47 Architecture](archive/phase-1/milestone-47-voxtral-decision-architecture.md) | Dropped. How the two paths were to be compared. |
| [P1-M10 Voxtral Realtime experiment](archive/phase-1/milestone-10-voxtral-realtime-overview.md) | FP16 and 4-bit transcription results and completion evidence. |
| [P1-M10 Voxtral Realtime experiment design](archive/phase-1/milestone-10-voxtral-realtime-architecture.md) | Audio passage, runner, replay settings and scoring method. |
| [P1-M2 File transcription CLI](archive/phase-1/milestone-02-file-transcription-cli-overview-for-prototype.md) | Archived scope, reference Mac, and acceptance evidence for WAV model evaluation. |
| [P1-M2 File transcription CLI architecture](archive/phase-1/milestone-02-file-transcription-cli-architecture-for-prototype.md) | Command, YAML run config, alt-ai integration, and timed YAML results. |
| [P1-M3 Transcription evaluation](archive/phase-1/milestone-03-transcription-evaluation-overview-for-prototype.md) | Archived scope and acceptance evidence for scoring and live replay. |
| [P1-M3 Transcription evaluation architecture](archive/phase-1/milestone-03-transcription-evaluation-architecture-for-prototype.md) | Validation, comparison, and streaming interfaces. |
| [P1-M4 Match context for file transcription](archive/phase-1/milestone-04-match-context-overview-for-prototype.md) | Scope and acceptance criteria for evaluating match prompts. |
| [P1-M4 Match context architecture](archive/phase-1/milestone-04-match-context-architecture-for-prototype.md) | Roster sources, prompt handling, controlled comparison, and CLI integration. |
| [P1-M4 Full-recording experiments](../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/README.md) | File and realtime transcripts, window timestamps, and roster comparisons across three recordings. |
| [EPL-0001 comparison](../assets/archive/prototype/data/epl-0000/output-text/openai-astra-6.3-high/epl-0001-comparison.md) | All 15 word error rates and the two leading transcripts alongside the ground truth. |
| [EPL-0001 Cohere](../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0001-comparison.md) | Cohere Transcribe 2.0 BF16 compared with the reference. |
| [EPL-0002 Cohere](../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0002-comparison.md) | Cohere Transcribe 2.0 BF16 compared with Astra across 41 windows. |
| [EPL-0003 Cohere](../assets/archive/prototype/data/epl-0000/output-text/cohere-test/epl-0003-comparison.md) | Cohere Transcribe 2.0 BF16 against Astra across 18 windows. |
| [EPL-0001 initial models](../assets/archive/prototype/data/epl-0000/output-text/initial-test/epl-0001-comparison.md) | Qwen 8-bit, Qwen BF16 and Whisper. |
| [EPL-0001 match prompts](../assets/archive/prototype/data/epl-0000/output-text/p1-m4-aston-villa-leeds/epl-0001-comparison.md) | Team names, compact and unrelated rosters, and unprompted runs. |
| [EPL-0001 file and realtime](../assets/archive/prototype/data/epl-0000/output-text/p1-m4-full-recordings/epl-0001-comparison.md) | File prompts, continuous realtime and windowed realtime with and without gain. |
| [P1-M5 Live GUI prototype](archive/phase-1/milestone-05-live-gui-prototype-overview-for-prototype.md) | Archived scope and acceptance evidence for live macOS captions. |
| [P1-M5 Live GUI prototype architecture](archive/phase-1/milestone-05-live-gui-prototype-architecture-for-prototype.md) | Original realtime prototype and validation gate. |
| [P1-M6 Live transcription correction](archive/phase-1/milestone-06-live-correction-overview-for-prototype.md) | Archived scope and acceptance evidence for correction by a second model and the three-column window. |
| [P1-M6 Live transcription correction architecture](archive/phase-1/milestone-06-live-correction-architecture-for-prototype.md) | Request flow, rules for accepting a change, and column layout. |
| [P1-M7 Name hints for live transcription](archive/phase-1/milestone-07-live-name-hints-overview-for-prototype.md) | Archived scope and acceptance evidence for giving names to the transcribing model. |
| [P1-M7 Name hints architecture](archive/phase-1/milestone-07-live-name-hints-architecture-for-prototype.md) | Phrase splitting, uploads, and handling of copied names. |
| [P1-M8 Noisy live commentary](archive/phase-1/milestone-08-noisy-commentary-overview-for-prototype.md) | Archived causes, scope, and acceptance evidence for faint and noisy audio. |
| [Phase 1 changelog](phase-1/changelog.md) | Planning decisions. |
| [development-process.md](development-process.md) | Phases, milestones, IDs (`P1-M17`), definition of done, where plans live, and doc status values. |
| [contribution-guide.md](contribution-guide.md) | Local setup, required validation, and commit message style. |
| [product-behavior-for-prototype.md](archive/prototype/product-behavior-for-prototype.md) | Archived prototype behavior. |
| [UX GUI](ux-gui.md) | Planned windows, panels, layouts, settings, states and shortcuts. |
| [UX information architecture](ux-information-architecture.md) | What each window, screen, panel and Settings page contains. |
| [UX terms](ux-terms.md) | Labels and identifiers for windows, panels, controls, settings, captions and session states. |
| [Prototype decisions](archive/prototype/decisions-for-prototype.md) | Archived tooling, model, and scoring decisions for the CLI and GUI prototypes. |
| [ux-gui-for-prototype.md](archive/prototype/ux-gui-for-prototype.md) | Archived prototype control labels, layout, and live caption interactions. |
