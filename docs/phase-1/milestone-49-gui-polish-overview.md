# P1-M49 GUI Polish

Status: Active

Choose how captions look, clear old captions automatically, and give the window a modern sidebar, dialogs and transitions. The owner adds more tasks later, and the milestone stays open until the owner closes it. [Architecture](milestone-49-gui-polish-architecture.md)

Design: [Captions](../ux-gui.md#captions) · [Caption styles](../ux-gui.md#caption-styles) · [Clearing captions](../ux-gui.md#clearing-captions) · [Appearance page](../ux-gui.md#appearance-page)

## Scope

In scope:

- **Task 1, caption styles:** Simple, Traditional and Vivid, and the colors of names in Vivid.
- **Task 2, clearing captions:** the three caption panels start a fresh page after a set time.
- **Appearance page:** a new Settings page for both, which also takes the light and dark choice from General.

- **Task 3, transitions:** dialogs, sidebar selections, Status and Settings pages, and help messages move briefly.
- **Task 4, Settings dialog:** a gear at the bottom right of the sidebar opens Settings as a dialog, 1200 × 700 at first.
- **Task 5, Match setup dialog:** the same kind of dialog, with cards, help buttons, and **No match** as the first row of the match list.
- **Task 6, sidebar:** a tinted main sidebar with SF Symbols, unlike the sidebar beside it.
- **Task 7, Match setup cards and auto-correction:** the two clubs in large text, two columns of cards, and the viewer's own corrections for each team. [Layout](milestone-49-gui-polish-architecture.md#match-setup-cards-and-auto-correction)
- **Task 8, Quick Edit:** fill in corrections beside the names of a squad, copy those names, and replace Korean words in finished translations. [Plan](milestone-49-gui-polish-architecture.md#quick-edit)

Out of scope: styles for Info, colors chosen by the viewer, and deleting captions.

## Decisions

The owner decided these on 2027-01-01.

- Simple hides words until they are confirmed, so they appear a little later.
- Vivid colors names and big moments, and no other football words. The badge color of the time changes with every caption.
- The viewer chooses between home and away colors and club colors.
- Clearing is on at first, every 120 seconds.
- The last old caption moves to the top of the new page. After Stop, the last page stays.

For Tasks 3 to 6, the owner also decided on 2027-01-01:

- Both dialogs are inside the main window, not separate macOS windows.
- **No match** is the default only when the app selects no match by itself. That selection stays as it was.
- **Transcribe** shows the captions and never opens Match setup.
- The main sidebar is tinted, with icon and text, at about the width it had.

For Task 7, the owner decided on 2027-01-01:

- The two clubs are at the top, across the dialog. Below them are two columns of cards: **Choose clubs** and the matches on the left, **Squads** and **Session settings** on the right.
- **Load match sheet…** is beside **Choose clubs…**. **No match** stays the first row of the matches.
- **Advanced** in Squads opens a dialog, and **Edit auto-correction…** in it opens another.
- The viewer adds and deletes two kinds of entries: English to corrected English, and English to Korean. They are saved for each team.
- English entries also work with Name checking off. Translation then uses the corrected English in both modes.
- Korean entries go to the model as instructions, as the Korean names do. The model can still write another spelling.
- A match uses the entries of both teams. If they disagree, the home team's entry is used and the editor says so.
- Entries can change only before Start.

For Task 8, the owner decided on 2027-01-01:

- **Quick Edit** is at the top right of **Edit auto-correction**. It opens two dialogs side by side: **Squad names**, which is read-only, and **Quick Edit auto-correction**. They close together.
- Both list a surname row and a full-name row for each person, by surname from A to Z. Changing a surname does not change the full name.
- Each name in Squad names has a Copy button, and can be selected and copied.
- Quick Edit auto-correction has tabs for the teams and for English and Korean. In English, the name is filled in under After. In Korean, it is filled in under Before.
- **Add row** adds a row with both cells empty, also in the tab of a team without a squad.
- A filled cell is saved one second after typing stops.
- A Korean word that is not a name in the squad is replaced in the finished translation. Its ending is corrected and the word is underlined.

## Limit

Vivid keeps the P1-M48 limit of 33 ms for p95 between frames, with 800 captions in each of three docked panels. [Limits](milestone-48-ux-finish-overview.md#limits)

## Completion checklist

- [x] The owner approved the plan for Tasks 1 and 2.
- [x] Tests cover saving and loading the new settings, older files, invalid values, and what Restore changes on General and on Appearance.
- [x] Tests cover names and big moments in English and Korean: surnames that both clubs share, “rice” and Rice, Korean endings, and no squads.
- [x] Tests show that all Vivid colors have a contrast of at least 4.5:1, also on a highlighted caption, and that home names, away names, big moments and live words never look alike, for every pair of clubs.
- [x] Tests cover where a page begins, silence, live text that is revised, slow corrections and translations, a panel that is scrolled up, changed settings, Stop and a new session.
- [x] A test shows that following goes on after a panel clears.
- [x] Pictures of every style in light and dark, and of Vivid at 14 and 36 points, were drawn and checked.
- [x] The time to draw a frame is measured.
- [x] `make check` passes, and affected docs are updated.
- [x] A live session on the reference Mac covers all styles, clearing in all three panels, Stop and a restart.
- [x] The owner approved the plan for Tasks 3 to 6.
- [x] Tests cover opening and closing each dialog, the order of Esc, Settings over Match setup, and Settings during a session.
- [x] Tests cover **No match** at launch, against the automatic selection, and with the arrow keys.
- [x] Tests cover the size of a dialog: the first one, a saved one, resizing, and a small window.
- [x] Tests show that Reduce Motion turns every transition off, and that frames are asked for only during one.
- [x] Pictures of the sidebar and both dialogs in light and dark, also at the smallest window size, were drawn and checked.
- [x] The time to draw a frame while a dialog opens is measured.
- [x] `make check` passes with Tasks 3 to 6, and affected docs are updated.
- [x] A live check on the reference Mac covers Tasks 3 to 6: both dialogs, a help message, the arrow keys, resizing, Settings and Status during a session of 41 seconds, and Stop. A second check after the code review covered its fixes, More, a click outside a dialog, a window of 1200 × 700 and dark mode. ↑ with an empty match list has only a test. Transitions were not judged by eye, and Reduce Motion was not checked live.
- [x] The owner approved the plan for Task 7.
- [x] Tests cover saving and loading entries for each team, a squad refresh, a missing or damaged file, and empty or duplicate entries.
- [x] Tests cover English entries with Name checking on and off: whole words, capitals, “'s”, several words, and two teams that disagree.
- [x] Tests show that name checking does not change a word that an entry corrected.
- [x] Tests cover Korean entries against the Korean names from Wikipedia, and translation of the corrected English in both modes.
- [x] Tests cover opening and closing the three dialogs in order, and that nothing can be edited during a session.
- [x] Pictures of Match setup and both new dialogs in light and dark, also at the smallest size, were drawn and checked. The smallest size, 800 × 500 in a window 1200 points wide, was checked in dark only.
- [x] `make check` passes with Task 7, and affected docs are updated.
- [x] A live session on the reference Mac uses entries of both kinds. With Name checking off and **From transcription**, “Festive” became “holiday” and Leeds became “리즈팀” in Korean. An earlier session with **After correction** used the English entry. The Korean entry was typed with the macOS Korean input method. Two teams that disagree, a damaged file and a failed save have only tests.
- [x] The owner approved the plan for Task 8.
- [x] Tests cover the rows: their order, people with one name, missing Korean names, surnames shared within a team and between the teams, a team without a squad, squads that load late, and entries without a prefilled row.
- [x] Tests cover saving: after one second, on Return and on every way out, changing an entry in place, emptying a cell, refused cells, half-filled rows, and a damaged file.
- [x] Tests cover replacing Korean words: whole words, endings, the longest entry, two teams that disagree, underlines and Vivid colors.
- [x] Tests show that both dialogs open and close together, and that Korean typed into a read-only name reaches no cell.
- [x] Copying with the button, with the mouse and with ⌘C was checked in the real app.
- [x] The time to draw a frame with 36 people in the team is measured, and p95 is at most 33 ms.
- [x] Pictures of both dialogs in light and dark, also in the smallest window, were drawn and checked.
- [x] `make check` passes with Task 8, and affected docs are updated.
- [x] A live session on the reference Mac uses both kinds of Korean entries, typed in Quick Edit with the macOS Korean input method. 리즈 became an underlined “장미”, and James Trafford got the spelling of the entry without an underline. ⌘R, ⌘Q and Esc were checked live from a cell. Endings that change, two teams that disagree and a damaged file have only tests.
- [ ] The owner reviewed Tasks 1 and 2.
- [ ] The owner reviewed Tasks 3 to 6.
- [ ] The owner reviewed Task 7.
- [ ] The owner reviewed Task 8.
- [ ] The owner approved closing P1-M49.

## Results

Measured on 2027-01-01 on the reference Mac in a release build, drawn offscreen at 1500 × 900 and twice the scale, with 804 captions in each of three docked panels and nothing cleared. Each of 99 frames built, laid out and drew the whole window.

| Style | Median | p95 |
|---|---|---|
| Traditional | 13.7 ms | 14.2 ms |
| Vivid | 14.1 ms | 14.8 ms |

This leaves out the time macOS takes to show a frame, so it is not the same measure as in P1-M48. It was measured before the Vivid colors changed, and the live session did not measure it.

### Transitions

Measured on 2027-01-01 in the same way, 30 frames each, with an empty captions view and the Settings dialog on its way in.

| Appearance | Median | p95 |
|---|---|---|
| Light | 15.5 ms | 16.0 ms |
| Dark | 15.6 ms | 16.8 ms |

This leaves out running captions behind the dialog, and the time macOS takes to show a frame.

### Stalled captions

On 2027-01-01 the owner saw captions stop being confirmed for a while in a real session with an auto-correction entry. The entry was not the cause: entries change only confirmed captions, and sessions from before the feature have the same stalls. A name that was read differently in every window held back all words after it for up to 12 seconds, and was then shown as not confirmed, without a name check or Korean. Now the newest reading settles a few disputed words once both readings agree on the words after them. [Rule](../architecture/caption-assembly.md#rolling-agreement)

Both rules were applied to the same readings of 12-second windows from the real model. The rule was chosen on the first four recordings. The last two were not used for that.

| Recording | Words never confirmed, before → after | Stalls of 5 s or more, before → after |
|---|---|---|
| epl-0001, 0:00 to 6:40 | 67 → 21 | 11 → 1 |
| epl-0002, 0:00 to 6:40 | 115 → 30 | 11 → 1 |
| epl-0003, 0:00 to 6:40 | 63 → 16 | 6 → 3 |
| epl-highlight-0000, 0:00 to 5:00 | 0 → 0 | 0 → 0 |
| epl-0006, Hull City and Liverpool, 8:49 | 5 → 2 | 5 → 0 |
| epl-0002, 6:40 to 16:40 | 229 → 101 | 17 → 5 |

Against the reference transcripts, the word errors of all captions fell or stayed the same in the five recordings that have one: 142 to 135, 236 to 204, 197 to 186, 88 to 88 and 413 to 399. In the app, a replay of the Hull City and Liverpool recording with the same entry confirmed the words after the disputed name by 1:06. They used to wait until 1:13. Some stalls that are left are silence after a phrase, and others are noisy speech that the model reads differently as a whole.

### Quick Edit

Measured on 2027-01-01 in the same way, 99 frames each, with 36 people in each team and about 70 rows in each dialog. The table has the slower appearance, dark.

| Window | Tab | Median | p95 |
|---|---|---|---|
| 1200 × 700 | English | 16.3 ms | 18.5 ms |
| 1200 × 700 | Korean | 16.2 ms | 18.2 ms |
| 1500 × 900 | English | 21.3 ms | 22.3 ms |
| 1500 × 900 | Korean | 21.7 ms | 23.7 ms |
