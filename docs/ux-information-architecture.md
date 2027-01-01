# UX information architecture

Status: Active

This document lists what each window and screen contains and how the parts are grouped. Layout and interaction are in [ux-gui.md](ux-gui.md), and names are in [ux-terms.md](ux-terms.md). This is the structure planned in P1-M21 to P1-M24. [What is built so far](ux-gui.md#current-behavior)

## Windows

| Window | How many | Contains |
|---|---|---|
| Main window | One | Main sidebar and the selected screen |
| Floating panel | None to four | One panel each |

## Structure

```text
Main window
├── Main sidebar
│   ├── Transcribe
│   ├── Status, with a count of new problems
│   ├── Recordings
│   └── Gear at the bottom right, which opens Settings
├── Transcribe screen: the captions view
│   ├── Toolbar: Start/Stop, status, Audio source, Record, Match, panel buttons, Layout, More
│   ├── More dialog (only when opened)
│   ├── Message bar (only when something needs attention)
│   └── Panel grid, one to four cells
│       ├── English
│       ├── Corrected English
│       ├── Korean
│       └── Info: match strip
│           ├── Match data tab, with the Info sidebar:
│           │   Lineups, Events, Statistics,
│           │   Table, Form, Match details
│           └── Live text tab
├── Status screen
│   ├── Status sidebar
│   │   ├── Overall
│   │   └── Problems
│   └── Cards of the selected page
├── Recordings screen
│   ├── Recordings card: the list, and the size of all recordings
│   ├── Player card: Play or Pause, position
│   ├── Captions card: a column for each language
│   └── Details card: models, Show in Finder, Delete
├── Delete recording dialog (only when opened)
├── Match setup dialog (only when opened)
│   ├── Home and away teams, competition and kickoff
│   ├── Choose clubs card: Choose clubs, Load match sheet, Last used
│   ├── Today's matches card: No match, match list grouped by competition
│   ├── Squads card: squad status, credits, Refresh squads
│   │   └── Advanced squad settings dialog
│   │       ├── Edit auto-correction dialog: a tab for each team,
│   │       │   English → Corrected English, English → Korean
│   │       │   └── Quick Edit: Squad names dialog and
│   │       │       Quick Edit auto-correction dialog, side by side
│   │       └── Show Korean pages
│   ├── Session settings card:
│   │   Audio source, Name checking, Korean translation, Match info,
│   │   Record
│   └── Done, Start
├── Saved data was damaged dialog (only at launch, over Match setup)
└── Settings dialog (only when opened)
    ├── Settings sidebar
    │   ├── General
    │   ├── Appearance
    │   ├── Transcribe
    │   ├── Name checking
    │   ├── Translate
    │   └── Keyboard Shortcuts
    ├── Cards of the selected page
    └── Done
Floating panel: English, Corrected English, Korean or Info
```

## Match setup

A dialog shown before a session, over the captions view. [Behavior](ux-gui.md#match-setup)

| Part | Contains |
|---|---|
| Heading | Today's date and time on the Mac |
| Teams | Home and away teams in large text, with the competition and kickoff |
| Match list | **No match** first, and **Refresh**. For each match: clubs, Your time, Stadium time and status, under a heading for its competition. Never a score. |
| Choose clubs | **Choose clubs…**, **Load match sheet…**, and **Last used** when the list cannot load |
| Squads | Fetch time, **Refresh squads**, names in use, Wikipedia credits, and **Change…** for an opponent outside the Premier League. **Advanced** opens [auto-correction](ux-gui.md#auto-correction) and the Korean pages. |
| Session settings | Audio source, Name checking, Korean translation, Match info |
| Actions | **Done** and **Start** |

## Caption panels

Each panel shows one kind of text. Korean never shares a panel with English, although the panels can sit side by side in the grid.

| Panel | Contains |
|---|---|
| English | Original English: confirmed, provisional and unconfirmed captions |
| Corrected English | Confirmed captions after name checking, with changed names marked |
| Korean | Korean captions only |

## Info panel

Info shows match information from the web. It is not a caption panel, so web text and captions never share a panel. It has one tab for each source. The Match data tab has its own sidebar.

| Part | Contains |
|---|---|
| Match strip | Clubs, score, minute or match state, kickoff, approximate start and end times. Always visible. |
| Match data › Lineups | Each club's starting formation, starters by row, and substitutes |
| Match data › Events | Goals, penalties, cards, substitutions and VAR decisions, newest first |
| Match data › Statistics | Both clubs' figures side by side, such as possession, shots and corners |
| Match data › Table | The league table, with both clubs marked |
| Match data › Form | Each club's last five results and the last games between them |
| Match data › Match details | Competition and round, venue, referee and weather |
| Live text | The Guardian blog's headline, byline and link, its posts, newest first, the copyright notice and the “Powered by The Guardian” logo |
| Footer | Last update time, the source's credit and **Open BBC Sport** |

## Status pages

| Page | Cards |
|---|---|
| Overall | Session, Web requests, Response time, Speed, oMLX, Problems |
| Problems | Problems (the same card), Problem list with **Clear** |

| Card | Contains |
|---|---|
| Session | State, elapsed time, match, audio source |
| Web requests | Used and limit for Highlightly and the Guardian, and Wikipedia requests in this run |
| Response time | Latest, 1, 3 and 15 minutes, for transcription, name checking and Korean translation |
| Speed | Transcription against real time; name checking and translation in tokens per second |
| oMLX | Readiness, version, loaded models, memory, **Check again** |
| Problems | Counts for the last 15 minutes: Failed, Missed audio, Not checked, No Korean |
| Problem list | Time, source and message of each problem |

## Panel places

Every panel is in one of three places: docked in a grid cell, floating in its own window, or hidden. It is never in two places at once.

## Where each choice lives

| Place | Choices | Why there |
|---|---|---|
| Match setup | Match, Audio source, Name checking, Korean translation, Match info, Start | Checked before a session |
| Toolbar | Start, Stop, Audio source, Match, visible panels, Layout | Used around every match |
| More dialog | Name checking, Korean translation, Match info, Info delay, Caption size, Show times, Reset layout | Changed now and then |
| Settings | Models, request and translation settings, appearance, oMLX status, logs | Rarely changed |

Status holds no settings. Its only actions are **Check again** and **Clear**.

Audio source, Name checking, Korean translation and Match info appear in Match setup and again in the toolbar or More. Each is one setting shown twice. The match itself is chosen only in Match setup, and every Settings choice appears only there. oMLX readiness and **Check again** appear in both Settings → General and Status.

## Settings pages

| Page | Contents |
|---|---|
| General | Ask before quitting during a session, oMLX status with **Check again**, oMLX host, port and API key with **Save and test** and **Remove key**, logs with **Show in Finder**, Restore |
| Appearance | Appearance, Caption style, Name colors, Clear captions automatically, Clear every, Restore |
| Transcribe | Transcription model, Audio in each request, Send a request every, Restore |
| Name checking | Name checking model, Restore |
| Translate | Translation model status, Earlier captions sent, Temperature, Top-p, Top-k, Repetition penalty, Longest reply, Restore |
| Keyboard Shortcuts | A list of every shortcut, to read only |
