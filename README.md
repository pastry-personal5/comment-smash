# Comment Smash

Comment Smash is a macOS app in development that turns football commentary into live captions and uses player and manager names to improve recognition.

Korean captions are off until you turn them on in More (⋯). They are translated from English transcription or from English text after name checking. [Translation design](docs/architecture/caption-assembly.md#optional-korean-translation)

Before a session, you can pick the match from a list of the day's games. The list needs a free [Highlightly](https://highlightly.net) key, entered in Settings, which the gear in the sidebar opens. The app then gets both squads from Wikipedia, or reads a match sheet of your own. [Match setup design](docs/ux-gui.md#match-setup)

Optional name checking corrects misheard player and manager names in a panel of its own, and leaves the original English as it is. You can also save your own corrections and Korean spellings for each team, next to a list of its squad. [Name checking design](docs/architecture/caption-assembly.md#optional-name-checking)

An optional Info panel shows the score, match events, lineups and statistics from Highlightly, and live text from the Guardian. It can stay behind the web by up to two minutes, so it does not give goals away. [Match info design](docs/architecture/match-info.md)

Captions can look simple, traditional or vivid, with names and big moments in color. Old captions clear by themselves every two minutes, which you can change or turn off in Settings → Appearance. [Caption design](docs/ux-gui.md#captions)

Turn on Record to save a session’s audio, captions and translations on your Mac. The Recordings screen lists them, and plays the audio next to its captions. [Recordings design](docs/ux-gui.md#recordings)

A Status screen shows response times, transcription speed and recent problems. [Status design](docs/ux-gui.md#status)

The app shows live English captions using oMLX on the same Mac. It can also check player names against the squads, and translate captions into Korean. Run `make run` on a Mac with Rust and Xcode installed. [Setup](docs/contribution-guide.md#setup-and-development)

- [Product specification](docs/product-spec.md) for v1.0.0
- [Roadmap](docs/roadmap.md), [production architecture](docs/software-architecture.md) and [design documentation](docs/README.md)
- [Archived prototypes](assets/archive/prototype/README.md) with instructions for running the live GUI and file transcription CLI
- [Contribution guide](docs/contribution-guide.md)

Licensed under [Apache-2.0](LICENSE).
