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

## Risks and open points

- The first Korean syllable typed after the app opens can split, as in “ㅅㅏ” for “사”. Iced or winit causes it, and only once. The editor refuses such an entry.
- Iced drops a Korean syllable that is still being typed when a click takes the focus away. The editor keeps it and puts it at the end of the Korean field, also if the cursor was in the middle.
- An entry for a common word changes every caption that has it. The editor has no undo except **Delete**.
- An entry cannot match words that are split over two captions.

- Big moments are found by word, so the corner of the pitch is colored like a corner kick. A goal kick, goal line, goal area, goal difference, penalty area and penalty box are left out.
- Another time to clear divides the whole session again, so panels can change at once.
