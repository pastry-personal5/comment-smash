# Documentation index

Status: Active

This index lists the design and process docs, one line each. Read only the doc you need. The rules for writing docs are in [AGENTS.md](../AGENTS.md) under "Documentation".

| Doc | What it covers |
|-----|----------------|
| [Football commentary model review](research/model-review.md) | Reopened P1-M1 model rankings, evidence and roster settings. |
| [Match feasibility](research/match-feasibility.md) | Conversation findings, open questions and evaluation order. |
| [Experiment record](research/experiment-record.md) | Controlled comparisons and evidence to collect during match playback. |
| [Local speech recognition](research/omlx-and-models.md) | oMLX routes, name prompts and model compatibility. |
| [Audio input and live captions](research/audio-and-captions.md) | Capture sources, partial results and latency. |
| [Live transcription correction](research/live-correction.md) | Published work and local measurements for correcting captions with a text model. |
| [Live name hints](research/live-name-hints.md) | alt-ai and oMLX support, name recognition, and copied-list measurements. |
| [Noisy commentary](research/noisy-commentary.md) | Loudness, speech detection, and runaway-reply measurements. |
| [Recognizing football names](research/football-names.md) | Vocabulary support, roster data and accuracy comparisons. |
| [Roadmap](roadmap.md) | Phase order and active phase. |
| [Phase 1](phase-1/phase-1.md) | Milestone themes and validation requirements. |
| [P1-M2 File transcription CLI](archive/milestone-02-file-transcription-cli-overview.md) | Archived scope, reference Mac, and acceptance evidence for WAV model evaluation. |
| [P1-M2 File transcription CLI architecture](phase-1/milestone-02-file-transcription-cli-architecture.md) | Command, YAML run config, alt-ai integration, and timed YAML results. |
| [P1-M3 Transcription evaluation](archive/milestone-03-transcription-evaluation-overview.md) | Archived scope and acceptance evidence for scoring and live replay. |
| [P1-M3 Transcription evaluation architecture](phase-1/milestone-03-transcription-evaluation-architecture.md) | Validation, comparison, and streaming interfaces. |
| [P1-M4 Match context for file transcription](phase-1/milestone-04-match-context-overview.md) | Scope and acceptance criteria for evaluating match prompts. |
| [P1-M4 Match context architecture](phase-1/milestone-04-match-context-architecture.md) | Roster sources, prompt handling, controlled comparison, and proposed CLI integration. |
| [P1-M4 Full-recording experiments](../data/epl-0000/output-text/p1-m4-full-recordings/README.md) | File and realtime transcripts, window timestamps, and roster comparisons across three recordings. |
| [EPL-0001 comparison](../data/epl-0000/output-text/openai-astra-6.3-high/epl-0001-comparison.md) | All 15 word error rates and the two leading transcripts alongside the ground truth. |
| [EPL-0001 Cohere](../data/epl-0000/output-text/cohere-test/epl-0001-comparison.md) | Cohere Transcribe 2.0 BF16 compared with the reference. |
| [EPL-0002 Cohere](../data/epl-0000/output-text/cohere-test/epl-0002-comparison.md) | Cohere Transcribe 2.0 BF16 compared with Astra across 41 windows. |
| [EPL-0003 Cohere](../data/epl-0000/output-text/cohere-test/epl-0003-comparison.md) | Cohere Transcribe 2.0 BF16 against Astra across 18 windows. |
| [EPL-0001 initial models](../data/epl-0000/output-text/initial-test/epl-0001-comparison.md) | Qwen 8-bit, Qwen BF16 and Whisper. |
| [EPL-0001 match prompts](../data/epl-0000/output-text/p1-m4-aston-villa-leeds/epl-0001-comparison.md) | Team names, compact and unrelated rosters, and unprompted runs. |
| [EPL-0001 file and realtime](../data/epl-0000/output-text/p1-m4-full-recordings/epl-0001-comparison.md) | File prompts, continuous realtime and windowed realtime with and without gain. |
| [P1-M5 Live GUI prototype](archive/milestone-05-live-gui-prototype-overview.md) | Archived scope and acceptance evidence for live macOS captions. |
| [P1-M5 Live GUI prototype architecture](phase-1/milestone-05-live-gui-prototype-architecture.md) | Audio capture, realtime API, and verification. |
| [P1-M6 Live transcription correction](archive/milestone-06-live-correction-overview.md) | Archived scope and acceptance evidence for correction by a second model and the three-column window. |
| [P1-M6 Live transcription correction architecture](phase-1/milestone-06-live-correction-architecture.md) | Request flow, rules for accepting a change, and column layout. |
| [P1-M7 Name hints for live transcription](archive/milestone-07-live-name-hints-overview.md) | Archived scope and acceptance evidence for giving names to the transcribing model. |
| [P1-M7 Name hints architecture](phase-1/milestone-07-live-name-hints-architecture.md) | Phrase splitting, uploads, and handling of copied names. |
| [P1-M8 Noisy live commentary](archive/milestone-08-noisy-commentary-overview.md) | Archived causes, scope, and acceptance evidence for faint and noisy audio. |
| [Phase 1 changelog](phase-1/changelog.md) | Planning decisions. |
| [development-process.md](development-process.md) | Phases, milestones, IDs (`P1-M17`), definition of done, where plans live, and doc status values. |
| [contribution-guide.md](contribution-guide.md) | Local setup, required validation, commit message style, and pull request conventions. |
| [product-behavior.md](product-behavior.md) | Product scope: what the app does and what it deliberately does not do. |
| [ux-terms.md](ux-terms.md) | Canonical component names for UI text, with their code-facing identifiers. |
| [ux-information-architecture.md](ux-information-architecture.md) | The Standard Layout: how the app's components contain one another. |
| [ux-gui.md](ux-gui.md) | Current interface and owner-approved GUI behavior, with planned behavior kept separate. |
