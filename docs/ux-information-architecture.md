# UX information architecture

Status: Active

This document lists what each window and screen contains and how the parts are grouped. Layout and interaction are in [ux-gui.md](ux-gui.md), and names are in [ux-terms.md](ux-terms.md). The app has no interface yet, so this is the planned structure from P1-M21 to P1-M23.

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
│   └── Settings
├── Transcribe screen: Match setup, or the captions view
│   ├── Match setup
│   │   ├── Match list, grouped by competition
│   │   ├── Choose clubs, Load match sheet, No match
│   │   ├── Squad status and credits
│   │   ├── Audio source, Name checking, Korean translation, Match info
│   │   └── Back to captions, Start
│   ├── Toolbar: Start/Stop, status, Audio source, Match, panel buttons, Layout, More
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
└── Settings screen
    ├── Settings sidebar
    │   ├── General
    │   ├── Transcribe
    │   ├── Name checking
    │   └── Translate
    └── Selected page
Floating panel: English, Corrected English, Korean or Info
```

## Match setup

Shown before a session, in place of the toolbar and panel grid. [Behavior](ux-gui.md#match-setup)

| Part | Contains |
|---|---|
| Heading | Today's date and time on the Mac, and **Refresh** |
| Match list | For each match: clubs, Your time, Stadium time and status, under a heading for its competition. Never a score. |
| Other ways to choose | **Choose clubs…**, **Load match sheet…**, **No match**, and **Last used** when the list cannot load |
| Squads | Fetch time, **Refresh squads**, names in use, Wikipedia credits, and **Change…** for an opponent outside the Premier League |
| Session settings | Audio source, Name checking, Korean translation, Match info |
| Actions | **Back to captions** and **Start** |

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

## Panel places

Every panel is in one of three places: docked in a grid cell, floating in its own window, or hidden. It is never in two places at once.

## Where each choice lives

| Place | Choices | Why there |
|---|---|---|
| Match setup | Match, Audio source, Name checking, Korean translation, Match info, Start | Checked before a session |
| Toolbar | Start, Stop, Audio source, Match, visible panels, Layout | Used around every match |
| More menu | Name checking, Korean translation, Match info, Info delay, Caption size, Show times, Reset layout | Changed now and then |
| Settings | Models, request and translation settings, appearance, oMLX status, logs | Rarely changed |

Audio source, Name checking, Korean translation and Match info appear in Match setup and again in the toolbar or More. Each is one setting shown twice. The match itself is chosen only in Match setup, and every Settings choice appears only there.

## Settings pages

| Page | Contents |
|---|---|
| General | Appearance, oMLX status with **Check again**, logs with **Show in Finder** |
| Transcribe | Transcription model, Audio in each request, Send a request every, Restore |
| Name checking | Name checking model, Restore |
| Translate | Translation model status, Earlier captions sent, Temperature, Top-p, Top-k, Repetition penalty, Longest reply, Restore |
