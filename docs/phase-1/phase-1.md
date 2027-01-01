# Phase 1: Foundations

Status: Active

Take Comment Smash from research, model evaluation, architecture and UX design through scaffolding to a complete v1.0.0.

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
| P1-M33 | [Scaffolding](milestone-33-scaffolding-overview.md) ([architecture](milestone-33-scaffolding-architecture.md)) | Done |
| P1-M34 | [Logging](milestone-34-logging-overview.md) ([architecture](milestone-34-logging-architecture.md)) | Active |
| P1-M35 | [Live Session](milestone-35-live-session-overview.md) ([architecture](milestone-35-live-session-architecture.md)) | Active |
| P1-M36 | [Rolling Transcription](milestone-36-rolling-transcription-overview.md) ([architecture](milestone-36-rolling-transcription-architecture.md)) | Active |
| P1-M37 | [Audio Capture](milestone-37-audio-capture-overview.md) ([architecture](milestone-37-audio-capture-architecture.md)) | Active |
| P1-M38 | [Status Measurements](milestone-38-status-measurements-overview.md) ([architecture](milestone-38-status-measurements-architecture.md)) | Active |
| P1-M39 | [English Caption Qualification](milestone-39-english-caption-qualification-overview.md) ([architecture](milestone-39-english-caption-qualification-architecture.md)): accuracy, delay and the default window | Done |
| P1-M40 | [Settings](milestone-40-settings-overview.md) ([architecture](milestone-40-settings-architecture.md)): General and Transcribe pages, the oMLX connection, and saved choices | Active |
| P1-M41 | [Match Setup](milestone-41-match-setup-overview.md) ([architecture](milestone-41-match-setup-architecture.md)): the day's match list and choosing clubs | Active |
| P1-M42 | [Match Info](milestone-42-match-info-overview.md) ([architecture](milestone-42-match-info-architecture.md)): score, events, lineups, statistics and viewing delay | Active |
| P1-M43 | [Live Text](milestone-43-live-text-overview.md) ([architecture](milestone-43-live-text-architecture.md)): Guardian posts and the BBC Sport button | Active |
| P1-M44 | [Rosters](milestone-44-rosters-overview.md) ([architecture](milestone-44-rosters-architecture.md)): Wikipedia squads, Korean names and match-sheet files | Done |
| P1-M45 | [Name Checking](milestone-45-name-checking-overview.md) ([architecture](milestone-45-name-checking-architecture.md)): model choice and its Settings page, corrected captions and matchday lineups | Done |
| P1-M46 | [Korean Translation](milestone-46-korean-translation-overview.md) ([architecture](milestone-46-korean-translation-architecture.md)): both translation modes, the Translate settings page and their qualification | Active |
| P1-M47 | [Voxtral Realtime Decision](../archive/phase-1/milestone-47-voxtral-decision-overview.md): the owner chose to stay with Cohere without testing it further | Dropped |
| P1-M48 | [UX Finish](milestone-48-ux-finish-overview.md) ([architecture](milestone-48-ux-finish-architecture.md)): final shortcuts, smooth scrolling and leftover window issues | Done |
| P1-M49 | [GUI Polish](milestone-49-gui-polish-overview.md) ([architecture](milestone-49-gui-polish-architecture.md)): caption styles, clearing old captions, transitions, dialogs, the sidebar and auto-correction | Done |
| P1-M50 | [SQLite Storage](milestone-50-sqlite-storage-overview.md) ([architecture](milestone-50-sqlite-storage-architecture.md)): settings, auto-correction entries and squads in one database | Done |
| P1-M51 | [Recordings](milestone-51-recordings-overview.md) ([architecture](milestone-51-recordings-architecture.md)): saving audio, captions and translations, and a screen to browse them | Planned |
| P1-M64 | v1.0.0 Match Trial: finish the [deferred capture checks](milestone-37-audio-capture-overview.md#completion-checklist), finish the [deferred Settings checks](milestone-40-settings-overview.md#completion-checklist), follow the live match moved from P1-M39, run a full match with [name checking](milestone-45-name-checking-overview.md) and [Korean translation](milestone-46-korean-translation-overview.md) on and record delay and memory, finish the [checks moved from P1-M46 and P1-M48](#checks-that-need-the-owner), watch full matches, then the owner decides on release | Planned |

P1-M64 is a theme only. It gets its overview and architecture plan before work on it starts.

### Checks that need the owner

On 2026-12-31 the owner moved every check in P1-M46 to P1-M48 that the owner must run to P1-M64. Those milestones can be done without them. Approving limits and reviewing results stay where they are.

- [P1-M46](milestone-46-korean-translation-overview.md#moved-to-p1-m64): the blind Korean review was done on 2027-01-01 and [missed its limit](milestone-46-korean-translation-overview.md#blind-review). Hy-MT3 stays, with a fix. The owner exempted a [second review](milestone-46-korean-translation-overview.md#second-review).
- [P1-M48](milestone-48-ux-finish-overview.md#moved-to-p1-m64): shortcuts, clicks, quitting, Reduce Motion and scrolling by hand.

Historical validation exemptions, milestone notes and the P1-M1 checklist are in the [historical notes](../archive/phase-1/phase-1-historical-notes.md).

## Exit criteria

All milestones are done or dropped, the file transcription CLI has been exercised on the reference Mac, the app passes the standard gate, and the owner has made the [v1.0.0 release decision](../product-spec.md#release-decision).
