# UX GUI

Status: Active

This document describes layout and interaction. What each window contains is in [ux-information-architecture.md](ux-information-architecture.md), names are in [ux-terms.md](ux-terms.md), and scope is in [product-spec.md](product-spec.md).

## Current behavior

The app opens with the Match setup dialog, with **No match**, the day’s matches, **Choose clubs…** and **Last used**. Settings is a dialog too, opened by the gear in the sidebar. The sidebar, dialogs, pages and help messages have short [transitions](#transitions). It fetches the squads of both clubs from Wikipedia, or reads a match sheet. English shows real captions from System audio or Microphone. Info shows the match data and live text. Corrected English shows captions with their names checked and the viewer’s auto-corrections. Korean shows translated captions. Status shows real measurements for transcription, name checking, translation and oMLX, and the request counts of Highlightly and the Guardian. The app has the sidebar, toolbar, layouts, floating panels, caption panels, Info, Status, the More dialog, help buttons and shortcuts described below. A message bar gives the reason when a session is interrupted or its last seconds are lost. Its buttons open the macOS audio setting, check oMLX again, or open Settings → Transcribe.

Settings has General, with the oMLX connection and the Highlightly key, Appearance, Transcribe, Name checking, Translate and Keyboard Shortcuts pages. The app saves these settings, the audio source, the clubs or match sheet used last, the Name checking, Korean translation and Match info choices, caption size, Show times, the layout, and the places of panels and windows. [P1-M33](phase-1/milestone-33-scaffolding-overview.md)

## Planned behavior for v1.0.0

Designed in [P1-M21](phase-1/milestone-21-ux-design-overview.md), which records the owner's review. [P1-M22](phase-1/milestone-22-additional-research-overview.md) added the Info panel. [P1-M23](phase-1/milestone-23-refine-ux-overview.md) added Match setup and refined moving panels. [P1-M24](phase-1/milestone-24-refine-ux-overview.md) added Status, the More dialog and help buttons.

### Main window

- Opens at 1500 × 900, or at the size and position last used. The viewer can resize it down to 1200 × 700, where the toolbar still fits in one row. A long match name is cut off there, never the buttons after it. Floating panels can be smaller.
- The main sidebar is on the left, with **Transcribe**, **Status** and **Recordings** at the top, each with an icon. A gear at its bottom right opens [Settings](#settings). Transcribe is selected at launch, with [Match setup](#match-setup) open over it.
- The main sidebar is tinted. The sidebars of Status and Settings are plain, with a thin line beside them, so the two levels look different.
- Switching screens never affects a running session.
- Closing the main window quits the app. During a session it asks first: **Stop and quit** or **Cancel**. ⌘Q, Quit in the menu or the Dock, and logging out ask in the same way.
- The question has a checkbox, **Quit without asking next time**. It counts only with **Stop and quit**, and is saved. **Ask before quitting during a session** in Settings → General turns the question on again.

### Match setup

```text
┌ Match setup ───────────────────────────── Saturday 2 January · 23:35 ┐
│                      Arsenal  vs  Ipswich Town                       │
│                Premier League · Sun 00:00 · in 25 min                │
│ ┌ Choose clubs ─────────────────────┐ ┌ Squads (i) ────────────────┐ │
│ │ Choose clubs…  Load match sheet…  │ │ Full squads, fetched 23:35 │ │
│ └───────────────────────────────────┘ │ Names from Wikipedia       │ │
│ ┌ Today’s matches (i) ───── Refresh ┐ │ Refresh squads   Advanced  │ │
│ │ ○ No match                        │ └────────────────────────────┘ │
│ │   Your time   Stadium time        │ ┌ Session settings ──────────┐ │
│ │ PREMIER LEAGUE                    │ │ Audio source (i)  [ … ▾ ]  │ │
│ │ ○ Brighton – Manchester United    │ │ Name checking (i)  [ On ]  │ │
│ │   21:30       12:30      Finished │ │ Korean translation (i) […] │ │
│ │ ● Arsenal – Ipswich               │ │ Match info (i)     [ On ]  │ │
│ │   Sun 00:00   15:00     in 25 min │ │ Record (i)         [ Off ] │ │
│ │                                   │ └────────────────────────────┘ │
│ └───────────────────────────────────┘                                │
│ Done                                                       [ Start ] │
└──────────────────────────────────────────────────────────────────────┘
```

The matches are made up, and the Mac is set to Seoul time.

Match setup is where the viewer picks the match and checks the session settings before Start. It is a [large dialog](#large-dialogs) over the captions view. The home and away teams are at the top in large text, with the competition and kickoff below, or **No match**. The match list scrolls inside its card, and the cards on the right scroll. **Done** and **Start** stay visible.

**When it shows**

- At launch, and when the viewer clicks the toolbar's **Match** button with no session running. **Transcribe** never opens it.
- **Done**, Esc or a click outside closes it. The choices stay.
- **Start** closes it and begins the session. Floating panels stay open throughout.

**Today’s matches**, or **Tomorrow’s matches**

- It holds every match with a Premier League club, and loads each time Match setup opens unless it already has [that day's list](architecture/match-info.md#match-list). This happens even with Match info off.
- The first row is **No match**. It is there even while the list loads or when it fails, and is selected until the viewer or the app selects a match.
- It covers today's date in the UK, or tomorrow's if no match is left today.
- Matches are grouped under a heading for each competition, in this order: Premier League, FA Cup, League Cup, Champions League, Europa League, Conference League, then **Other**. The earliest kickoff comes first. A competition without a match is not shown.
- **Your time** is the kickoff in the Mac's time zone. **Stadium time** is the kickoff where the match is played. A weekday appears when the date differs from today's on the Mac. Stadium time shows “–” when the app does not know the zone.
- Each match says “in 25 min”, “Playing now”, “Finished” or “Postponed”. Finished matches are dimmed but can be chosen, for watching a recording.
- The list never shows a score. Choosing a finished match with Match info on says: “Info hides the result until you press Show.”

**Choosing a match**

- If exactly one match is playing now or starts within an hour, it is selected. If several qualify, **No match** stays selected. A list that arrives late never changes the viewer's own choice.
- The last match's clubs or match sheet are not selected again unless both clubs are playing each other in the list. If the list cannot load, **Last used** in the Choose clubs card offers them.
- Choosing a match sets both clubs and fetches their squads. The Squads card shows the date and time they were fetched, the names in use (**Full squads** or **Matchday lineup**), a credit linking to each club’s Wikipedia page and the license, **Refresh squads** and [**Advanced**](#auto-correction).
- For a club outside the Premier League, the card also has **Change…**, a menu of the other clubs the search found, plus **None of these**. Choosing a club fetches its squad. **None of these** leaves the club without a squad. The menu is not shown when nothing was found.
- If a club has no squad, name checking is off for that match and says why.
- **Choose clubs…** offers two lists of Premier League clubs, which cannot hold the same club. **Load match sheet…** replaces both clubs. The row **No match** clears them.

**Session settings**

- Match setup shows Audio source, Name checking, Korean translation, Match info and [Record](#recordings). These are the same settings as in the toolbar and More, so a change in one place shows in the other.
- Name checking needs a match. With none chosen, its switch is off and says “Choose a match first”. **After correction** needs Name checking and is disabled without it. Turning off Name checking changes After correction to Off. **No match** keeps both choices for the next match, and a session without a match runs without them.
- At launch, before a match is chosen, the saved choices for both are kept and come back once squads are ready. Starting before then runs without them, and Match setup says so.
- **Start** works at any time, including while the list or squads load.

Match info needs a match from the list, two clubs, or a match sheet whose teams are both in the club list. When a lineup arrives during a session, name checking uses it for later captions.

### Auto-correction

**Advanced** in the Squads card opens **Advanced squad settings**, a small dialog over Match setup. It is disabled without a match. It shows how many entries each team has, **Edit auto-correction…**, and **Show Korean pages**, which lists the Korean pages behind the Korean names.

**Edit auto-correction** has a tab for each team, two lists and [**Quick Edit**](#quick-edit). Return or **Add** adds an entry, and **Delete** removes it. Each change is saved at once, for every match of that team.

- **English → Corrected English** changes misheard words in Corrected English, such as “Sacker” to “Saka”. It works with Name checking on or off, and Korean is translated from the corrected words. Name checking cannot change them again.
- **English → Korean** tells the translation model which spelling to use, such as “Saka” to “사카”. It matches the corrected English. The model can still write another spelling. “Bukayo Saka” needs its own entry. For a player, it replaces the spelling from Wikipedia.
- A Korean word there, such as “감독” to “코치”, is replaced in the finished translation and underlined. Its ending changes with it, so “감독이” becomes “코치가”. A word can have another meaning: “수” also changes “수도”. A Korean name of one person in the squad counts as that person’s English name.
- Entries match whole words in confirmed captions. An entry typed in lowercase also matches capitals. One typed with a capital matches only capitals. The longest entry is used first, and each word changes once.
- The app writes the corrected words as typed, so “holiday” stays lowercase at the start of a sentence.
- A match uses the entries of both teams. If they disagree, the home team’s is used and the editor says so.
- An empty side, two equal sides, words that already have an entry, and Korean that is not whole Hangul syllables are refused with a reason.
- **Done** and the other tab also add an entry that is typed on both sides. Esc drops it. Done and Esc close only the top dialog.
- Entries cannot change during a session.
- If the saved data cannot be opened, the editor says so, uses no entries and accepts none. A damaged file is [set aside](#damaged-data) instead. If a change cannot be saved, it says that too.

With Name checking off, or when the squads were not ready at Start, Corrected English says that only the auto-corrections are used.

### Quick Edit

**Quick Edit**, at the top right of **Edit auto-correction**, opens two dialogs side by side. It first adds a pair typed on both sides of the editor. **Done**, Esc or a click outside closes both and returns to the editor.

**Squad names** lists the English and Korean names of one team, by surname. Each person has a row for the surname and one for the full name. The button beside a name copies it. A name can also be selected and copied with ⌘C. These are the names from Wikipedia or the match sheet, without the viewer’s own spellings. Nothing can be changed here.

**Quick Edit auto-correction** has tabs for the teams, which switch both dialogs, and for English and Korean.

- **English** rows have the name in After. The viewer fills in Before with what was heard.
- **Korean** rows have the Korean name in Before, or the English one if there is none. The viewer fills in After. A surname that two people of the team share has no row.
- **+ Add row** adds a row with both sides empty. Entries for other words are shown as such rows.
- A row says when the other team has the same name or a different entry.
- A team without a squad says so, and has only **+ Add row**. Names that load later appear without moving the cursor.
- A cell is saved one second after typing stops, on Return, which goes to the next cell, and whenever the viewer leaves: with a tab, **Done**, Esc, a click outside, ⌘R, ⌘1, ⌘2, ⌘3 or by quitting.
- An empty cell deletes its entry. A refused cell says why, and the last good entry stays. **Done**, Esc, a click outside or a tab then stops once, and the next one drops the cell.

### Toolbar

One row, in this order:

1. **Start**, which becomes **Stop** during a session.
2. Session status: a dot, the state in words and the elapsed time.
3. **Audio source**: System audio or Microphone.
4. [**Record**](#recordings): a switch, with a red dot while audio is being recorded.
5. **Match**: shows the two clubs, the match sheet's name or **Choose match**, and opens [Match setup](#match-setup). During a session it only shows the match.
6. Four panel buttons: **English**, **Corrected**, **Korean**, **Info**. Each shows or hides its panel.
7. **Layout**.
8. **More** (⋯): opens the [More dialog](#more-dialog).

Session settings are fixed at Start. During a session, Audio source, Match, Name checking, Korean translation and the Settings pages for transcription, name checking and translation are disabled, with a line saying they can change after Stop. Panels, layout, caption size, times, the Appearance page, Match info, Info delay and Record can change at any time.

### More dialog

```text
┌ More ─────────────────────────────────────────────┐
│ Name checking (i)                       [ On  ]   │
│ Korean translation (i)     [ After correction ▾ ] │
│ Match info (i)                          [ On  ]   │
│ Info delay (i)                   [ 60 seconds ▾ ] │
│ Caption size                             [ 18 ▾ ] │
│ Show times                              [ On  ]   │
│                                                   │
│ Reset layout                             [ Done ] │
└───────────────────────────────────────────────────┘
```

- It opens in the middle of the main window, over the captions, which keep running behind it.
- Changes apply at once. **Done**, Esc or a click outside closes it.
- Settings that are fixed during a session are disabled, with the same line as elsewhere.

### Large dialogs

Match setup and Settings are dialogs inside the main window, with the window dimmed behind them.

- Each is 1200 × 700 at first. Dragging the bottom right corner resizes it, down to 800 × 500, and the app saves its size. Esc during the drag brings the old size back. The window always leaves 24 points around it, so it is smaller in a small window.
- **Advanced squad settings**, **Edit auto-correction** and [**Quick Edit**](#quick-edit) open over Match setup at a fixed size, without a corner to drag.
- Settings can open over Match setup. Closing it shows Match setup again.
- The captions keep running behind a dialog. Choosing a screen with ⌘1, ⌘2 or ⌘3 closes every dialog.

### Damaged data

If saved data is damaged, the app keeps the damaged file under a new name and starts again without it. **Saved data was damaged** then opens over Match setup at launch. It says what was reset, either everything, the settings or the auto-correction entries, and names the file. **Show in Finder** opens its folder. **Done**, Esc or a click outside closes the dialog and shows Match setup. At the next launch it does not appear again.

### Transitions

- A dialog slides in and out while the window behind it dims. The selection in a sidebar moves to its new item. Status and Settings pages and help messages slide a little into place. Each takes 150 ms.
- The captions view, panels and floating windows do not move, because that would disturb following the newest caption. Scrolling in the panels has [its own rule](#captions).
- With Reduce Motion on in macOS, everything appears at once.

### Help buttons

A help button is a small bitmap ⓘ to the right of a label, drawn as (i) in these sketches. It is used only where a label does not explain itself.

- Clicking it opens a short message beside it. Another click, Esc or a click elsewhere closes it. Hovering does nothing.
- Only one message is open at a time. Inside a dialog, the first Esc closes the message and the next closes the dialog.
- A message is plain text, 320 points wide at most, and stays inside the window.

| Beside | Message |
|---|---|
| Name checking | Checks player and manager names against the chosen match and corrects them in a separate panel. Needs a match. |
| Korean translation | “From transcription” translates the original English and is faster. “After correction” waits for name checking, so names are more reliable. |
| Match info | Gets the score, events, lineups and live text from Highlightly and the Guardian. Your audio and captions are never sent. |
| Info delay | Holds back the score and events so they do not appear before your video shows them. |
| Match | The list holds every match today with a Premier League club. The match tells the app which players to expect. Without one, English captions still work, but names are not checked. |
| Squads | The players and managers of both clubs, from Wikipedia or your match sheet. Name checking and translation use their names. |
| Auto-correction | Your own corrections for each team, such as Sacker → Saka. English ones show in Corrected English. Korean ones tell the translation which spelling to use, or replace a Korean word in it. They apply to confirmed captions from the next Start. |
| Audio source | System audio is what this Mac plays, such as a stream in the browser. Microphone is for a TV or radio in the room. |
| Highlightly | The service that lists the matches and sends scores, events and lineups. Its free plan limits the requests in a day. Status shows how many are used. |
| Requests | The app sends the last seconds of audio again and again. Words that stay the same between requests are confirmed. |
| Word choice | How the model picks each word. At temperature 0 it always takes the likeliest one, so Top-p and Top-k do nothing. |
| Web requests | Requests used today, and the daily limit. The service reports them, so use outside this app counts too. Wikipedia has no daily limit here, so its number covers only this run of the app. |
| Response time | Time from sending a request to receiving the full reply. Latest is the newest reply, and the others are averages. Failed requests are left out. The first reply can be slow while a model loads. |
| Speed | Tokens are the small pieces of text a model writes. Transcription does not report tokens, so its speed is compared with real time: 24× means 24 seconds of audio handled in 1 second. |
| oMLX | The app on this Mac that runs the models. Memory is what its loaded models use, and the most it allows. |
| Problems | Failed: requests with no usable reply. Missed audio: stretches that were never captioned. Not checked: captions whose names could not be checked. No Korean: captions that could not be translated. |
| Problem list | Up to 200 recent problems, kept until the app quits. Clear empties the list but not the numbers above it. |

**Icons.** The help button and the two Status sidebar items use bitmap icons: a circled i, a gauge and a warning triangle. Each is a PNG of our own at 16 × 16 and 32 × 32 pixels, for light and for dark. They are shown at 16 points. The click area of a help button is 24 × 24 points.

The main sidebar and the corner of a large dialog use SF Symbols. macOS draws them as bitmaps while the app runs, in the text color, so no file of Apple's is in the repository. Hovering over the gear shows the name **Settings**.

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
- Confirmed text does not change, and moves only when a panel [clears](#clearing-captions). In the Traditional [style](#caption-styles), provisional text is dimmer and ends with “…”. An unconfirmed caption is marked “(not confirmed)”. None of these relies on color alone.
- A gap in the audio appears as a thin line with a short label, in every panel.
- Each caption starts with its elapsed time. The same time appears in every panel, so captions can be matched even when the panels are in different windows. **Show times** turns this off.
- Clicking a caption highlights it in every panel and scrolls the other panels to it. Clicking again clears the highlight. Panels do not otherwise scroll together.
- Korean lines break between words.
- Scrolling is short and smooth. With Reduce Motion on in macOS, it jumps instead.

**Corrected English** adds a caption when its name check finishes, in transcript order. Changed names and the viewer’s [auto-corrections](#auto-correction) are underlined. If a check cannot complete, the original English appears with “Not checked”. An unconfirmed caption is not checked, and appears unchanged with “(not confirmed)”.

**Korean** adds a place for each confirmed caption at once, showing “Translating…”, so late replies never push text around. Words that an [auto-correction](#auto-correction) replaced are underlined. If translation fails, that place says “Translation unavailable”. An unconfirmed caption is not translated, and its place says “(not confirmed)”. If the squads were not ready at Start, After correction cannot run, and the panel says so.

#### Caption styles

**Caption style** in Settings → Appearance applies at once to the three caption panels, docked or floating. Info does not change.

- **Simple** has only confirmed words, so they appear a little later. No text is gray. A Korean caption that is not translated yet is an empty line.
- **Traditional** is as described above, and is the first-launch choice.
- **Vivid** uses color and lines. Each kind has its own lines, so nothing relies on color alone:

| Text | Color | Lines under it |
|---|---|---|
| Home player or manager | Pink | One thick |
| Away player or manager | Teal | Two thin |
| Surname that both clubs share | Normal | One thin |
| Big moment, such as goal, penalty, corner, offside, card, VAR or save | Orange | One thin |
| Words that can still change, ending with “…” | Purple | One thin |
| Corrected name | As its club | One thin line more |

- In Vivid, each time is a filled badge in pink, teal, orange or blue, in turn. A caption has the same badge color in every panel.
- Light and dark use the same hues, darker on white and brighter on black, and the colors of one theme are about equally bright. A highlighted caption has a faint tint and an outline, so that its colors stay readable.
- **Name colors** is **Home and away**, as in the table, or **Club colors**, where each Premier League club has its own color. If the clubs look too alike, the away club gets teal or pink. If a club is orange or yellow, big moments are green. A club outside the Premier League has no color of its own, and keeps pink or teal.
- Names need the squads of both clubs. Korean names also need a known Korean spelling.

#### Clearing captions

**Clear captions automatically** is on at first, and **Clear every** is 120 seconds.

- **English:** the first new caption after that time starts a fresh page. The last old caption moves to the top and the others go away. A caption is never cut, and nothing clears during silence.
- **Corrected English** and **Korean** follow with their own delay. Each keeps its old page until that page is finished and the first caption of the new one is ready.
- A panel that the viewer has scrolled up does not clear until it is back at the newest caption.
- Cleared captions are only hidden. Turning the switch off shows the whole session. After Stop, the last page stays.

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
- If the match was already over when it was chosen, Info covers the score, Match data and Live text until the viewer presses **Show**. It does the same with live text while the match itself is not found yet. A match seen before its end is never covered. Choosing another match or relaunching covers a finished one again.
- Start and end times say “about”, because they come from the [first update after the change](architecture/match-info.md#start-and-end-times). A time the app did not see is left out.
- **Match data** holds everything from Highlightly. Its **Info sidebar** on the left lists Lineups, Events, Statistics, Table, Form and Match details. Selecting an item shows it on the right.
- **Live text** holds the Guardian's posts and has no sidebar.
- The Info sidebar is 120 points wide. When the panel is narrower than 420 points, as it can be in 3 columns, the sidebar becomes a menu button above the content that shows the selected item. In a short panel, the sidebar scrolls.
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

### Status

Status shows how the app and its services are doing. Opening it never affects a running session, and floating panels stay visible.

```text
┌──────────────┬──────────────┬─────────────────────────────┐
│ Transcribe   │ ◔ Overall    │                             │
│ Status  3    │ ⚠ Problems   │  Cards for the page         │
│              │              │                             │
│ Settings     │              │                             │
└──────────────┴──────────────┴─────────────────────────────┘
```

- It has its own **Status sidebar** with **Overall** and **Problems**, each with an icon and a label. Overall opens first. After that, the last page used opens, until the app quits.
- A number beside **Status** in the main sidebar counts new problems. Opening Problems clears it, and it stays clear while that page is open.
- Values refresh once a second while a Status page is open.
- Captions, player names, scores, keys and web addresses never appear, except that the Session card names the two clubs.

**Overall**

```text
┌ Session ─────────────────────┐ ┌ Web requests (i) ────────────┐
│ Listening · 42:10            │ │ Highlightly     37 of 100    │
│ Arsenal – Ipswich            │ │ Guardian       120 of 500    │
│ System audio                 │ │ Wikipedia     3 this run     │
└──────────────────────────────┘ └──────────────────────────────┘
┌ Response time (i) ────────────────────────────────────────────┐
│                       Latest    1 min    3 min    15 min      │
│ Transcription         0.24 s   0.25 s   0.24 s    0.26 s      │
│ Name checking         0.61 s   0.58 s   0.60 s    0.57 s      │
│ Korean translation    0.52 s   0.50 s   0.51 s    0.53 s      │
└───────────────────────────────────────────────────────────────┘
┌ Speed, last 1 min (i) ───────┐ ┌ oMLX (i) ────────────────────┐
│ Transcription     24× real   │ │ Ready · 0.8.9 · Check again  │
│ Name checking     48 tok/s   │ │ Models loaded 3              │
│ Translation       62 tok/s   │ │ Memory 21 of 96 GB           │
└──────────────────────────────┘ └──────────────────────────────┘
┌ Problems, last 15 min (i) ────────────────────────────────────┐
│ Failed 1 · Missed audio 2 · Not checked 1 · No Korean 0       │
└───────────────────────────────────────────────────────────────┘
```

The numbers are made up. Cards sit in two columns, and the page scrolls.

- **Session** shows the state, elapsed time, match and audio source.
- **Web requests** shows today's use and the limit, with the time each was reported. Status sends no web request of its own, so a service not used since launch shows “–”.
- **Response time** has the newest reply and the averages of the last 1, 3 and 15 minutes.
- **Speed** covers the last minute. Name checking and translation are in tokens per second. Transcription has no token count, so it is compared with real time.
- **oMLX** shows whether it is ready, its version, loaded models and memory, with **Check again**. Settings → General shows its readiness too.
- “–” means nothing was measured in that time. **Off** means the feature is off.

**Problems**

```text
┌ Problems, last 15 min (i) ────────────────────────────────────┐
│ Failed 1 · Missed audio 2 · Not checked 1 · No Korean 0       │
└───────────────────────────────────────────────────────────────┘
┌ Problem list (i)                                    Clear ────┐
│ 16:24:10  Name checking   No reply in time.              ▲    │
│ 16:21:37  Transcription   2.0 s of audio was missed.     █    │
│ 16:02:05  Highlightly     Could not update. ×3           │    │
│ 15:58:44  Audio source    Gap of 1.2 s.                  ▼    │
└───────────────────────────────────────────────────────────────┘
```

- The **Problems** card is the same as in Overall, with the same numbers.
- The **Problem list** card gives each problem's time, source and message in plain text. Long messages wrap. The card fills the rest of the page, and the list scrolls inside it.
- The newest is first. If the viewer has scrolled, new problems do not move the text being read.
- The same problem repeated in a row is one line with a count, such as “×3”, and the time of the latest.
- The list keeps the latest 200 lines until the app quits. **Clear** empties it at once, without asking. The numbers in the Problems card stay, because they are measurements.
- When empty it says “No problems since the app opened”, or “No problems since you cleared the list”.

The message bar still announces problems that need attention. [How values are measured](architecture/status.md)

### Recordings

**Record**, in the toolbar and in Match setup → Session settings, saves the sessions. It can be switched at any time and is remembered. It is off at first launch. Each time it goes on during a session, a new recording begins with the next audio. A red dot beside the switch shows that audio is being recorded.

If a recording stops because of the disk, a bar under the toolbar says why. Captions carry on, and turning Record off and on tries again.

The **Recordings** screen has four cards:

- **Recordings** on the left lists them, the newest first: match, date, length and size. The heading shows the size of all of them. One in progress says **Recording**, and one whose folder was removed says **Missing**. Without any, the card says how to record.
- **Player** has Play or Pause and a position slider. It cannot play during a session, because the app would caption the sound. Start and leaving the screen stop the playback.
- **Captions** has a column for each language the session produced, so Korean and English stay apart. The row being spoken is highlighted and scrolled into view. A click on a row goes to its time. Captions stay readable when only the audio is missing.
- **Details** shows the audio source and models, with **Show in Finder** and **Delete…**. Delete asks first, then moves the folder to the Trash. For a Missing recording, it only removes the row. A recording can be deleted after its session ends.

### Settings

Settings is a [large dialog](#large-dialogs). The gear in the main sidebar, ⌘, and the buttons of some messages open it. **Done**, Esc or a click outside closes it. Its controls are in cards, and it has its own sidebar: General, Appearance, Transcribe, Name checking, Translate and Keyboard Shortcuts. [Contents](ux-information-architecture.md#settings-pages)

- Changes are saved as they are made. There is no Save button, except for the [oMLX connection](#omlx-connection).
- Each setting has a one-line explanation. **Restore** returns that page to the recommended values.
- Values come from a short list of choices, so an invalid value cannot be entered. The oMLX port and key are typed, and are checked before they are saved.

| Setting | Choices | Recommended |
|---|---|---|
| Audio in each request | 6 or 12 seconds | 12 seconds |
| Send a request every | 1 or 2 seconds | 1 second |
| Earlier captions sent | 0, 1, 2, 3 | 3 |
| Temperature | 0, 0.3, 0.7 | 0 |
| Top-p | 0.6, 0.8, 1.0 | 0.6 |
| Top-k | 20, 40, Off | 20 |
| Repetition penalty | 1.0, 1.05, 1.1 | 1.05 |
| Longest reply | 100, 200, 400 tokens | 200 tokens |

Top-p and Top-k are disabled at temperature 0, where they have no effect. [Evidence for the translation values](research/translation-settings.md)

The Translate page shows the translation model and whether it is ready, without a choice of model, because the prompt is written for Hy-MT3-7B.

#### Appearance page

Everything here can change during a session, also with **Restore**.

| Setting | Choices | At first |
|---|---|---|
| Appearance | Match macOS, Light, Dark | Match macOS |
| [Caption style](#caption-styles) | Simple, Traditional, Vivid | Traditional |
| Name colors | Home and away, Club colors. Only for Vivid. | Home and away |
| [Clear captions automatically](#clearing-captions) | On, Off | On |
| Clear every | 30, 60, 90, 120, 180, 300 seconds | 120 seconds |

#### oMLX connection

Settings → General has a box for oMLX with its state, **Check again**, and these fields:

- **Host** is `127.0.0.1` or `::1`, which are both always this Mac. **Port** is a number from 1 to 65535, and 8196 at first.
- **API key** hides what is typed. A saved key is never shown. The line under the label says whether a key is saved, comes from the config file or is missing. An empty field keeps the key.
- **Save and test**, or Return in a field, saves the values and tests them. They stay saved if the test fails. An invalid port or key saves nothing and says why.
- **Remove key** deletes the key saved in the app. A key in the config file is then used.
- During a session the fields and both buttons are disabled. **Check again** still works.
- **Restore** resets the host and port and keeps the key.

A small message at the bottom center of the main window shows “Testing…” and then the result. Success goes away after 3 seconds and failure after 6. A failure also stays in the box until the next change. The message takes no clicks, and a new test replaces it.

### States and messages

Problems that need attention appear in the message bar under the toolbar. It says what happened and what to do. Captions stay readable below it.

| Situation | What the viewer sees |
|---|---|
| First launch | Match setup, with name checking, translation and Match info off. Start opens the English panel alone in Single layout. |
| Later launch | Match setup, with restored settings, layout and floating panels. The app waits for Start. |
| Saved data damaged | The [**Saved data was damaged**](#damaged-data) dialog, over Match setup |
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
| Audio permission denied | What to allow, and **Open System Settings**, which opens the page for that audio source |
| oMLX not reachable | “oMLX is not running on this Mac.” with **Check again**. Once oMLX answers: “oMLX is running. Press Start.” |
| Transcription model missing | The model's name, and **Open Settings**, which opens Settings → Transcribe |
| Name checking or translation model missing | The panel affected says so. English captions still start. |
| After correction on, no match | Korean says “Choose a match before Start. After correction needs its squads.” |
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
| ⌘1, ⌘2, ⌘3 | Open Transcribe, Status, Recordings |
| ⌥⌘1, ⌥⌘2, ⌥⌘3, ⌥⌘4 | Show or hide English, Corrected English, Korean, Info |
| ⌘+ and ⌘− | Larger or smaller captions |
| ⌘, | Open Settings |
| ⌘W | Close the active floating panel, which hides it. In the main window it does nothing. |
| ⌘M | Minimize the active window |
| ⌘Q | Quit, asking first during a session |
| ↑ and ↓ | Choose a match or **No match** in Match setup |
| Esc | Close the open help message, dialog or menu, or cancel a drag |

These work while any app window is active. They cannot be changed. Settings → Keyboard Shortcuts lists them. ⌘ shortcuts also work from a text field, which keeps only ⌘A, ⌘C, ⌘V and ⌘X. A key that a text field uses does nothing else, and the question before quitting stops every shortcut except Esc.
