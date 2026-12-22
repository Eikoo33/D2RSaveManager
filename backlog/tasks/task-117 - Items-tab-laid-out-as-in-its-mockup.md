---
id: TASK-117
title: Items tab laid out as in its mockup
status: To Do
assignee: []
created_date: '2026-12-21T16:06:57Z'
updated_date: '2026-12-22T15:55:51Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-104
type: enhancement
ordinal: 125000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the Items tab (TASK-106): 14 findings, each decided by the user on 2026-12-21. Today the owner column and the buttons do not line up, the copies of a group cannot be compared in the list, the card column is empty until a click and costs the status icons under 1200 px, the filter values vanish while typing and the count and the paging do not count the same thing. This task applies the decisions kept, on the graphic base of TASK-104. Mockups (static pages and screenshots, outside git): doc/design/items-tab-mockup (items.html, items-all.html, items-1440.png, items-1100.png, items-all-1440.png, items-all-1100.png, items-detail.png, src/). Decisions: notes of TASK-106. Open points to ask at the start: the new name of the filter block Location, the words written after each status badge, and the texts of the new lines (Filters:, rows, rows shown, help line), in English and in French. To check first: that the front end can keep every facet value at 0 without a change of the API (finding 9).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The buttons of a row sit in a last column of fixed width, kept empty when a button does not apply, and the owner column starts at the same place on every row
- [ ] #2 Each copy of an open group shows the property lines that differ from the other copies of the group
- [ ] #3 The copies box appears only when it lists copies that the visible rows do not show; otherwise one line gives the count
- [ ] #4 The owner, the location and the size of the chosen item are at the top of its card
- [ ] #5 A status badge writes its meaning in words after its number when the width allows it
- [ ] #6 The two favourite buttons are kept: each has a text label on hover, and the one that leaves the tab has a different shape
- [ ] #7 An owner name has a permanent thin underline
- [ ] #8 Every value of a filter stays in place while searching, dimmed with the count 0
- [ ] #9 A line above the results shows one removable chip per active filter, with Reset filters
- [ ] #10 The count gives the items and the rows, and a foot line always visible gives the rows shown out of the total with the Show more button
- [ ] #11 Full export sits outside the results toolbar, at the bottom of the search window, with its explanation written under it
- [ ] #12 The filter block All / Active / Archived no longer carries the word used for the place of an item
- [ ] #13 Opening a group selects no copy: the card opens only on a click on a copy
- [ ] #14 The syntax help of the search field is written at a readable size; an example button still replaces the search
- [ ] #15 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [ ] #16 The card of the chosen item is a column docked at the right of the rows, with square frames, in three blocks: the description, the favourite lists, the copies or the set pieces; it never leaves the window and is not movable
- [ ] #17 A copy in the card is one line, owner then place, the current one gold and bold; the header of a runeword is like the one of a unique
- [ ] #18 The selected row has a gold highlight; the gold line of a selected copy sits on the line of its group, after the indent
- [ ] #19 The star of a row opens a rounded menu with the favourite lists and the creation of a list
- [ ] #20 The choice All / Active / Archived is the shared selector, over the width of the column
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
| 2026-12-22 | The card column is part of the page: square frames, not movable, three blocks, never outside the window | user |
| 2026-12-22 | Selected row: gold highlight, no blue frame | user |
| 2026-12-22 | Menu of the star: a rounded popup with the lists and the creation of a list (page items-star, accepted) | user |
| 2026-12-22 | An item in ten lists: the block shows the count and the chips wrap under it (page items-lists) | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The gold line of a selected copy sits on the line of its group, after the indent, not at the edge of the list | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |
<!-- SECTION:NOTES:END -->
