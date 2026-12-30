# UX GUI

Status: Active

This document describes layout and interaction. What each window contains is in [ux-information-architecture.md](ux-information-architecture.md), names are in [ux-terms.md](ux-terms.md), and scope is in [product-spec.md](product-spec.md).

## Current behavior

None. The main app has no interface yet.

## Planned behavior for v1.0.0

Designed in [P1-M21](phase-1/milestone-21-ux-design-overview.md), which records the owner's review. [P1-M22](phase-1/milestone-22-additional-research-overview.md) added the Info panel. [P1-M23](phase-1/milestone-23-refine-ux-overview.md) added Match setup and refined moving panels.

### Main window

- Opens at 1500 × 900, or at the size and position last used. The minimum is 800 × 500.
- The main sidebar is on the left, with **Transcribe** and **Settings**. Transcribe is selected at launch and opens [Match setup](#match-setup).
- Switching screens never affects a running session.
- Closing the main window quits the app. During a session it asks first: **Stop and quit** or **Cancel**.

### Match setup

```text
┌ Match setup ─────────────────────────────────────────────────┐
│ Saturday 2 January · 23:35                       Refresh     │
│                                                              │
│                  Your time    Stadium time                   │
│ PREMIER LEAGUE                                               │
│ ○ Brighton – Manchester United                               │
│                  21:30        12:30            Finished      │
│ ● Arsenal – Ipswich                                          │
│                  Sun 00:00    15:00            in 25 min     │
│                                                              │
│ FA CUP                                                       │
│ ○ Leeds – Wrexham                                            │
│                  Sun 02:30    17:30            in 2 h 55     │
│                                                              │
│ CHAMPIONS LEAGUE                                             │
│ ○ Real Madrid – Liverpool                                    │
│                  Sun 05:00    21:00            in 5 h 25     │
│                                                              │
│ Choose clubs…    Load match sheet…    No match               │
│ Squads ready · fetched today 23:35 · Wikipedia               │
│ ──────────────────────────────────────────────────────────── │
│ Audio source         [ System audio ▾ ]                      │
│ Name checking        [ On  ]                                 │
│ Korean translation   [ After correction ▾ ]                  │
│ Match info           [ On  ]                                 │
│                                                              │
│ Back to captions                              [ Start ]      │
└──────────────────────────────────────────────────────────────┘
```

The matches are made up, and the Mac is set to Seoul time.

Match setup is where the viewer picks the match and checks the session settings before Start. It is a centered pane about 640 points wide, shown in place of the toolbar and panel grid. It is not a separate window. At the minimum window size, the match list scrolls and **Start** stays visible.

**When it shows**

- At launch, and when the viewer clicks **Transcribe** or the toolbar's **Match** button with no session running.
- During a session, Transcribe shows the captions.
- After Stop, the captions stay on screen. **Back to captions** or Esc returns to them from Match setup, and is offered only when there are captions.
- **Start** opens the caption panels. Floating panels stay open throughout.

**Match list**

- It holds every match with a Premier League club, and loads each time Match setup opens unless it already has [that day's list](architecture/match-info.md#match-list). This happens even with Match info off.
- It covers today's date in the UK, or tomorrow's if no match is left today.
- Matches are grouped under a heading for each competition, in this order: Premier League, FA Cup, League Cup, Champions League, Europa League, Conference League, then **Other**. The earliest kickoff comes first. A competition without a match is not shown.
- **Your time** is the kickoff in the Mac's time zone. **Stadium time** is the kickoff where the match is played. A weekday appears when the date differs from today's on the Mac. Stadium time shows “–” when the app does not know the zone.
- Each match says “in 25 min”, “Playing now”, “Finished” or “Postponed”. Finished matches are dimmed but can be chosen, for watching a recording.
- The list never shows a score. Choosing a finished match with Match info on warns: “Info can show the final score.”

**Choosing a match**

- If exactly one match is playing now or starts within an hour, it is selected. If several qualify, none is. A list that arrives late never changes the viewer's own choice.
- The last match's clubs or match sheet are not selected again unless both clubs are playing each other in the list. If the list cannot load, **Last used** offers them.
- Choosing a match sets both clubs and fetches their squads. The line below the list shows the date and time they were fetched, **Refresh squads**, the names in use (**Full squads** or **Matchday lineup**), and a credit linking to each Wikipedia page and the license.
- For a club outside the Premier League, the line also has **Change…**, a menu of the other clubs the search found, plus **None of these**. Choosing a club fetches its squad. **None of these** leaves the club without a squad. The menu is not shown when nothing else was found.
- If a club has no squad, name checking is off for that match and says why.
- **Choose clubs…** offers two lists of Premier League clubs, which cannot hold the same club. **Load match sheet…** replaces both clubs. **No match** clears them.

**Session settings**

- Match setup shows Audio source, Name checking, Korean translation and Match info. These are the same settings as in the toolbar and More, so a change in one place shows in the other.
- Name checking needs a match. With none chosen, its switch is off and says “Choose a match first”. **After correction** needs Name checking and is disabled without it. Turning off Name checking or choosing **No match** changes After correction to Off.
- At launch, before a match is chosen, the saved choices for both are kept and come back once squads are ready. Starting before then runs without them, and Match setup says so.
- **Start** works at any time, including while the list or squads load.

Match info needs a match from the list, two clubs, or a match sheet whose teams are both in the club list. When a lineup arrives during a session, name checking uses it for later captions.

### Toolbar

One row, in this order:

1. **Start**, which becomes **Stop** during a session.
2. Status: a dot, the state in words and the elapsed time.
3. **Audio source**: System audio or Microphone.
4. **Match**: shows the two clubs, the match sheet's name or **Choose match**, and opens [Match setup](#match-setup). During a session it only shows the match.
5. Four panel buttons: **English**, **Corrected**, **Korean**, **Info**. Each shows or hides its panel.
6. **Layout**.
7. **More** (⋯): quick settings.

Session settings are fixed at Start. During a session, Audio source, Match, Name checking, Korean translation and the Settings pages for transcription, name checking and translation are disabled, with a line saying they can change after Stop. Panels, layout, caption size, times, appearance, Match info and Info delay can change at any time.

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
- Showing or docking a panel uses its last cell, or the first empty one. If none is empty, the grid grows to 2 or 3 columns, or to 2 or 3 rows if the current layout has more than one row. A fourth panel changes it to 2 by 2.
- Hiding or floating a panel leaves its cell empty. The viewer decides when to choose a smaller layout.

### Moving panels

Each panel header has the panel's name and three buttons: **Move to next cell**, **Open in its own window** and **Hide**. The main way to move a panel is to drag it by its header.

- The whole header is the drag area, except its buttons. All four panels work this way.
- The pointer becomes a grabbing hand and the panel follows it. The cell under the pointer is outlined and says “Move here”, or “Swap with Korean” if it holds a panel.
- Dropping on an empty cell moves the panel. Dropping on an occupied cell swaps the two.
- Dropping anywhere else, or pressing Esc first, changes nothing. A movement under 10 points counts as a click.
- Dragging works during a session and never interrupts captions. It stays within the grid. Floating uses the header button.
- **Move to next cell** does the same without dragging.

A floating panel is an ordinary macOS window. It can go on any display, be resized, and be covered by other windows. Its **Dock** button returns it to the grid. Closing it hides the panel, and showing the panel again reopens it in the same place. If its display is gone, it opens on the main display.

Hiding a panel does not stop its work, so its captions are complete when it is shown again. Turning on Name checking, Korean translation or Match info shows the matching panel. Turning it off hides that panel.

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

### Info

```text
┌ Info ─────────────────────────────── ⇄  ⧉  ✕ ┐
│ Newcastle  1 – 0  Manchester City            │
│ 67′ · Second half                            │
│ Kickoff 15:00 · Started about 15:02          │
│ [ Match data ]  [ Live text ]                │
├───────────────┬──────────────────────────────┤
│ Lineups       │            Newcastle  Man C  │
│ Events        │ Possession       46%    54%  │
│ ▸ Statistics  │ Shots              9     12  │
│ Table         │ On target          4      3  │
│ Form          │ Corners            5      6  │
│ Match details │ Fouls              7      9  │
├───────────────┴──────────────────────────────┤
│ Updated 16:24 · Highlightly   Open BBC Sport │
└──────────────────────────────────────────────┘
```

- The match strip stays visible above both tabs. Before kickoff it shows the kickoff time in place of a score. Times use the Mac's time zone. The minute stays at 45 or 90 during added time, because the source gives no more.
- Start and end times say “about”, because they come from the [first update after the change](architecture/match-info.md#start-and-end-times). A time the app did not see is left out.
- **Match data** holds everything from Highlightly. Its **Info sidebar** on the left lists Lineups, Events, Statistics, Table, Form and Match details. Selecting an item shows it on the right.
- **Live text** holds the Guardian's posts and has no sidebar.
- The Info sidebar is 120 points wide. When the panel is narrower than 420 points, as it can be in 3 columns, the sidebar becomes a menu button above the content that shows the selected item.
- **Lineups** shows each club's starting formation, its starters in rows from goalkeeper to forwards, then its substitutes. The clubs sit side by side when both fit, and one above the other when they do not. The lineup does not change after kickoff. Substitutions appear in Events.
- **Events** is newest first. Each event has its minute and its kind in words, so nothing relies on an icon or color. If the viewer has scrolled, new events do not move the text being read. If a goal is cancelled, the score goes back and the event list follows the source.
- **Statistics** compares the clubs in two columns, in this order: possession, expected goals, shots, shots on target, big chances, corners, offsides, fouls, yellow cards, red cards, passes and saves. A value the source does not give is left out.
- **Table** shows each club's position, games played, goal difference and points. The two clubs are bold and marked “playing now” while their match is on. It is fetched once, so it does not include the current match.
- **Form** shows each club's last five results, then the last ten games between them, without the current match. Results say Won, Drawn or Lost in words.
- **Match details** shows the competition and round, venue, referee and weather.
- **Live text** shows the newest Guardian posts first, each with its time and title. Posts appear complete and unchanged, and key events are marked in words. The blog's headline, byline, link and logo stay with them. Scrolling works as in Events. **Read on the Guardian** opens the article, including older posts.
- On first use, Match data and Lineups are selected. After that, the app remembers the viewer's tab and sidebar item and never switches them by itself.
- **Info delay** in More holds back the score, minute, events, statistics, live text and times by 0, 15, 30, 45, 60, 90 or 120 seconds. It starts at 60 seconds. “Updated” shows the time of the information on screen.
- **Open BBC Sport** opens the BBC's scores and fixtures page in the browser. The BBC and Guardian pages have no delay, and each button's tooltip says so.
- Info follows the caption size. Clicking a caption does not affect it.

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
| First launch | Match setup, with name checking, translation and Match info off. Start opens the English panel alone in Single layout. |
| Later launch | Match setup, with restored settings, layout and floating panels. The app waits for Start. |
| Match list loading | “Finding matches…” |
| No match in the list | “No matches today or tomorrow.” |
| Match list failed | “Could not load matches” with **Try again**, and **Last used** if there is one |
| Match list out of requests | “No more updates today.” |
| Match list key missing or rejected | Names Highlightly, and says that the key belongs in the local config. |
| No squad for a club | “No squad found for” and the club, with **Load match sheet…** |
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
| Match info on, no clubs | Info says “Choose a match first”. |
| No match today | “No match between these clubs today.” with **Try again** |
| Lineups not published | “Lineups usually appear about 40 minutes before kickoff.” |
| First update held back by the delay | “Waiting for the Info delay.” |
| Postponed, cancelled or abandoned | The match strip says so. |
| No statistics yet | “Statistics appear after kickoff.” |
| No table for this competition | “This competition has no table.” |
| Table or form skipped to save requests | “Not loaded, to keep enough updates for the match.” with **Try again** |
| No live blog | “The Guardian has no live blog for this match yet.” |
| Match info key missing or rejected | The affected tab names the service, and that the key belongs in the local config. |
| Highlightly or the Guardian not reachable | The affected tab keeps its last information, with “Could not update” and the time. The app tries again at the next update. |
| Today's requests used up | “No more updates today.” The last information stays. |
| Panel shown while its feature is off | The panel says how to turn the feature on. |
| Squads loading | “Fetching squads…” in Match setup. Start still works, without name checking. |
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
| ⌘1, ⌘2, ⌘3, ⌘4 | Show or hide English, Corrected English, Korean, Info |
| ⌘+ and ⌘− | Larger or smaller captions |
| ⌘, | Settings |
| ↑ and ↓ | Choose a match in Match setup |
| Esc | Close the open menu, cancel a drag, or return from Match setup to the captions |

These work while any app window is active.
