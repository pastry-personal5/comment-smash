# AGENTS.md

Instructions for contributors and AI coding agents. This is the single source of agent instructions; `CLAUDE.md` imports it with `@AGENTS.md`.

## Project

`Comment Smash`: A macOS app that listens to audio and displays a streaming transcription, using a predefined vocabulary of football player and manager names to improve recognition.

Project slug is `comment-smash`.

Stack: Swift and SwiftUI with XcodeGen.

See [README.md](README.md) for the overview and [docs/product-behavior.md](docs/product-behavior.md) for product scope. Setup and contribution rules are in [docs/contribution-guide.md](docs/contribution-guide.md); other docs are indexed at [docs/README.md](docs/README.md).

## Agent workflow

- Work only on a clear task in the active milestone. Read its plans, relevant design docs, and applicable "Undecided" items first.
- Before implementation, add a verifiable completion checklist to the milestone overview. Check items only when evidence exists.
- Keep implementation, tests, and affected docs together. A milestone is done only when its checklist is complete and the gate passes: `swift-format lint --strict --recursive .`, `swiftlint lint --strict`, and `xcodebuild -project CommentSmash.xcodeproj -scheme CommentSmash -destination 'platform=macOS' test`. If a command cannot run, leave its item unchecked and report the blocker.
- Ask before building on an undecided item, changing dependencies or build tools, deleting user data, or broadly restructuring the repository. Other work within the approved task and milestone may proceed.
- Follow the active phase and milestone order in `docs/roadmap.md` unless the phase plan says otherwise. Create the roadmap when planning the first phase.

## Decided — ask before changing

- **Technical stack:** Swift and SwiftUI with XcodeGen.
- **Product scope:** [product-behavior.md](docs/product-behavior.md).
- **Interaction model:** [ux-gui.md](docs/ux-gui.md). Component vocabulary is in [ux-terms.md](docs/ux-terms.md) and the layout containment model in [ux-information-architecture.md](docs/ux-information-architecture.md).
- **License:** Apache-2.0 for all project code.
- **Process:** numbered phases contain numbered milestones; milestone numbering restarts per phase. IDs use `P1-M2`. See [docs/development-process.md](docs/development-process.md).

## Undecided — ask before inventing

Nothing yet. Add open product and architecture questions here.

## Environment

- macOS 27.2.1 on the reference system, an Apple M5 Max with 128 GB of unified memory.
- Xcode with the macOS SDK and command-line tools.
- XcodeGen, swift-format, and SwiftLint.
- The Xcode build and test commands require the project specification and app and test targets to be added first. Generate the project before running them.

## Commands

```sh
xcodegen generate                                                                                            # generate CommentSmash.xcodeproj from project.yml
xcodebuild -project CommentSmash.xcodeproj -scheme CommentSmash -destination 'platform=macOS' build  # build the macOS app
xcodebuild -project CommentSmash.xcodeproj -scheme CommentSmash -destination 'platform=macOS' test   # run the XCTest suite
swift-format format --in-place --recursive .                                                                 # format Swift sources
swift-format lint --strict --recursive .                                                                     # check Swift formatting
swiftlint lint --strict                                                                                      # lint Swift sources and fail on warnings
```

## Code conventions

- Keep the XcodeGen project specification in version control and regenerate the Xcode project from it.
- Keep audio capture and transcription outside SwiftUI views, and update visible captions on the main actor.
- Run swift-format and fix SwiftLint warnings before submitting changes.

## Dependencies

Approved dependencies must have licenses compatible with Apache-2.0.

## Documentation

- `README.md` is user-facing; `AGENTS.md` holds contributor rules; `docs/` holds plans and design; `docs/archive/` holds inactive docs.
- Use lowercase kebab-case filenames. Start each doc with a title, `Status:` line, and one- to three-sentence summary.
- Add every doc to [docs/README.md](docs/README.md). Follow [docs/development-process.md](docs/development-process.md) for phase and milestone plans.
- Update affected docs with code. Update `README.md` for user-visible changes and this file for tooling, commands, or decisions.
- Link instead of copying facts.
- Archive completed or superseded docs: update status, `git mv` them under `docs/archive/` (completed phase directories go under `docs/archive/phases/`), and fix links. Archived docs are not maintained.

## Token efficiency

- Skip build/dependency output (`.build/`, `build/`, `DerivedData/`, `CommentSmash.xcodeproj/`), lockfiles, `LICENSE`, and `docs/archive/` unless needed. Search with `git grep` or `rg`.
- Start at `docs/README.md` and read only relevant docs or sections.
- Keep logs short with quiet flags or filtering. Run affected tests while iterating and the full gate once at the end.
- Consult only the needed dependency source/module for API details.
- Make targeted edits; inspect `git diff --stat` before a full diff.
- Reply with concise summaries, not raw logs.
