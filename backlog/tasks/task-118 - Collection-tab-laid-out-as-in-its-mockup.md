---
id: TASK-118
title: Collection tab laid out as in its mockup
status: To Do
assignee: []
created_date: '2026-12-21T16:13:08Z'
updated_date: '2026-12-22T15:55:52Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-104
type: enhancement
ordinal: 126000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Review of the readability and of the journeys of the Collection tab (TASK-107): 18 findings, decided by the user on 2026-12-21. Today the wall of tiles starts at mid-screen under three panels, in a page capped at 1180 px; a last find does not lead to its tile; nothing jumps to a part of the wall nor finds an entry by its name; opening the detail reflows the wall; the states of a tile are explained only on hover. This task applies the decisions kept, on the graphic base of TASK-104. Mockups (static pages and screenshots, outside git): doc/design/collection-tab-mockup (collection.html, collection-dated.html, collection.png, collection-dated.png, narrow/collection-1100.png, collection-detail.png, src/; collection-docked.png shows the variant not kept). Decisions: notes of TASK-107. Open points to ask at the start: the new texts (window titles Collections and Statistics, Find by name, the legend line, the help lines, the word written in a heading count under a filter, the sentence under the chart), in English and in French; what the floating card does for a tile at the right edge. No change of a business rule nor of the API.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The tab is three windows over the whole width: the collections on the left, the wall in the centre from the top of the window, the statistics on the right
- [ ] #2 The last finds use the full height of the statistics window, without a row cut in half
- [ ] #3 A click on a last find unfolds its group, scrolls to its tile and opens its detail
- [ ] #4 Each category of the summary is a link to its section of the wall
- [ ] #5 A Find by name field keeps only the tiles whose name matches, with their headings
- [ ] #6 The detail of an entry is a card that floats next to its tile: the wall does not reflow
- [ ] #7 A legend line above the wall explains the states of a tile: found, no longer owned, missing, new find
- [ ] #8 The filter has a label above it and the count of each value on its button, and Expand all / Collapse all are text buttons
- [ ] #9 Under a filter other than All, a heading count writes what it counts, and the count of a complete group is green
- [ ] #10 Each level of headings has a vertical rule, and the tiles are aligned under their heading
- [ ] #11 The title of the wall window names the collection shown
- [ ] #12 The collections are a list always visible in the left window, with their labels unchanged
- [ ] #13 Restore a backup and Delete the dated collection are always present in one place; the one that does not apply is disabled, with a help line that says why
- [ ] #14 In the detail, the owner of a copy is underlined as a link, its place is in the text colour, and the picture of the entry is next to its name
- [ ] #15 A sentence under the progress chart, computed from its points, gives the recent pace of the finds
- [ ] #16 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [ ] #17 The card of an entry has rounded corners, can be moved by its head, and lists each copy on one short line
- [ ] #18 The legend line starts with the word Legend, between two rules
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
| 2026-12-22 | The card of an entry keeps its place next to its tile, with rounded corners. It is movable by its head | user |
| 2026-12-22 | Copies in the card: one short line each, owner then place | user |
| 2026-12-22 | The row of samples starts with the word Legend | user |

Decisions of 2026-12-22 at the launch of the layout tasks:

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the task is green (runners, screenshots compared with its mockup) its branch is merged into main, pushed, then deleted, without a further request | user |
| 2026-12-22 | The user guide (text, screenshots, PDF) is not touched by this task: TASK-147 brings it in line once, after the layouts. The Definition of Done item about the user guide is removed here | user |
| 2026-12-22 | Three layout tasks run at a time, each on its own branch and worktree; merges into main one at a time | user |
<!-- SECTION:NOTES:END -->
