# P1-M17 Software Architecture

Status: Done

Design the production path from macOS audio capture to live football captions. Use the archived prototype and saved experiments to decide which paths to build first and what future evidence can change that order.

## Scope

Deliver the [software architecture](../software-architecture.md), close the connector and tooling decisions, and define inputs to P1-M18 UX and P1-M19 scaffolding. P1-M17 delivers design. Model qualification, implementation, and reference-Mac acceptance follow in subsequent work.

## Completion checklist

- [x] Trace capture, segmentation, transcription, caption updates and correction to the prototype and research. Explain why to test rolling Cohere first and when to qualify Voxtral.
- [x] Specify production module boundaries and contracts for audio, caption updates, backpressure, Stop, partial failure and restart.
- [x] Record the approved direct oMLX policy and Cargo validation gate in the contributor and phase records.
- [x] Specify the comparison fixtures, controls, metrics and promotion criteria. Separate archived measurements from future live acceptance.
- [x] Link the architecture, record handoffs to P1-M18 and P1-M19, and update the phase status. The [planning exemption](phase-1.md#milestones) applies.

## Completion evidence

- The [evidence table](milestone-17-software-architecture-architecture.md#evidence-and-decisions) connects the archived caption pipeline, phrase delay estimate and mixed Voxtral results to the implementation order.
- The [module contracts](../software-architecture.md#module-boundaries) and [recognition flow](../architecture/recognition-and-omlx.md#rolling-window-scheduling) specify buffer bounds, update ordering, stable text, recovery and Stop.
- The owner's direct oMLX and Cargo decisions are recorded in the [phase changelog](changelog.md) and [contributor rules](../../AGENTS.md#decided--ask-before-changing).
- The [qualification and handoff](milestone-17-software-architecture-architecture.md#qualification-and-handoff) separates the captured evidence from future paced replay, reference-Mac acceptance and scaffolding. P1-M17 is exempt from builds and tests.
