---
id: TASK-104
title: Graphic base in the spirit of D2R for the whole application
status: To Do
assignee: []
created_date: '2026-12-21T11:27:22Z'
updated_date: '2026-12-22T00:15:55Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
references:
  - doc/design/characters-tab-mockup/README.md
type: enhancement
ordinal: 112000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user finds the look of the application much too close to the default look of a Vite application and wants an interface that looks like the interfaces of D2R (TASK-34). Mockup E was kept on 2026-12-21: the header of mockup A (stone plate, slab tabs) on the windows of mockup B (flat near-black panels, gold double hairline with a corner flourish, centred title strip), without any carved frame around the work area. This task applies the part of mockup E that is common to every tab. The layout of each tab is not changed here. Limits: original drawings only, no texture, frame nor font of the game; free fonts shipped with the application. Mockups (static pages and screenshots, outside git): C:\Users\Alexandre\AppData\Local\Temp\t34-mockups (e.html, e.png, src/). Decisions: notes of TASK-34.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The colours, the borders and the radius 0 of mockup E are the variables of style.css, and no component keeps a local value that contradicts them
- [ ] #2 The titles use Cinzel and the text and the numbers use Source Sans 3 with tabular figures; both fonts ship with the application with their OFL text, and no request leaves the machine to load a font
- [ ] #3 The header is the one of mockup E: slab tabs, the open tab lit by a gold hairline, the gold double hairline under it; the game mode and the counters stay where they are
- [ ] #4 Each window of each tab and each dialog has the gold double hairline frame with its corner flourish, drawn without extra markup, and a centred title strip where it has a title
- [ ] #5 The main action of a screen is the slab button with gems; every other text button keeps the gold hairline; icon-only buttons stay ghost
- [ ] #6 The grids of items are recessed as in mockup E; the quality colours, the blue outline of the item shown and the green dashed free spots keep their meaning
- [ ] #7 The red of unmet requirements and of the Warlock class is #ff4d4d, the red of the game
- [ ] #8 The secondary text reaches a contrast of 7:1 on every panel; the pairs under 7:1 are listed in ui-design.md with their reason
- [ ] #9 Every tab and every dialog is checked on a screenshot at 1440 px and at 1100 px: no text cut, no control overlapping another
- [ ] #10 ui-design.md describes the new palette, fonts, frames and buttons; the licences of the fonts are listed with the other licences
- [ ] #11 Every screenshot of the user guide is retaken, the PDF regenerated and the README gallery up to date
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | Mockup E is kept in the repository, in doc/design/characters-tab-mockup/ (pages, screenshots, sources, fonts). It replaces the temporary folder named in the description | user |

Decisions of 2026-12-22 on the mockups (doc/design/, shared base in doc/design/common/README.md):

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The graphic components are written once in the shared base doc/design/common/ (components.css) and every mockup reads them. The application follows the same rule: one component per element, no copy per tab | user |
| 2026-12-22 | Top menu: plain text tabs, the open one gold, with a gold line that carries a blue gem. The same gem marks the open sub-tab | user |
| 2026-12-22 | Main button: gold bevelled frame, cut corners, a blue gem at each end. Original drawing, no texture of the game | user |
| 2026-12-22 | Selection: a gold highlight (row or tile), never a blue frame | user |
| 2026-12-22 | The tick box of a row (character, item) shows only while the pointer is on the row | user |
| 2026-12-22 | Rounded corners are kept for what floats: the floating card of an item, the card of a collection entry, the entries of the buffer and of the favourites, the message of the last action, the menu of the star, the open list of a selector, the tip of an icon button. Panels, windows that open (Settings, About, questions) and an item card that is part of its page keep the square frame | user |
| 2026-12-22 | A floating card is moved by pressing its top band and dragging. It stays inside the window | user |
| 2026-12-22 | Card of an item: a column of three blocks (description, favourite lists, copies or set pieces). The description is never cut and has no inner scroll bar. Copies are one line each, owner then place, the current one gold and bold. The header of a runeword is like the one of a unique | user |
| 2026-12-22 | Window of a question (confirm, alert, prompt): mockup doc/design/dialogs-mockup/. Square frame, question first, Cancel then the action at the bottom right. A dangerous action has a red-framed button without gem | user |
| 2026-12-22 | Open list of a selector and tip of an icon button: rounded, drawn in doc/design/dialogs-mockup/ (seen and accepted by the user) | user |
| 2026-12-22 | A row of samples starts with the word Legend, so that its squares do not read as boxes to tick (Collection wall, layouts of a sheet) | user |
| 2026-12-22 | Screen adaptation: the layouts and the text size grow with the screen (1920, 2560, 3840 wide), rules in common/screen.css | user |
| 2026-12-22 | Scroll bars are thin and gold everywhere | orchestrator |
<!-- SECTION:NOTES:END -->
