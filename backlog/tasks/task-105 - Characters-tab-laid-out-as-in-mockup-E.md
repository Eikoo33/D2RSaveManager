---
id: TASK-105
title: Characters tab laid out as in mockup E
status: To Do
assignee: []
created_date: '2026-12-21T11:27:53Z'
updated_date: '2026-12-22T15:55:55Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-104
references:
  - doc/design/characters-tab-mockup/README.md
type: enhancement
ordinal: 113000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the Characters tab (TASK-34): 14 findings, each decided by the user on 2026-12-21. The list showed only 5 to 6 characters at 900 px of height, the right column stayed mostly empty, the filters were cut and the sidebar labels too. This task applies the decisions kept; the header, the counters and the buttons Select all / Unselect all do not change. Mockups (outside git): C:\Users\Alexandre\AppData\Local\Temp\t34-mockups (e.html, e-nocard.html, e.png, narrow/e-1100.png). Decisions: notes of TASK-34. Open point to ask at the start: what the list card shows for a mule or a class when the name alone does not tell it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A character of the list takes one line: small portrait, name in the colour of its class, level, checkbox; no class, game mode, item count nor date
- [ ] #2 The card closes with Escape and with a click outside, and the keyboard reaches it
- [ ] #3 The sheet shows the modification date on one short line; the file name is in a tooltip
- [ ] #4 Each filter list has a label above it, Free space and Sort, and short values that are never cut
- [ ] #5 A short help line stays visible under the strip Room left for, and says what the numbers mean and that hovering a size shows where it fits
- [ ] #6 Hovering a size shows the free spots with their thick dashed green outline and a very light fill: the grid stays visible underneath
- [ ] #7 The Locations sidebar has a fixed width that never shrinks; its labels are whole at 1440 px and at 1100 px
- [ ] #8 frontend.md, ui-design.md, functional-specification.md and the user guide (text, screenshots, PDF) describe the new tab
- [ ] #9 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [ ] #10 The card of an item is a floating column over the layouts, at the right of the sheet, rounded: the description, the favourite lists, the copies; the right column is gone and the character sheet takes its width
- [ ] #11 The card never leaves the window, can be moved by its top band, and its description is never cut
- [ ] #12 The tick box of a character shows only while the pointer is on its line
- [ ] #13 With the game mode locked, the header shows the mode without selectors, with a padlock
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 groma scan and groma lint run after the merge and reported
- [ ] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | Mockup E is kept in the repository, in doc/design/characters-tab-mockup/ (pages, screenshots, sources, fonts). It replaces the temporary folder named in the description | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The right column removed by mockup E also held the summary and the detail of the skills, the detail of a quest and of an aura of the mercenary: they go to a side window of fixed width inside these sub-tabs (review TASK-127, applied by its follow-up task) | user |

Decisions of 2026-12-22 on the mockups (doc/design/, shared base in doc/design/common/README.md):

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Overview: the card of an item is a floating column over the layouts, rounded and movable (see TASK-104 notes) | user |
| 2026-12-22 | The tick box of a character shows only on hover | user |
| 2026-12-22 | Game mode locked: the header shows the mode without selectors, with a padlock (page e-locked, accepted) | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | Open point of the description closed: the class is written on the line of a character, in small after the name (the line is more loaded than mockup E) | user |
<!-- SECTION:NOTES:END -->
