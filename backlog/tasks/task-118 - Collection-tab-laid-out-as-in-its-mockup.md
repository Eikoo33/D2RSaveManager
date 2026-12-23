---
id: TASK-118
title: Collection tab laid out as in its mockup
status: Done
assignee: []
created_date: '2026-12-21T16:13:08Z'
updated_date: '2026-12-23T09:31:15Z'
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
- [x] #1 The tab is three windows over the whole width: the collections on the left, the wall in the centre from the top of the window, the statistics on the right
- [x] #2 The last finds use the full height of the statistics window, without a row cut in half
- [x] #3 A click on a last find unfolds its group, scrolls to its tile and opens its detail
- [x] #4 Each category of the summary is a link to its section of the wall
- [x] #5 A Find by name field keeps only the tiles whose name matches, with their headings
- [x] #6 The detail of an entry is a card that floats next to its tile: the wall does not reflow
- [x] #7 A legend line above the wall explains the states of a tile: found, no longer owned, missing, new find
- [x] #8 The filter has a label above it and the count of each value on its button, and Expand all / Collapse all are text buttons
- [x] #9 Under a filter other than All, a heading count writes what it counts, and the count of a complete group is green
- [x] #10 Each level of headings has a vertical rule, and the tiles are aligned under their heading
- [x] #11 The title of the wall window names the collection shown
- [x] #12 The collections are a list always visible in the left window, with their labels unchanged
- [x] #13 Restore a backup and Delete the dated collection are always present in one place; the one that does not apply is disabled, with a help line that says why
- [x] #14 In the detail, the owner of a copy is underlined as a link, its place is in the text colour, and the picture of the entry is next to its name
- [x] #15 A sentence under the progress chart, computed from its points, gives the recent pace of the finds
- [x] #16 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [x] #17 The card of an entry has rounded corners, can be moved by its head, and lists each copy on one short line
- [x] #18 The legend line starts with the word Legend, between two rules
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 groma scan and groma lint run after the merge and reported
- [x] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | `collectionWall.ts` (name filter, parent paths), `collectionChart.ts` (finds since a day) | 2ee12ffd | PASS on d8f2e371: 3176 tests, 100% | Done |
| 1 | 2 | frontend-developer | Pace sentence under the progress chart, period button, `ViewSelector` stacked | d8f2e371 | PASS on d8f2e371 | Done |
| 1 | 3 | frontend-developer | Left window: list of the collections always visible, Restore and Delete always present with their reason | ad43f739, 0cbd9d5d / 30941a05 | PASS on a225448c: 3187 tests, 100% | Done |
| 1 | 4 | frontend-developer | Summary with a link per category, last finds in whole rows | e7518c57 / 30941a05 | PASS on a225448c | Done |
| 1 | 5 | frontend-developer | Card of an entry: picture, one line per copy, owner as a link | 40b3c783, a225448c / 30941a05 | PASS on a225448c | Done |
| 2 | 7 | frontend-developer | Wall bar: filter with counts, search by name, text buttons, legend | 0fee47e4 | PASS on bce02e55: 3189 tests, 100% | Done |
| 2 | 8 | frontend-developer | Named counts under a filter, green count of a complete group, vertical rules per level | d3398e8f | PASS on bce02e55 | Done |
| 2 | 2b, 2c | frontend-developer | Pace: no sentence on a trophy; the day of the take-over left out for the global collection only | bce02e55, f0d55773 | PASS on f4f02745: 3234 tests, 100% | Done |
| 3 | 6 | frontend-developer | Three windows at the height of the screen, title of the wall, states placed | f4f02745 | PASS on f4f02745 | Done |
| 4 | 9 | frontend-developer | Floating card beside its tile on the shared base, `CardTools` | 58dd8534, 03a417df | PASS on ba9f96ef: 3253 tests, 100% | Done |
| 4 | 10 | frontend-developer | A find or a category of the side windows leads to the wall | ba9f96ef | PASS on ba9f96ef | Done |
| 5 | fix | frontend-developer | The card follows its tile after a resize, a fold, a filter or a search (`follow`) | d8a50d38 | PASS on d8a50d38: 3258 tests, 100% | Done |
| 5 | docs | frontend-developer, doc-reviewer | Documents of the tab, wording reviewed, facts fixed after the review | 25ae5e03, efccf76a, 98a2b84c, 3bd08036 | doc_links: 0 problems | Done |
| 6 | dead code | frontend-developer | Intro sentence, docked entry card, element of the `open` event removed | 5f5f79b3 | PASS on 5f5f79b3: 3255 tests in 132 files, 100% lines and branches, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Pace sentence: the day of the take-over is left out for the global collection only; a dated collection counts everything; finds read from the Chronicle keep their date and count | user |
| 2026-12-23 | No pace sentence nor period button on a trophy | user |
| 2026-12-23 | Texts of the pace sentence and of the periods kept as written (en, fr) | user |
| 2026-12-23 | A search without result keeps the existing text of the filter | user |
| 2026-12-23 | Removal of the fold icons with the text buttons approved | user |
| 2026-12-23 | Dead code removed: key `collection.intro` with its empty header and rule, docked entry card (prop `floating` of `CollectionEntryDetail`), element sent by the `open` event of `CollectionTile` | user |
| 2026-12-23 | A folded category reached from the summary stays folded; filter and search are reset only when they hide what is asked | developer, kept by the orchestrator, to show to the user on screen |
| 2026-12-23 | The shared base of the floating cards knows a card by its element and no longer gives `floating`: `CharacterDetail` writes it itself | developer, kept by the orchestrator |
| 2026-12-23 | User guide left to TASK-147 | orchestrator |

Checks

| Check | Result |
|---|---|
| frontend-test-runner on 5f5f79b3 (code of the merge 6c064c5b, same tree) | PASS: 3255 tests, 132 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the branch (empty diff), last green unchanged |
| tools/doc_links.py on main after the merge | 0 problems |
| Screenshots at 1440 x 900 and 1100 x 800 | three windows, wall scrolling alone, card beside its tile, find and category links |
| Mockup gaps | listed in doc/design/collection-tab-mockup/README.md |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Collection tab laid out as its mockup: three windows (collections, wall, statistics), search by name, legend, floating entry card that follows its tile, links from the last finds and the categories to the wall, pace of the finds with a period. Merge commit 6c064c5b on main. Ships in release 1.8. The user guide follows in TASK-147.
<!-- SECTION:FINAL_SUMMARY:END -->
