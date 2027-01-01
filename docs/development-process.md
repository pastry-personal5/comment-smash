# Development process

Status: Active

Work is organized into numbered phases and milestones. General documentation rules are in [AGENTS.md](../AGENTS.md).

## Structure and status

- A **phase** is a product increment with a goal and exit criteria. Status: `Planned`, `Active`, or `Done`.
- A **milestone** is a small, verifiable step that fits one reviewable change or short series. Numbering restarts per phase. Status: `Planned`, `Active`, `Done`, or `Dropped`.
- IDs use `P<phase>-M<milestone>` (for example, `P1-M17`).
- Keep one active phase and follow its milestones in order unless its plan says otherwise.
- Phase and milestone numbers may change. Update IDs, filenames, and links together. Mark a dropped milestone `Dropped` with a one-line reason.

## Definition of done

[Phase 1](archive/phase-1/phase-1-historical-notes.md#milestone-notes) exempts P1-M1, P1-M17, P1-M18, P1-M19, P1-M20, P1-M21, P1-M22, P1-M23, and P1-M24 from step 2.

A milestone is done when:

1. Its completion checklist is checked with acceptance evidence.
2. The [validation gate](contribution-guide.md#required-validation) passes.
3. Affected docs and its phase-doc status are updated in the same change.

A phase is done when every milestone is `Done` or `Dropped` and its exit criteria hold.

## Plan files

Create a phase directory when planning that phase.

| File | Purpose |
|---|---|
| `docs/roadmap.md` | All phases with ID, title, status, and phase-doc link; the sole authority for the active phase. |
| `docs/phase-N/phase-N.md` | Phase goal, exit criteria, and brief milestone entries. |
| `docs/phase-N/milestone-NN-<theme>-overview.md` | Milestone goal, in/out scope, and completion checklist. |
| `docs/phase-N/milestone-NN-<theme>-architecture.md` | Affected modules, interfaces, approach, and sequencing. |
| `docs/phase-N/milestone-NN-<theme>-execution-plan.md` | Optional. Steps in order, who does each one, and commands. |
| `docs/phase-N/changelog.md` | Reverse-chronological decisions and plan changes not clear from commits. |

`N` is the phase number. `NN` is the zero-padded milestone number matching its ID; `<theme>` is kebab-case. For GUI and CLI prototype plans, append `-for-prototype` after `-overview` or `-architecture` in all filename templates. Do not use a generic `phase.md` filename.

Keep phase-doc milestone entries short:

```markdown
# Phase 1: <title>

Status: Active
Goal: <one sentence>

## Exit criteria
- <observable outcome>

## Milestones

### P1-M1: <title>
Status: Done
Goal: <one sentence>
Plan: [overview](milestone-01-<theme>-overview.md), [architecture](milestone-01-<theme>-architecture.md)
Notes: <optional decisions or links>
```

Before implementation, create and link `milestone-NN-<theme>-overview.md` and `milestone-NN-<theme>-architecture.md`. Resolve any related "Undecided" item in `AGENTS.md` first.

Record owner decisions, departures from the architecture plan, decided open questions, and reordered/dropped milestones in `changelog.md`:

```markdown
# Phase 1 changelog

Status: Active

## Entries

- 2026-09-28 — <who> — <what changed and why; optional link>
```

## UX design workflow

Apply the milestone planning sequence to UX work. In the milestone overview, identify the user tasks and screens in scope and write observable acceptance criteria. In the architecture plan, describe the affected interface structure, behavior and system constraints. Record the order of design, review and verification steps in the plan so another contributor can follow them.

Use the product specification for user goals and scope. Keep the UX design in three complementary documents.

| File | Responsibility |
|---|---|
| [ux-information-architecture.md](ux-information-architecture.md) | What each window or surface contains and how components are grouped. |
| [ux-terms.md](ux-terms.md) | Canonical component names and their code-facing identifiers. Use the same names in visible labels and accessibility names. |
| [ux-gui.md](ux-gui.md) | Layout and interaction behavior. Keep current behavior and owner-approved planned behavior in separate sections. |

Review the flow against the milestone checklist, including loading, empty, error and recovery states where relevant. Check that control names and component placement agree across the UX documents. Update the current-behavior section when the interface ships, and record decisions in the phase changelog.

## Document lifecycle

- Other docs use `Draft`, `Proposal`, `Active`, `Superseded by <link>`, or `Archived`. Proposals are not decisions.
- Keep milestone overviews and architecture plans in place until the owner explicitly approves archiving them. This also applies when moving a completed phase directory.
- Follow the [archive rules](../AGENTS.md#documentation) and update all incoming and outgoing links.
- Record resolved open questions under "Decided" in `AGENTS.md`.
