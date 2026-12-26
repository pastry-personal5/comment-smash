# Contribution Guide

Status: Active

How to set up `Comment Smash`, validate a change, write commit messages, and open a pull request.

## Setup and development

- macOS 27.2.1 on the reference system, an Apple M5 Max with 128 GB of unified memory.
- Xcode with the macOS SDK and command-line tools.
- XcodeGen, swift-format, and SwiftLint.
- The Xcode build and test commands require the project specification and app and test targets to be added first. Generate the project before running them.

```sh
xcodegen generate                                                                                            # generate CommentSmash.xcodeproj from project.yml
xcodebuild -project CommentSmash.xcodeproj -scheme CommentSmash -destination 'platform=macOS' build  # build the macOS app
xcodebuild -project CommentSmash.xcodeproj -scheme CommentSmash -destination 'platform=macOS' test   # run the XCTest suite
swift-format format --in-place --recursive .                                                                 # format Swift sources
swift-format lint --strict --recursive .                                                                     # check Swift formatting
swiftlint lint --strict                                                                                      # lint Swift sources and fail on warnings
```

## Required validation

Before opening a pull request, run the full checks from the repository root:

```sh
swift-format lint --strict --recursive .
swiftlint lint --strict
xcodebuild -project CommentSmash.xcodeproj -scheme CommentSmash -destination 'platform=macOS' test
```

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
