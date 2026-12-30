# Prototype decisions

Status: Archived

These decisions governed the file transcription CLI and the live GUI prototype, and were moved here from [AGENTS.md](../../../AGENTS.md). P1-M4 was dropped. Current decisions stay in AGENTS.md.

- **P1-M2 CLI:** Use Cargo, clap, and the [approved CLI validation commands](../phase-1/milestone-02-file-transcription-cli-architecture-for-prototype.md#evaluation-and-validation). Use stock alt-ai 6.4.0 or later for file transcription, read run settings from YAML, reject unsupported controls, and report approximate chunk boundaries.
- **P1-M4 scoring:** Use [`error-rates`](../../../assets/archive/prototype/README.md#rank-transcripts-by-word-error-rate) with the [designated ground truth](../phase-1/milestone-04-match-context-architecture-for-prototype.md#ground-truth-scoring) for transcript accuracy.
- **P1-M5 GUI prototype:** Use Cargo, Iced with Tokio, CPAL, and oMLX through alt-ai. Default to `cohere-transcribe-2.0-bf16` and let users pick from oMLX's speech-to-text catalog. Follow the [prototype validation plan](../phase-1/milestone-05-live-gui-prototype-architecture-for-prototype.md#validation).
- **Prototype GUI phrase uploads:** Send each phrase through alt-ai file transcription without a roster prompt. The [P1-M6 correction model](../phase-1/milestone-06-live-correction-architecture-for-prototype.md) receives the match names when enabled.
- **P1-M6 prototype correction:** The archived prototype used opt-in alt-ai one-shot text requests with oMLX `Qwen4-35B-A3B-oQ6e-mtp` and the [prototype acceptance rules](../phase-1/milestone-06-live-correction-architecture-for-prototype.md#acceptance-rules). The production correction path follows the [production architecture](../../architecture/caption-assembly.md#optional-name-checking).
- The archived CLI and P1-M5 prototype use Cargo. Their [Makefile](../../../assets/archive/prototype/Makefile) runs the P1-M5 automated gate with `make -C assets/archive/prototype check`. The [main app gate](../../contribution-guide.md#required-validation) starts with scaffolding.
