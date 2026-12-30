# UX information architecture

Status: Active

This document lists what each window and screen contains and how the parts are grouped. Layout and interaction are in [ux-gui.md](ux-gui.md), and names are in [ux-terms.md](ux-terms.md). The app has no interface yet, so this is the planned structure from P1-M21.

## Windows

| Window | How many | Contains |
|---|---|---|
| Main window | One | Main sidebar and the selected screen |
| Floating panel | None to three | One caption panel each |

## Structure

```text
Main window
├── Main sidebar
│   ├── Transcribe
│   └── Settings
├── Transcribe screen
│   ├── Toolbar: Start/Stop, status, Audio source, Match, panel buttons, Layout, More
│   ├── Message bar (only when something needs attention)
│   └── Panel grid, one to four cells
│       ├── English
│       ├── Corrected English
│       └── Korean
└── Settings screen
    ├── Settings sidebar
    │   ├── General
    │   ├── Transcribe
    │   ├── Name checking
    │   └── Translate
    └── Selected page
Floating panel: English, Corrected English or Korean
```

## Caption panels

Each panel shows one kind of text. Korean never shares a panel with English, although the panels can sit side by side in the grid.

| Panel | Contains |
|---|---|
| English | Original English: confirmed, provisional and unconfirmed captions |
| Corrected English | Confirmed captions after name checking, with changed names marked |
| Korean | Korean captions only |

A panel is in one of three places: docked in a grid cell, floating in its own window, or hidden. It is never in two places at once.

## Where each choice lives

| Place | Choices | Why there |
|---|---|---|
| Toolbar | Start, Stop, Audio source, Match, visible panels, Layout | Used around every match |
| More menu | Name checking, Korean translation, Caption size, Show times, Reset layout | Changed now and then |
| Settings | Models, request and translation settings, appearance, oMLX status, logs | Rarely changed |

Each choice has one home, so no setting appears in two places.

## Settings pages

| Page | Contents |
|---|---|
| General | Appearance, oMLX status with **Check again**, logs with **Show in Finder** |
| Transcribe | Transcription model, Audio in each request, Send a request every, Restore |
| Name checking | Name checking model, Restore |
| Translate | Translation model status, Earlier captions sent, Temperature, Top-p, Top-k, Repetition penalty, Longest reply, Restore |
