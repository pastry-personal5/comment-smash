# P1-M46 Korean Translation

Status: Planned

Show each confirmed English caption in Korean, in its own panel. [Architecture](milestone-46-korean-translation-architecture.md)

Design: [Korean translation](../architecture/caption-assembly.md#optional-korean-translation) · [Translation settings](../research/translation-settings.md)

## Scope

In scope: both translation modes, the Korean panel, the Translate settings page, Korean names, reply checks, measurements in Status, and qualification.

Out of scope: a choice of translation model, other languages, and cloud translation.

## Completion checklist

- [ ] Tests cover the English sent in each mode, including when a name check changes, keeps or cannot finish a caption.
- [ ] Tests cover each reply check, and late, failed, slow and out-of-order replies.
- [ ] Tests cover Stop and a restart with translations outstanding. No caption is left as “Translating…”.
- [ ] Tests show that only names in the caption are sent, and that earlier captions are sent in English only.
- [ ] English captions, their timing and the length of Stop are the same with translation off and on, in paired replays.
- [ ] The same commentary was replayed with **Off**, **From transcription** and **After correction**.
- [ ] The owner completed the blind review, and the results are recorded.
- [ ] Hy-MT3, Qwen4 and Cohere ran together for a full match, with delay and memory recorded.
- [ ] Both modes worked in a live session on the reference Mac.
- [ ] `make check` passes, and affected docs are updated.
- [ ] The owner reviewed the result.

## Needed from the owner

- [ ] Fill in the blind review sheet.
- [ ] Decide whether Hy-MT3 stays, if it fails the review.
