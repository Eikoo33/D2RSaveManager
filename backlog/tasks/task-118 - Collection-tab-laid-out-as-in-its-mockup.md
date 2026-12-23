---
id: TASK-118
title: Collection tab laid out as in its mockup
status: In Progress
assignee: []
created_date: '2026-12-21T16:13:08Z'
updated_date: '2026-12-23T08:26:40Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Pure functions of the wall: filter by name with the headings kept, paths of the parent groups of an entry (collectionWall.ts) | - | - | In progress |
| 1 | 2 | frontend-developer | Pace sentence computed from the points of the chart, period chosen in a floating selector and kept by the browser | - | - | To do |
| 1 | 3 | frontend-developer | Left window: list of the collections always visible, Restore and Delete always present with a help line, label of the collection shown | - | - | In progress |
| 1 | 4 | frontend-developer | CollectionStats split: summary with clickable categories (CollectionSummary.vue), chart then last finds over the height, whole rows only | - | - | To do |
| 1 | 5 | frontend-developer | Entry card: picture next to the name, one short line per copy, owner underlined, place in grey, help line | - | - | To do |
| 2 | 6 | frontend-developer | View in three windows over the height, title of the wall = collection shown, intro sentence removed | - | - | To do |
| 2 | 7 | frontend-developer | Bar of the wall: text buttons, Find by name field, legend row | - | - | To do |
| 3 | 8 | frontend-developer | Headings of the wall: word of the count under a filter, green count of a complete group, rule per level, tiles aligned | - | - | To do |
| 3 | 9 | frontend-developer | Entry card floating beside its tile, on the base of the floating cards (pin, cross, limit); the wall no longer reflows | - | - | To do |
| 3 | 10 | frontend-developer | Journeys: click on a last find (filter back to All, name emptied, unfold, scroll, open), click on a category (scroll) | - | - | To do |
| 4 | 11 | writer, doc-reviewer | Documents: frontend.md, ui-design.md (7.10 to 7.14), functional-specification.md, testing.md; wording review | - | - | To do |
| 4 | 12 | orchestrator | Screenshots at 1440 x 900, 1100 px and 3840 x 2160 against the mockup | - | - | To do |
<!-- SECTION:PLAN:END -->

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

Decisions at the launch (answers of the user to the questions of the audit, dialog of 2026-12-22; task started on 2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | The card of an entry follows the base of the floating cards: pin, cross, Escape, limit maxFloatingCards | user |
| 2026-12-22 | A click on a last find hidden by the filter or the name puts the filter back to All and empties the name, then unfolds, scrolls and opens | user |
| 2026-12-22 | The last finds show whole rows only, without a scroll | user |
| 2026-12-22 | The pace sentence has a period chosen by the user: a button near the chart opens a floating selector with 7 days, 30 days, 90 days, 1 year and since the beginning; the choice is kept by the browser, not by the backend; the sentence is added under the current one | user |
| 2026-12-22 | With the dated collections switched off, Delete stays, disabled, with its help line | user |
| 2026-12-22 | The place of a copy is written in grey, as the mockup (criterion 14 to reword at the end) | user |
| 2026-12-22 | The intro sentence of the tab is removed; its key collection.intro becomes a dead-code candidate | user |
| 2026-12-22 | Other points of the audit (texts of the mockup translated, card at the left of its tile when the room lacks, card following its tile, two help lines, three windows, runes side by side, no highlight of the tile): the recommendation of the audit is taken | orchestrator, told to the user |
| 2026-12-23 | One developer runs several small increments in a row, one commit each; at most three developers at a time over the layout tasks | orchestrator |
<!-- SECTION:NOTES:END -->
