# UX GUI

Status: Active

This document describes layout and interaction. What each window contains is in [ux-information-architecture.md](ux-information-architecture.md), names are in [ux-terms.md](ux-terms.md), and scope is in [product-spec.md](product-spec.md).

## Current behavior

None. The main app has no interface yet.

## Planned behavior for v1.0.0

Designed in [P1-M21](phase-1/milestone-21-ux-design-overview.md), which records the owner's review.

### Main window

- Opens at 1500 × 900, or at the size and position last used. The minimum is 800 × 500.
- The main sidebar is on the left, with **Transcribe** and **Settings**. Transcribe is selected at launch.
- Switching screens never affects a running session.
- Closing the main window quits the app. During a session it asks first: **Stop and quit** or **Cancel**.

### Toolbar

One row, in this order:

1. **Start**, which becomes **Stop** during a session.
2. Status: a dot, the state in words and the elapsed time.
3. **Audio source**: System audio or Microphone.
4. **Match**: shows the two clubs, the match sheet's name or **Choose match**.
5. Three panel buttons: **English**, **Corrected**, **Korean**. Each shows or hides its panel.
6. **Layout**.
7. **More** (⋯): quick settings.

Session settings are fixed at Start. During a session, Audio source, Match, Name checking, Korean translation and the Settings pages for transcription, name checking and translation are disabled, with a line saying they can change after Stop. Panels, layout, caption size, times and appearance can change at any time.

### Layouts

| Layout | Columns × rows |
|---|---|
| Single | 1 × 1 |
| 2 columns | 2 × 1 |
| 3 columns | 3 × 1 |
| 2 rows | 1 × 2 |
| 3 rows | 1 × 3 |
| 2 by 2 | 2 × 2 |

- The menu shows a small picture of each layout. A layout with fewer cells than docked panels is dimmed.
- Cells are equal in size. An empty cell says that a panel can be docked there.
- Showing or docking a panel uses its last cell, or the first empty one. If none is empty, the grid grows to 2 or 3 columns, or to 2 or 3 rows if the current layout has more than one row.
- Hiding or floating a panel leaves its cell empty. The viewer decides when to choose a smaller layout.

### Moving panels

Each panel header has the panel's name and three buttons: **Move to next cell**, **Open in its own window** and **Hide**. Dragging a header onto another cell also moves the panel. If that cell is occupied, the two panels swap.

A floating panel is an ordinary macOS window. It can go on any display, be resized, and be covered by other windows. Its **Dock** button returns it to the grid. Closing it hides the panel, and showing the panel again reopens it in the same place. If its display is gone, it opens on the main display.

Hiding a panel does not stop its work, so its captions are complete when it is shown again. Turning on Name checking or Korean translation shows the matching panel. Turning it off hides that panel.

### Captions

- New captions appear at the bottom of the panel. The panel follows them while the viewer is at the bottom.
- Scrolling up stops following. A **Latest** button returns to the newest caption.
- Confirmed text never moves or changes. Provisional text is dimmer and ends with “…”. An unconfirmed caption is marked “(not confirmed)”. None of these relies on color alone.
- A gap in the audio appears as a thin line with a short label, in every panel.
- Each caption starts with its elapsed time. The same time appears in every panel, so captions can be matched even when the panels are in different windows. **Show times** turns this off.
- Clicking a caption highlights it in every panel and scrolls the other panels to it. Clicking again clears the highlight. Panels do not otherwise scroll together.
- Korean lines break between words.
- Scrolling is short and smooth. With Reduce Motion on in macOS, it jumps instead.

**Corrected English** adds a caption when its name check finishes, in transcript order. Changed names are underlined. If a check cannot complete, the original English appears with “Not checked”.

**Korean** adds a place for each confirmed caption at once, showing “Translating…”, so late replies never push text around. If translation fails, that place says “Translation unavailable”.

### Match

The Match button opens a panel with:

- two club lists, which cannot hold the same club
- the date and time the squads were fetched, and **Refresh**
- **Load match sheet…**, which replaces both clubs, and **No match**
- a credit linking to each Wikipedia page and the license

Name checking needs a match. With none chosen, its switch is off and says “Choose a match first”. **After correction** needs Name checking and is disabled without it. Turning off Name checking or choosing No match changes After correction to Off.

### Settings

The Settings screen fills the same 1500 × 900 window and has its own sidebar: General, Transcribe, Name checking and Translate. [Contents](ux-information-architecture.md#settings-pages)

- Changes are saved as they are made. There is no Save button.
- Each setting has a one-line explanation. **Restore** returns that page to the recommended values.
- Values come from a short list of choices, so an invalid value cannot be entered.

| Setting | Choices | Recommended |
|---|---|---|
| Audio in each request | 6 or 12 seconds | 6 seconds |
| Send a request every | 1 or 2 seconds | 1 second |
| Earlier captions sent | 0, 1, 2, 3 | 3 |
| Temperature | 0, 0.3, 0.7 | 0 |
| Top-p | 0.6, 0.8, 1.0 | 0.6 |
| Top-k | 20, 40, Off | 20 |
| Repetition penalty | 1.0, 1.05, 1.1 | 1.05 |
| Longest reply | 100, 200, 400 tokens | 200 tokens |

Top-p and Top-k are disabled at temperature 0, where they have no effect. [Evidence for the translation values](research/translation-settings.md)

The Translate page shows the translation model and whether it is ready, without a choice of model, because the prompt is written for Hy-MT3-7B.

### States and messages

Problems that need attention appear in the message bar under the toolbar. It says what happened and what to do. Captions stay readable below it.

| Situation | What the viewer sees |
|---|---|
| First launch | English panel only, Single layout, name checking and translation off. “Play the match, then press Start. Captions appear here.” |
| Later launch | Restored choices, layout and floating panels. The app waits for Start. |
| Starting | Status “Starting”. Stop cancels. |
| Listening, no speech | Status stays “Listening” and the time keeps running. |
| Finishing | Status “Finishing”. The button is disabled until the last captions arrive. |
| Stopped | Status “Stopped”. Captions stay until the next Start. |
| Interrupted | Message bar with the reason and time. Start is available. |
| Incomplete finalization | “The last few seconds could not be captioned.” |
| Audio permission denied | What to allow, and a button that opens the macOS setting |
| oMLX not reachable | “oMLX is not running on this Mac.” with **Check again** |
| Transcription model missing | The model's name, and a link to Settings → Transcribe |
| Name checking or translation model missing | The panel affected says so. English captions still start. |
| Panel shown while its feature is off | The panel says how to turn the feature on. |
| Squads loading | “Fetching squads…” in the Match panel. Start still works, without name checking. |
| Fetch failed, older copy kept | “Could not refresh. Using squads from” and the date |
| Fetch failed, no copy | The reason, and **Load match sheet…** |
| Match sheet unreadable | The file name and what is wrong with it |
| Restored source, model, club or file unavailable | The control is marked and names the missing item. Nothing is replaced silently. |

### Appearance and keyboard

- **Appearance** is Match macOS, Light or Dark. The first-launch choice is Match macOS.
- Caption size runs from 14 to 36 points in steps of 2, and starts at 18. It applies to every panel.
- Text has a contrast of at least 4.5:1 in both appearances.
- VoiceOver support is [not in v1.0.0](product-spec.md#out-of-scope-for-v100).

| Shortcut | Action |
|---|---|
| ⌘R | Start or Stop |
| ⌘1, ⌘2, ⌘3 | Show or hide English, Corrected English, Korean |
| ⌘+ and ⌘− | Larger or smaller captions |
| ⌘, | Settings |
| Esc | Close the open menu |

These work while any app window is active.
