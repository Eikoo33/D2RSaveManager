---
id: TASK-131
title: Character sheet and shared stash sheet laid out as in their mockup
status: To Do
assignee: []
created_date: '2026-12-21T17:48:03Z'
updated_date: '2026-12-22T15:55:51Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-105
type: enhancement
ordinal: 139000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the character sheet (TASK-127): 20 findings over every sub-tab (Overview, Character, Mercenary, Skills, Quests and Waypoints, Items) and the sheet of a shared stash, decided by the user on 2026-12-21. Mockup E and TASK-105 settle the header of the sheet, the floating item card and the Overview of a mule; this task applies what they do not cover. Mockups (static pages and screenshots): doc/design/character-sheet-mockup (overview.html, character.html, mercenary.html, skills.html, quests.html, waypoints.html, items.html, stash.html and their PNG, narrow/, skills-detail.png, src/). Decisions: notes of TASK-127. The whole Mercenary page of the mockup is invented (no screenshot of it exists), and the waypoint names and the arrows of the skill trees come from the game, not from the application: check what the API gives before drawing them. Open points to ask at the start: the new texts (help lines, legends, Weapon set, the switch Quests / Waypoints and its counts, the place of an item on a row), in English and in French; the width of the side window for the long lines of the skills summary; to confirm with the user: the reading of the decision on the shared stash (the list column that offers the single shared stash of the mode disappears, the location opens the sheet directly). No change of a business rule nor of the API.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The sub-tabs of the sheet hold on one row at 1440 px and at 1100 px; a character still opens on Overview
- [ ] #2 In Skills, Quests and Waypoints and Mercenary, the summary and the detail are in a side window of fixed width, which goes below at 1100 px
- [ ] #3 The weapon set is a labelled control at the same place on each sub-tab that shows it
- [ ] #4 Overview has a visible help line that explains the marks of a tile, and the title of the cube holds on one line
- [ ] #5 A filter field in Overview dims the tiles of the grids that do not match, and a row of the Items list writes the place of its item
- [ ] #6 A value with sources is underlined; a click or the focus pins its detail, the item names in it are links, and Escape closes it
- [ ] #7 Character shows its three blocks in three columns, all visible at 1440 x 900, with a caption for the value in brackets of a resistance, the colours explained, and the remaining points written once, gold above 0
- [ ] #8 Mercenary writes the name of the skill next to its icon and shows the auras next to the card, at the top
- [ ] #9 Skills shows the three trees side by side at 1440 px and at 1100 px, with the name under each icon, the composition of a level in the side detail only, and the same word to go back to the summary as in Quests
- [ ] #10 Quests and Waypoints has a switch with the count of each, one view at a time, in compact blocks per act where what is done is dimmed and what is left stands out, and a legend that changes with the view shown
- [ ] #11 The action that archives the character sits in the action bar of the Overview sub-tab, at the place it has today in Items
- [ ] #12 The sheet of a shared stash has sub-tabs like a character (Overview with its grids and the dimming filter, Items, Runes, Gems, Materials) and the same short header line
- [ ] #13 The column that offered the choice of the shared stash is gone: there is only one per game mode, and its location opens the sheet directly
- [ ] #14 The windows fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [ ] #15 In the Items sub-tab the card of the item is a column docked at the right of the list, with square frames, the favourite lists and the copies, like the Items tab
- [ ] #16 An archived character or mule shows the mark Archived in <folder> and the main button Back to active characters
- [ ] #17 The help line of the layouts is a legend row that starts with the word Legend, between two rules
- [ ] #18 The gold of a character is written with the picture of the gold, then Character or Personal stash, then the amount
- [ ] #19 Quests / Waypoints and the weapon set use the shared selector of the Collection wall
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
Decisions of 2026-12-22 on the mockups (doc/design/, shared base in doc/design/common/README.md):

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Items sub-tab: the card of the item is a column docked at the right of the list, with square frames, the favourite lists and the copies, like the Items tab | user |
| 2026-12-22 | Archived character: badge Archived in <folder> and a main button Back to active characters (page archived) | user |
| 2026-12-22 | The help line of the layouts starts with the word Legend | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | Quests and Waypoints: the choice of the view is the selector of the Collection wall (label Show, joined buttons with their count, the open one gold), a shared component | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |
<!-- SECTION:NOTES:END -->
