# AGENTS.md

Instructions for contributors and AI coding agents. This is the single source of agent instructions; `CLAUDE.md` imports it with `@AGENTS.md`.

## Project

`Comment Smash`: A macOS app that turns live English football commentary into captions.

Project slug is `comment-smash`.

See [README.md](README.md) for the overview and [docs/product-spec.md](docs/product-spec.md) for product scope. Setup and contribution rules are in [docs/contribution-guide.md](docs/contribution-guide.md); other docs are indexed at [docs/README.md](docs/README.md).

## Agent workflow

- Work only on a clear task in the active milestone. Read its plans, relevant design docs, and applicable "Undecided" items first.
- Before implementation, add a verifiable completion checklist to the milestone overview. Check items only when evidence exists.
- Keep implementation, tests, and affected docs together. A milestone is done only when its checklist is complete and the [validation gate](docs/contribution-guide.md#required-validation) passes where required. If a command cannot run, leave its item unchecked and report the blocker.
- Ask before building on an undecided item, changing dependencies or build tools, deleting user data, or broadly restructuring the repository. Other work within the approved task and milestone may proceed.
- Use the Peekaboo skills when a task needs to see or operate the running app. Ask the owner before taking control of the foreground mouse and keyboard.
- Follow the active phase and milestone order in `docs/roadmap.md` unless the phase plan says otherwise.

## Decided — ask before changing

- **AI connector:** Connect directly to local oMLX for new work. Use direct file requests for rolling Cohere. A realtime WebSocket adapter is not part of v1.0.0. The viewer sets the host, port and key in Settings, and the host can only be this Mac. When no key is saved there, use `config.ai_backend.omlx.api_key` from the ignored `config/global_config.yaml`. Keep credentials out of logs and version control. [Production architecture](docs/software-architecture.md)
- **Build and validation:** Use Cargo, rustfmt, Clippy, tests and a debug build, plus a separate reference-Mac live check for applicable work. The `Makefile` wraps these commands. [Commands and exemptions](docs/contribution-guide.md#required-validation)
- **Technical stack:** Rust with Iced for the GUI and Tokio for async work. Enable Iced's `tokio` feature.
- **Product scope:** [product-spec.md](docs/product-spec.md) defines v1.0.0.
- **Interaction model:** Use one main window with a tinted left sidebar for Transcribe, Status and Recordings, and a gear at its bottom right for Settings. Settings and Match setup are resizable dialogs inside the main window, 1200 × 700 at first. Status has Overall and Problems pages and is in v1.0.0. Match setup opens at launch and from the toolbar, never from Transcribe. Auto-correction is edited there before Start, in dialogs opened with **Advanced**. Its **Quick Edit** opens two fixed dialogs side by side, which close together. **No match** is the first row of the match list, and the default when the app selects no match. Panels move between cells by dragging their headers. More opens a dialog, and bitmap help buttons explain labels that need it. English, Corrected English, Korean and Info are separate panels that can be docked in a grid, floated as windows or hidden. Never mix Korean and English in one panel. VoiceOver is not in v1.0.0. Follow [ux-gui.md](docs/ux-gui.md) and the labels in [ux-terms.md](docs/ux-terms.md).
- **External services:** Match roster requests to Wikipedia, match list requests to Highlightly, and Match info requests to Highlightly and the Guardian are the only external traffic. The match list loads whenever Match setup needs it, including at launch. Match info is off by default. Send audio, captions and translation text only to local oMLX. [Privacy and data](docs/product-spec.md#privacy-and-data)
- **Roster provider:** Use Wikipedia club pages for v1.0.0 squads and managers, including cup and European opponents. Send the project URL from the ignored local config as the User-Agent contact. [Decision and constraints](docs/research/roster-providers.md#decision) · [Wikipedia source](docs/architecture/rosters-and-storage.md#wikipedia-source)
- **Match info providers:** Use Highlightly's free plan for the match list, scores, events, lineups and statistics, and the Guardian's API for live text. Resolve `config.info.highlightly.api_key` and `config.info.guardian.api_key` from the ignored local config. From P1-M41, a Highlightly key saved in Settings comes first. Never send Guardian posts to a model, alter them or save them. Do not fetch BBC content; the app only opens BBC Sport in the browser. [Research](docs/research/live-match-info.md) · [Design](docs/architecture/match-info.md)
- **Logging libraries:** Use `tracing`, `tracing-subscriber` and `tracing-appender`. [Traces and logs](docs/architecture/logging.md#libraries)
- **Storage:** Keep settings, auto-correction entries and fetched squads in one SQLite database through `rusqlite`, linked to the SQLite of macOS. Keys typed in Settings stay in private files of their own. Change the schema only by adding an upgrade step. When **Record** is on, save the audio, captions and translations in the ignored `data/recordings/`, one folder each, and index them in the database. Never save keys, Guardian posts or Match info there. [Recordings](docs/architecture/rosters-and-storage.md#recordings) · [Database](docs/architecture/rosters-and-storage.md#database)
- **Translation model:** Use Hy-MT3-7B, 8-bit, through local oMLX for Korean translation. Take Korean player and manager names from Korean Wikipedia titles. [Evidence and remaining checks](docs/research/korean-translation-models.md) · [Korean names](docs/architecture/rosters-and-storage.md#korean-names)
- **License:** Apache-2.0 for all project code.

## Undecided — ask before building

None.

## Environment

- macOS 27.2.1 on the reference system, an Apple M5 Max with 128 GB of unified memory.
- Xcode with the macOS SDK and command-line tools.

## Code conventions

- Keep audio capture and transcription outside the UI and update visible captions on the UI thread.
- Follow the [layers](docs/software-architecture.md#layers) and [maintainability rules](docs/software-architecture.md#maintainability-rules).
- Keep the content excluded by the [log rules](docs/architecture/logging.md#logs) out of traces and logs. Logs rotate automatically and last one day.

## Dependencies

Approved dependencies must have licenses compatible with Apache-2.0.

## Documentation

- `README.md` is user-facing. `AGENTS.md` holds contributor rules. `docs/` holds plans and design, and `docs/archive/` holds inactive docs. `assets/archive/prototype/` holds the runnable prototypes and their evaluation data.
- Use lowercase kebab-case filenames. End GUI and CLI prototype document filenames with `-for-prototype.md`. Start each doc with a title, `Status:` line, and one- to three-sentence summary.
- Add every doc to [docs/README.md](docs/README.md). Follow [docs/development-process.md](docs/development-process.md) for phase and milestone plans.
- Update affected docs with code. Update `README.md` for user-visible changes and this file for tooling, commands, or decisions.
- Link instead of copying facts.
- Obtain explicit owner approval before moving any milestone overview or architecture plan into the archive, including as part of a phase directory. Completion alone does not grant approval.
- When archiving completed or superseded docs, update status, `git mv` them under `docs/archive/` (milestone plans in `docs/archive/phase-N/`, prototype docs in `docs/archive/prototype/`), and fix links. Archived docs are not maintained.

## Token efficiency

- Skip build/dependency output (`target/`, `build/`), lockfiles, `LICENSE`, and `docs/archive/` unless needed. Search with `git grep` or `rg`.
- Start at `docs/README.md` and read only relevant docs or sections.
- Keep logs short with quiet flags or filtering. Run affected tests while iterating and the full gate once at the end.
- Consult only the needed dependency source/module for API details.
- Make targeted edits; inspect `git diff --stat` before a full diff.
- Reply with concise summaries, not raw logs.
