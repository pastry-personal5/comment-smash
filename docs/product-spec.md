# Product specification

Status: Active

Comment Smash is a macOS app that turns live English football commentary into captions, so the viewer can follow a match by reading. This document sets the v1.0.0 scope. The [software architecture](software-architecture.md) describes how it works.

## Viewer and setting

v1.0.0 is for the project owner, watching matches on the [reference Mac](../AGENTS.md#environment) with local oMLX and its models already set up. A typical match plays in a browser on the Mac, with picture and sound going to a TV or home theatre. Capture must leave that playback unchanged.

Captions appear in a normal, resizable window on another display or beside the video. English, corrected English and Korean each have their own panel, which can sit in the main window or float as a separate window. An optional Info panel shows the score, events, lineups, statistics and live text. [Layout](ux-gui.md)

## What the viewer can do

1. In **Match setup**, choose a match from today's list, choose two clubs, or go without. The list groups matches by competition and shows each kickoff in the viewer's time and the stadium's.
2. Choose **System audio** or **Microphone**. System audio is the main use, and microphone is secondary.
3. Choose a transcription model from those oMLX offers, or keep the default.
4. Optionally turn on **Name checking**.
5. Optionally turn on **Korean translation**, from the transcription or after correction.
6. Optionally turn on **Match info** for the score, events, lineups, statistics and live text.
7. Press **Start**, read captions as play unfolds, and scroll back through the session's history.
8. Press **Stop**. The app finishes the captions it can and keeps them on screen.

The app remembers these choices and the panel layout for the next launch. The match is chosen again each time, with the last clubs or match-sheet file [offered when the list cannot load](ux-gui.md#match-setup). It does not start a session by itself.

A **Status** screen shows response times, model speed, web requests used and recent problems, during a session or without one.

A Settings dialog holds [choices that rarely change](ux-information-architecture.md#settings-pages), such as models and translation settings. [UX terms](ux-terms.md) holds the labels.

## Behavior

### English captions

- The newest text can still change. Confirmed text keeps its wording and order.
- The viewer can tell confirmed, provisional and unconfirmed captions apart. The Simple [caption style](ux-gui.md#caption-styles) leaves provisional words out.
- Old captions [clear automatically](ux-gui.md#clearing-captions) unless the viewer turns this off.
- English captions take priority. Name checking and translation never delay or block them.
- A failed audio source or service gives a reason and leaves existing captions readable.

### Match rosters and name checking

- Name checking is off on first launch and uses the roster chosen before Start.
- The viewer chooses a match or two clubs, and the app fetches their current squads and managers from [Wikipedia](research/roster-providers.md#decision). With Match info on, names come from the [matchday lineup](architecture/rosters-and-storage.md#matchday-lineup) once it is published.
- For cup and European matches, the app looks for the opponent's squad on Wikipedia too. If it finds none, name checking is off for that match.
- The app credits Wikipedia and links to the source pages and the license.
- The viewer can load a local match-sheet YAML file instead, for example when the provider is unavailable or its roster is missing or wrong.
- Without a roster, name checking is unavailable and the app says why. English captions and translation from the transcription still work.
- The viewer can save [auto-correction entries](ux-gui.md#auto-correction) for each team, from English to corrected English, from English to Korean, and for Korean words to replace in translations. English ones work with name checking on or off, and change only before Start.
- The original English stays accessible when a name is corrected.

### Korean translation

- Translation is off on first launch. Korean captions keep the order of their English sources, and the viewer can match each one to its source across panels and windows.
- **From transcription** translates the original English, after the viewer's own auto-corrections. **After correction** requires name checking.
- With a match roster, Korean captions use the [Korean Wikipedia spelling](architecture/rosters-and-storage.md#korean-names) of a name when there is one. Other names are spelled by the translation model.
- The viewer can save the Korean spelling of a word for each team. It goes to the translation model as an instruction and takes the place of the Wikipedia spelling.
- If a translation fails, the app marks it unavailable and English captions continue.

### Match info

- Match info is off on first launch. It covers the chosen match, or today's match between two clubs chosen by hand, from [Highlightly's free plan](research/live-match-info.md#decision).
- The Info panel shows the score and minute, kickoff and approximate start and end times, events, statistics, league table, recent form, match details, and lineups with the starting formation.
- The free plan covers about one match a day. The score can be a few minutes old, and the panel shows when it was last updated.
- The viewer can delay Info so it does not reveal a goal before the video does.
- Live text shows posts from the Guardian's live blog, when the match has one. They stay in English and are never sent to a model. A button opens BBC Sport in the browser.
- If Match info fails, captions carry on.

### Status

- Status covers transcription, name checking and Korean translation: the latest response time, averages for the last 1, 3 and 15 minutes, and speed.
- It shows how many of the day's Highlightly and Guardian requests are used, and oMLX's state.
- Problems are counted for the last 15 minutes and listed as text. The viewer can clear the list.
- Status sends nothing to the web, and a failure in it never affects captions. [Status measurements](architecture/status.md)

## Privacy and data

- Audio, captions and translation text go only to the local oMLX service.
- The app contacts Wikipedia for rosters, Highlightly for the match list whenever Match setup needs it, and Highlightly and the Guardian for Match info when it is on. It contacts no other external service. Requests never include audio, captions or translations.
- Captions stay in memory until the next Start or until the app quits. Audio, captions and translations are saved on the Mac only while **Record** is on, which is off at first launch. [Recordings](architecture/rosters-and-storage.md#recordings)
- Match info stays in memory and is fetched again after a relaunch.
- Status measurements and the problem list stay in memory until the app quits. They hold no captions, player names or scores.
- Fetched club rosters, the viewer's settings and auto-correction entries are [kept on the Mac](architecture/rosters-and-storage.md#persistent-storage).
- Diagnostic logs stay on the Mac for [about one day](architecture/logging.md#rotation-and-retention) and never contain audio, caption text or player names.

## Out of scope for v1.0.0

- Guided setup, installers, notarization and support for other Macs
- An overlay on the video or an always-on-top caption strip
- VoiceOver support
- Exporting, searching or editing recorded sessions
- A roster editor in the app
- Commentary in languages other than English, and translation into languages other than Korean
- Cloud transcription, correction or translation

## Release decision

The owner decides whether v1.0.0 is ready after watching matches with it. [Qualification measurements](architecture/qualification.md) inform that decision and guide the choice of recognition path. No accuracy or latency figure is a release requirement.

## Undecided

None.
