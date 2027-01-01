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

## Risks and open points

- Big moments are found by word, so the corner of the pitch is colored like a corner kick. A goal kick, goal line, goal area, goal difference, penalty area and penalty box are left out.
- Another time to clear divides the whole session again, so panels can change at once.
