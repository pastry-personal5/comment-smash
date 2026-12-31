# P1-M20 Translation and UX Research

Status: Done

Research local English-to-Korean translation models and their settings, and how existing live caption products work, to prepare for P1-M21 and the translation model choice.

## Scope

In scope: candidate models and licenses, model settings such as context, temperature and top-k, local tests of Hy-MT3-7B and Qwen4 through oMLX, and live caption UX in macOS 27 Golden Gate and other products.

Out of scope: choosing the model for the owner, designing the layout, and application code.

The owner exempted this milestone from [tests and other automated validation](../archive/phase-1/phase-1-historical-notes.md#milestone-notes).

## Completion checklist

- [x] Compare translation models by Korean evidence, size, license and fit with the installed oMLX. [Models](../research/korean-translation-models.md)
- [x] Explain the settings and recommend starting values. [Settings](../research/translation-settings.md)
- [x] Compare Hy-MT3-7B, downloaded by the owner, with Qwen4 on saved commentary, including the effect on transcription. [Local test](../research/korean-translation-models.md#local-test)
- [x] Review live caption UX in macOS 27 and other products, with suggestions for P1-M21. [UX research](../research/live-caption-ux.md)
- [x] State what was not confirmed in each document.
- [x] Update the documentation index, contributor rules and phase records, and check relative links.

## Handoff

- **Translation work:** build on Hy-MT3-7B, which the owner chose, and complete the [remaining checks](../research/korean-translation-models.md#remaining-checks).
- **P1-M21:** answer the [UX questions](../research/live-caption-ux.md#questions-for-the-owner) before drawing the layout.
- **Roster work:** add [Korean names](../architecture/rosters-and-storage.md#korean-names) from Korean Wikipedia, as the owner decided.
