# AGENTS.md

Instructions for contributors and AI coding agents. This is the single source of agent instructions; `CLAUDE.md` imports it with `@AGENTS.md`.

## Project

`Comment Smash`: A macOS app that listens to audio and displays a streaming transcription, using a predefined vocabulary of football player and manager names to improve recognition.

Project slug is `comment-smash`.

Stack: Rust with Iced and Tokio.

See [README.md](README.md) for the overview and [docs/archive/prototype/product-behavior-for-prototype.md](docs/archive/prototype/product-behavior-for-prototype.md) for product scope. Setup and contribution rules are in [docs/contribution-guide.md](docs/contribution-guide.md); other docs are indexed at [docs/README.md](docs/README.md).

## Agent workflow

- Work only on a clear task in the active milestone. Read its plans, relevant design docs, and applicable "Undecided" items first.
- Before implementation, add a verifiable completion checklist to the milestone overview. Check items only when evidence exists.
- Keep implementation, tests, and affected docs together. A milestone is done only when its checklist is complete and the [validation gate](docs/contribution-guide.md#required-validation) passes where required. If a command cannot run, leave its item unchecked and report the blocker.
- Ask before building on an undecided item, changing dependencies or build tools, deleting user data, or broadly restructuring the repository. Other work within the approved task and milestone may proceed.
- Follow the active phase and milestone order in `docs/roadmap.md` unless the phase plan says otherwise. Create the roadmap when planning the first phase.

## Decided — ask before changing

- **AI connector:** Connect directly to local oMLX for new work. Use direct file requests for rolling Cohere. Qualify Voxtral with paced replay before enabling a direct realtime WebSocket adapter. Resolve `config.ai_backend.omlx.api_key` from the ignored `config/global_config.yaml` at runtime. Keep credentials out of logs and version control. [Production architecture](docs/software-architecture.md)

- **Build and validation:** Use Cargo, rustfmt, Clippy, tests and a debug build, plus a separate reference-Mac live check for applicable work. [Phase 1](docs/phase-1/phase-1.md) exempts P1-M1, P1-M17, and P1-M18 from the automated gate. [Commands](docs/contribution-guide.md#required-validation)
- **P1-M2 CLI:** Use Cargo, clap, and the [approved CLI validation commands](docs/archive/phase-1/milestone-02-file-transcription-cli-architecture-for-prototype.md#evaluation-and-validation). Use stock alt-ai 6.4.0 or later for file transcription, read run settings from YAML, reject unsupported controls, and report approximate chunk boundaries.
- **P1-M4 scoring:** Use [`error-rates`](assets/archive/prototype/README.md#rank-transcripts-by-word-error-rate) with the [designated ground truth](docs/archive/phase-1/milestone-04-match-context-architecture-for-prototype.md#ground-truth-scoring) for transcript accuracy.

- **P1-M5 GUI prototype:** Use Cargo, Iced with Tokio, CPAL, and oMLX through alt-ai. Default to `cohere-transcribe-2.0-bf16` and let users pick from oMLX's speech-to-text catalog. Follow the [prototype validation plan](docs/archive/phase-1/milestone-05-live-gui-prototype-architecture-for-prototype.md#validation).
- **Prototype GUI phrase uploads:** Send each phrase through alt-ai file transcription without a roster prompt. The [P1-M6 correction model](docs/archive/phase-1/milestone-06-live-correction-architecture-for-prototype.md) receives the match names when enabled.
- **P1-M6 prototype correction:** The archived prototype used opt-in alt-ai one-shot text requests with oMLX `Qwen4-35B-A3B-oQ6e-mtp` and the [prototype acceptance rules](docs/archive/phase-1/milestone-06-live-correction-architecture-for-prototype.md#acceptance-rules). The production correction path follows the [production architecture](docs/architecture/caption-assembly.md#optional-name-checking).
- **Technical stack:** Rust with Iced for the GUI and Tokio for async work. Enable Iced's `tokio` feature.
- **Product scope:** [product-behavior-for-prototype.md](docs/archive/prototype/product-behavior-for-prototype.md).
- **Interaction model:** [ux-gui-for-prototype.md](docs/archive/prototype/ux-gui-for-prototype.md). Use the control labels and layout defined there.
- **License:** Apache-2.0 for all project code.
- **Process:** numbered phases contain numbered milestones; milestone numbering restarts per phase. IDs use `P1-M17`. See [docs/development-process.md](docs/development-process.md).

## Environment

- macOS 27.2.1 on the reference system, an Apple M5 Max with 128 GB of unified memory.
- Xcode with the macOS SDK and command-line tools.
- The archived CLI and P1-M5 prototype use Cargo. Their [Makefile](assets/archive/prototype/Makefile) runs the P1-M5 automated gate with `make -C assets/archive/prototype check`. The [main app gate](docs/contribution-guide.md#required-validation) starts with scaffolding.

## Code conventions

- Keep audio capture and transcription outside the UI and update visible captions on the UI thread.

## Dependencies

Approved dependencies must have licenses compatible with Apache-2.0.

## Documentation

- `README.md` is user-facing. `AGENTS.md` holds contributor rules. `docs/` holds plans and design, and `docs/archive/` holds inactive docs. `assets/archive/prototype/` holds the runnable prototypes and their evaluation data.
- Use lowercase kebab-case filenames. End GUI and CLI prototype document filenames with `-for-prototype.md`. Start each doc with a title, `Status:` line, and one- to three-sentence summary.
- Add every doc to [docs/README.md](docs/README.md). Follow [docs/development-process.md](docs/development-process.md) for phase and milestone plans.
- Update affected docs with code. Update `README.md` for user-visible changes and this file for tooling, commands, or decisions.
- Link instead of copying facts.
- Obtain explicit owner approval before moving any milestone overview or architecture plan into the archive, including as part of a phase directory. Completion alone does not grant approval.
- When archiving completed or superseded docs, update status, `git mv` them under `docs/archive/` (completed phase directories go under `docs/archive/phases/`), and fix links. Archived docs are not maintained.

## Token efficiency

- Skip build/dependency output (`target/`, `build/`), lockfiles, `LICENSE`, and `docs/archive/` unless needed. Search with `git grep` or `rg`.
- Start at `docs/README.md` and read only relevant docs or sections.
- Keep logs short with quiet flags or filtering. Run affected tests while iterating and the full gate once at the end.
- Consult only the needed dependency source/module for API details.
- Make targeted edits; inspect `git diff --stat` before a full diff.
- Reply with concise summaries, not raw logs.
