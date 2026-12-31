# Comment Smash

Comment Smash is a macOS app in development that turns football commentary into live captions and uses player and manager names to improve recognition.

Version 1.0.0 is planned to offer opt-in Korean captions translated from English transcription or from English text after name checking. [Translation design](docs/architecture/caption-assembly.md#optional-korean-translation)

Before a session, you will be able to pick the match from a list of the day's games. [Match setup design](docs/ux-gui.md#match-setup)

An optional Info panel is planned to show the score, match events, lineups and live text from web services. [Match info design](docs/architecture/match-info.md)

A Status screen shows response times, transcription speed and recent problems. Web requests will follow. [Status design](docs/ux-gui.md#status)

The app shows live English captions using oMLX on the same Mac. Corrected English, Korean and Info still show sample content. Run `cargo run` on a Mac with Rust and Xcode installed. [Setup](docs/contribution-guide.md#setup-and-development)

- [Product specification](docs/product-spec.md) for v1.0.0
- [Roadmap](docs/roadmap.md), [production architecture](docs/software-architecture.md) and [design documentation](docs/README.md)
- [Archived prototypes](assets/archive/prototype/README.md) with instructions for running the live GUI and file transcription CLI
- [Contribution guide](docs/contribution-guide.md)

Licensed under [Apache-2.0](LICENSE).
