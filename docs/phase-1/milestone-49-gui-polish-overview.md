# P1-M49 GUI Polish

Status: Active

Choose how captions look, and clear old captions automatically. The owner adds more tasks later, and the milestone stays open until the owner closes it. [Architecture](milestone-49-gui-polish-architecture.md)

Design: [Captions](../ux-gui.md#captions) · [Caption styles](../ux-gui.md#caption-styles) · [Clearing captions](../ux-gui.md#clearing-captions) · [Appearance page](../ux-gui.md#appearance-page)

## Scope

In scope:

- **Task 1, caption styles:** Simple, Traditional and Vivid, and the colors of names in Vivid.
- **Task 2, clearing captions:** the three caption panels start a fresh page after a set time.
- **Appearance page:** a new Settings page for both, which also takes the light and dark choice from General.

Out of scope: styles for Info, colors chosen by the viewer, and deleting captions.

## Decisions

The owner decided these on 2027-01-01.

- Simple hides words until they are confirmed, so they appear a little later.
- Vivid colors names and big moments, and no other football words. The badge color of the time changes with every caption.
- The viewer chooses between home and away colors and club colors.
- Clearing is on at first, every 120 seconds.
- The last old caption moves to the top of the new page. After Stop, the last page stays.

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
- [ ] The owner reviewed Tasks 1 and 2.
- [ ] The owner approved closing P1-M49.

## Results

Measured on 2027-01-01 on the reference Mac in a release build, drawn offscreen at 1500 × 900 and twice the scale, with 804 captions in each of three docked panels and nothing cleared. Each of 99 frames built, laid out and drew the whole window.

| Style | Median | p95 |
|---|---|---|
| Traditional | 13.7 ms | 14.2 ms |
| Vivid | 14.1 ms | 14.8 ms |

This leaves out the time macOS takes to show a frame, so it is not the same measure as in P1-M48. It was measured before the Vivid colors changed, and the live session did not measure it.
