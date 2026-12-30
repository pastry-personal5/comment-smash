# P1-M17 Production software architecture

Status: Done

Comment Smash captures local audio, talks directly to oMLX, and renders a caption history with confirmed captions and a provisional caption. Build the rolling Cohere path first. Qualify native streaming with paired replays before it becomes a production option.

[Milestone overview](milestone-17-software-architecture-overview.md)

## Evidence and decisions

| Evidence | Architecture decision |
|---|---|
| The [strategy review](../research/live-commentary-strategies.md#why-a-faster-model-alone-would-still-leave-captions-late) estimates 5.6 s median and 13.3 s p95 wait **before upload** for the old phrase detector. Cohere's 24.76% pooled WER is from saved 30-second file runs. | Test overlapping Cohere requests during continuous speech. Use the current phrase detector as a comparison baseline and a break hint. Treat both historical numbers as replay evidence. |
| [Direct oMLX file runs](../research/newcastle-manchester-city-highlight-comparison.md#full-highlight) used an identical 19-window highlight. Cohere ran all windows, with 0.23 s median after the first request. The highlight has no designated reference transcript. | Qualify repeated short requests on the reference Mac. Keep final WER and display latency separate from file processing time and word agreement. |
| Both [Voxtral checkpoints](../archive/phase-1/milestone-10-voxtral-realtime-overview.md#results) returned no text on the first match excerpt at original level and with gain. Both emitted text on clean speech and on a [different highlight](../research/newcastle-manchester-city-highlight-comparison.md). | Keep Voxtral 4-bit as a paced realtime comparator. Leave it out of the default path until it passes quiet and noisy match cases, stop and full-session checks. |
| A [fixed roster](../research/live-commentary-strategies.md#3-use-the-roster-to-check-a-disputed-name) can improve individual names and introduce new ones. The installed Voxtral realtime path offers no roster field. | Send no roster with base Cohere or Voxtral. Keep optional match-specific checks downstream and evaluate them independently. |

The owner selected direct local oMLX for new work and approved Cargo, rustfmt, Clippy, tests, a debug build and a separate reference-Mac live check for scaffolding. The [archived prototypes](../../assets/archive/prototype/README.md) remain runnable historical evidence.

## Qualification and handoff

The [software architecture](../software-architecture.md) holds the production design and module contracts. The [qualification protocol](../architecture/qualification.md) defines the paced replay, promotion criteria and reference-Mac checks. The archived measurements support the implementation order and leave performance qualification to future work.

P1-M21 uses the [presentation contract](../architecture/caption-assembly.md#presentation-contract) and [draft UX terms](../ux-terms.md) to design how viewers distinguish confirmed, provisional and unconfirmed captions, understand an interrupted session, and recover after an audio source or service error. The UX milestone owns the layout, visible labels and interactions.

For Phase 1 v1.0.0, P1-M21 also designs the Korean translation control, including the **From transcription** and **After correction** modes, the name checking prerequisite for **After correction**, and the presentation of Korean captions with their English source. Select and qualify a local translation model during implementation. [Translation contract](../architecture/caption-assembly.md#optional-korean-translation) · [Release qualification](../architecture/qualification.md#translation-qualification)

The [implementation order](../software-architecture.md#implementation-order) covers the paced replay and direct oMLX path. P1-M33 builds only the window and panels. A stub replay can verify snapshot ordering, loss of overlap, late replies and Stop before the reference-Mac capture check. Use the [approved validation gate](../contribution-guide.md#required-validation) for scaffolding and collect model promotion evidence under the separate [qualification protocol](../architecture/qualification.md).
