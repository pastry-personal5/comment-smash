# P1-M49 Architecture

Status: Active

How the tasks of this milestone fit into the current code. Caption styles and clearing only change what the panels draw. The other tasks change only the window around them.

[Milestone overview](milestone-49-gui-polish-overview.md)

## Modules

No new dependency is needed.

| File | Change |
|---|---|
| `src/domain/marks.rs` | Finds names and big moments in English and Korean text |
| `src/domain/pages.rs` | Where a page begins, and which captions each panel shows |
| `src/domain/translation.rs` | Shares its name matching with `marks.rs` |
| `src/app/settings.rs` | The new settings |
| `src/ui/mod.rs` | Keeps the pages and the found marks of the session |
| `src/ui/panels.rs`, `src/ui/style.rs` | Draw the styles, and hold the colors |
| `src/ui/settings.rs` | The Appearance page |

## Decisions

| Question | Decision |
|---|---|
| Does the session know about styles or pages? | No. Recognition, name checking, translation and the captions sent to the model stay the same, and a snapshot still holds every caption. |
| How are two or three lines drawn? | Iced draws one thin line under a span. The highlight of the span is moved below the text and draws the others, with a gradient for two lines. |
| When is a caption searched for names? | Once, when it is first on screen in Vivid. The result is kept by its text. New lineups or late squads start this over. |
| Is the list of big moments the one sent to Hy-MT3? | No. That one holds phrases the model got wrong, and changing it would change translations. |
| What if the two clubs look alike? | The home club keeps its color. The away club gets teal, or pink if teal is too close. Big moments turn green if a club is close to orange. Colors are alike if their hues are less than 30 degrees apart. |
| How do light and dark match? | Both use the same hues. In each theme, most colors are set to about the same contrast with the background, so none stands out by accident. Live words are purple, because no club is. |
| Where does a page begin? | At the first caption that starts the set time or more after the first new caption of the page before. It then never moves, because the time of the live caption can still change. |
| When does a panel clear? | English as soon as a page begins. The others when every caption up to the first one of the new page is finished. A failed one counts as finished. |
| How does following go on? | A shorter list looks as if the viewer had scrolled up. So a cleared panel starts over at its newest caption, and offsets are ignored until it is placed, as when a panel moves. |

## Sidebar, dialogs and transitions

| File | Change |
|---|---|
| `src/ui/symbols.rs` | New. Asks macOS for SF Symbols and turns them into bitmaps |
| `src/ui/motion.rs` | The transitions in progress |
| `src/ui/shell.rs` | The sidebar, and one frame for every dialog |
| `src/ui/setup.rs`, `src/ui/settings.rs` | Cards and help buttons |
| `src/ui/mod.rs` | The open dialogs, and resizing them |
| `src/app/match_list.rs` | **No match** as a row for the arrow keys |
| `src/app/settings.rs` | The size of both dialogs |

| Question | Decision |
|---|---|
| Why are the SF Symbols not files? | Apple's terms do not allow them in an Apache-2.0 repository. macOS draws them while the app runs. |
| How are dialogs kept? | As a stack. Settings can open over Match setup, which comes back after **Done**. Only the top one is drawn. |
| Where do transitions begin? | In one place. After each message, the app compares what is shown with what was shown before. |
| Why do dialogs slide and not fade? | Iced cannot fade a group of widgets. Only the backdrop fades. |
| Why does the captions view not move? | Moving it changes the height of the panels, which would disturb following the newest caption. |

## Match setup cards and auto-correction

Task 7, as the owner approved it on 2027-01-01.

```text
Match setup
├─ Home club vs away club, in large text; **No match** when nothing is chosen
├─ Left column
│  ├─ Choose clubs      → Choose clubs…, Load match sheet…, Last used
│  └─ Today's matches   → No match, matches, Refresh
└─ Right column
   ├─ Squads            → status, Refresh squads, credits, Change…, Advanced
   │  └─ Advanced squad settings
   │     ├─ Edit auto-correction…
   │     │  └─ Edit auto-correction, one tab for each team
   │     │     ├─ English → corrected English: entries, Delete, Add
   │     │     └─ English → Korean: entries, Delete, Add
   │     └─ Show Korean pages
   └─ Session settings  → Audio source, Name checking, Korean translation, Match info
```

The clubs, **Done** and **Start** stay visible. The match list and the right column scroll on their own. The matches card says **Tomorrow's matches** when it shows them.

| File | Change |
|---|---|
| `src/domain/corrections.rs` | New. The entries, and the rules a session uses |
| `src/app/corrections.rs`, `src/adapters/correction_file.rs` | New. The entries of every team, and their file |
| `src/app/name_checking.rs`, `src/app/translation.rs` | Entries before the name check and in each translation |
| `src/ui/corrections.rs` | New. Both dialogs |
| `src/ui/setup.rs` | The cards |

| Question | Decision |
|---|---|
| Where are entries saved? | In one file, `auto-correction.yaml`, by the name of the team. Cup opponents and the teams of a match sheet have no ID to name a file by. It is apart from the squads, so fetching a squad again cannot remove entries. |
| When are they saved? | At once, after each **Add** or **Delete**. |
| What if the file is damaged? | The editor says so and adds nothing, and the app never overwrites it. |
| What does an entry match? | Whole words. A word typed with a capital matches only words with one, so “Rice” never changes the food. One typed without matches both. |
| Can entries loop? | No. The longest entry goes first, and each word is replaced once. |
| When do English entries apply? | Once, on each confirmed caption, before name checking and translation. The English panel keeps the original. |
| What if a name check fails? | The fixes of the viewer stay, because they are kept apart from the check. **After correction** still gets no Korean for that caption. |
| What may a Korean entry hold? | Hangul, because the app rejects a translation with other scripts or English words. |
| How does a Korean entry reach Vivid and the wrong-name check? | For a player of the match, it replaces the Korean name from Wikipedia while the session runs. |
| Who wins? | An entry, over the name checking model and over a Korean name from Wikipedia. |
| What about **No match**? | **Advanced** is disabled, because there is no team. |
| How do the dialogs close? | Esc and **Done** close only the top one. |
| What about privacy? | Entries stay on this Mac, go only to local oMLX, and are not logged. |

## Quick Edit

Task 8, built as planned. [Behavior](../ux-gui.md#quick-edit)

```text
Match setup → Squads → Advanced
└─ "Edit auto-correction" dialog
   ├─ [Quick Edit]   top right, available whenever a match is chosen
   │  └─ opens two dialogs together, side by side
   │     ├─ (1) "Squad names" dialog, read-only
   │     │  └─ Two rows per person, English | Korean: surname, then full name
   │     │     Each name has a [Copy] button, and can be selected and copied
   │     └─ (2) "Quick Edit auto-correction" dialog
   │        ├─ Team tabs: Home team | Away team (switch both dialogs)
   │        ├─ Language tabs: English | Korean
   │        │  ├─ English: Before (empty)       | After (English name)
   │        │  └─ Korean:  Before (Korean name) | After (empty)
   │        ├─ Rows by surname, A to Z, then added rows
   │        ├─ [+ Add row]   always visible, both cells empty
   │        └─ "Saved" and Done (closes both dialogs)
   └─ Team tabs, two lists, Add, Delete, Done   (as now)
```

```text
┌ Squad names ─────────────────────┐ ┌ Quick Edit auto-correction ───┐
│ Arsenal                          │ │ [Arsenal] [Everton]           │
│ English            Korean        │ │ [English] [Korean]            │
│ Rice [⧉]           라이스 [✓]     │ │ 라이스        → [           ] │
│ Declan Rice [⧉]    데클런 라이스 [⧉] │ │ 데클런 라이스  → [           ] │
│ Saka [⧉]           사카 [⧉]       │ │ 사카          → [싸카        ] │
│ Bukayo Saka [⧉]    부카요 사카 [⧉]  │ │ 부카요 사카    → [           ] │
│ …                                │ │ [감독       ] → [감독님      ] │
│                                  │ │ [+ Add row]                   │
│                                  │ │ Saved                [ Done ] │
└──────────────────────────────────┘ └───────────────────────────────┘
```

On the English tab, a row is `[Sacker] → Saka`.

| File | Change |
|---|---|
| `src/domain/corrections.rs` | Changing an entry in place, and replacing Korean words with their endings |
| `src/domain/session.rs`, `src/app/translation.rs` | Korean captions keep the places of replaced words |
| `src/ui/quick_edit.rs` | Both dialogs, auto-save, and unfinished Korean syllables |
| `src/ui/corrections.rs` | The **Quick Edit** button, and Korean words in the editor |
| `src/ui/app_keys.rs` | Keeps ⌘R and other shortcuts of the app away from text fields, which would type the letter |
| `src/ui/mod.rs`, `src/ui/shell.rs` | Both dialogs as one step of the stack, and saving on every way out |
| `src/ui/symbols.rs` | The copy icon and the check mark |
| `src/ui/panels.rs` | The underline in the Korean panel |

| Question | Decision |
|---|---|
| How are two dialogs shown? | As one step of the dialog stack that draws both, so they always open and close together. Both fit in a window of 1200 × 700. |
| How can names be selected? | Each is a text field without an input handler. In Iced 0.14 it ignores typing and pasting, but still selects and copies. Double-click takes only “Dijk” of “van Dijk”, so surnames have their own row and button. |
| Which squad fills a tab? | The team's own. The match roster exists only when both squads are loaded. Names are shown as the source gives them, without the viewer's spelling. |
| What if a player has no Korean name? | Before shows the English name. Filling in After sets the spelling. |
| What about a shared surname? | Within a team it has no Korean row, because it does not tell who is meant. Shared by the two teams, it has a row that says it changes both. |
| When is a cell saved? | One second after typing stops, and at once on Return, which also moves to the next row, and on every way out: a tab, **Done**, Esc, a click outside, ⌘R, ⌘1, ⌘2 and quitting. |
| What if a cell is refused? | The last good entry stays saved, and the row says why. **Done**, Esc, a click outside or another tab stops once, and the next one drops the cell. Only an empty cell deletes an entry. |
| What about a Korean syllable that is still open? | It is saved as shown after the pause. A click elsewhere puts it into its own cell and ends it in macOS, so it cannot go on in the next cell. |
| What if the pair typed in the editor is not added yet? | **Quick Edit** adds it first, as **Done** does. If it is refused, the editor stays open. |
| How are the two kinds of Korean entry told apart? | By the script of the saved word. A squad name is saved as its English name and goes to the model. A word in Hangul is replaced after translation. A Korean name that two people share is such a word too. |
| How is a Korean word replaced? | After the check for wrong names. Whole words only, with or without an ending. The longest entry goes first, each word changes once, and the home team wins. |
| Which endings change? | 이/가, 은/는, 을/를, 과/와, 으로/로 (로 also after ㄹ), 이랑/랑, 이나/나, 이었습니다/였습니다 and 이죠/죠. With 감독 to 코치, “감독이” becomes “코치가”. |
| Does the file change? | No. The normal editor shows and accepts these entries too. |

## Risks and open points

- A short Korean word can be replaced where it means something else. “수” also matches “수도”, because “도” is an ending.
- While a Korean syllable is still underlined, the first ⌘R, ⌘1 or ⌘2 only finishes it, and the second one works. winit gives that key to the input method.
- All rows are drawn, also those out of view. That is [fast enough](milestone-49-gui-polish-overview.md#quick-edit) for 36 people.

- The first Korean syllable typed after the app opens can split, as in “ㅅㅏ” for “사”. Iced or winit causes it, and only once. The editor refuses such an entry.
- Iced drops a Korean syllable that is still being typed when a click takes the focus away. The editor keeps it and puts it at the end of the Korean field, also if the cursor was in the middle.
- An entry for a common word changes every caption that has it. The editor has no undo except **Delete**.
- An entry cannot match words that are split over two captions.

- Big moments are found by word, so the corner of the pitch is colored like a corner kick. A goal kick, goal line, goal area, goal difference, penalty area and penalty box are left out.
- Another time to clear divides the whole session again, so panels can change at once.
