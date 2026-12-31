# P1-M19 Refine Software Architecture

Status: Done

Make the production design easier to change and maintain, and add the missing roster, persistent storage, trace and log components.

[Architecture plan](milestone-19-refine-software-architecture-architecture.md)

## Scope

In scope: layers and dependency rules, component responsibilities, ports, the roster library and its storage, and traces and logs with one-day retention.

Out of scope: application code, new dependencies, UX layout and labels, the translation model, and changes to the v1.0.0 features.

The owner exempted this milestone from [tests and other automated validation](../archive/phase-1/phase-1-historical-notes.md#milestone-notes).

## Completion checklist

- [x] Define layers, allowed dependencies and the single place that wires adapters. [Layers](../software-architecture.md#layers)
- [x] Narrow the session coordinator and let recognizers be swapped without changing it. [Ports](../software-architecture.md#ports)
- [x] State the maintainability rules and show where likely changes land. [Rules](../software-architecture.md#maintainability-rules) · [Changes](../software-architecture.md#where-changes-land)
- [x] Specify roster components, freshness, failure handling and persistent storage. [Rosters and storage](../architecture/rosters-and-storage.md)
- [x] Specify traces, logs, excluded content, automatic rotation and one-day retention. [Traces and logs](../architecture/logging.md)
- [x] Update the affected contracts, product privacy section, contributor rules, documentation index and phase records.
- [x] Check relative links and heading anchors in the changed documents.
