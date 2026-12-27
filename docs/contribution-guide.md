# Contribution Guide

Status: Active

How to set up `Comment Smash`, validate a change, write commit messages, and open a pull request.

## Setup and development

Comment Smash targets macOS and uses Rust with Iced and Tokio. The CLI and P1-M5 prototype use Cargo. Later GUI build tooling is [undecided](../AGENTS.md#undecided--ask-before-inventing).

For the CLI on the reference Mac, [Cargo.toml](../Cargo.toml) points at the local alt-ai checkout. Set `COMMENT_SMASH_ALT_AI_REVISION` at build time to the Git revision of the checkout when it is clean. Builds without that provenance field report a null revision. Use the repository root as the CLI working directory so it can locate the ignored credential config.

## Required validation

[Phase 1](phase-1/phase-1.md) exempts P1-M1, P1-M17, and P1-M18 from automated validation. The [P1-M2 CLI plan](phase-1/milestone-02-file-transcription-cli-architecture.md#evaluation-and-validation) records the approved Cargo checks and reference Mac acceptance run for the CLI. Use the [P1-M5 prototype gate](phase-1/milestone-05-live-gui-prototype-architecture.md#validation) for the GUI prototype. Confirm the app-wide validation gate before scaffolding begins in P1-M19.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org):
`<type>[(scope)]: <imperative summary>`. Keep the lowercase title at most 50
characters with no period. Use a short body only to explain why.

Keep each commit focused. Example:

    feat(parser): add support for nested lists

    Nested list items were flattened into a single level. Keep the nesting
    so the parsed document matches the source.

## Pull requests

TBD
