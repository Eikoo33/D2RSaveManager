---
id: TASK-117
title: Items tab laid out as in its mockup
status: Done
assignee: []
created_date: '2026-12-21T16:06:57Z'
updated_date: '2026-12-23T08:24:52Z'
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
- [x] #1 The buttons of a row sit in a last column of fixed width, kept empty when a button does not apply, and the owner column starts at the same place on every row
- [x] #2 Each copy of an open group shows the property lines that differ from the other copies of the group
- [x] #3 The copies box is always the third block of the card, with the number of copies in its band
- [x] #4 The owner, the location and the size of the chosen item are at the top of its card
- [x] #5 A status badge writes its meaning in words after its number when the width allows it
- [x] #6 A single favourite button, the star, opens the menu of the lists; it has a text label on hover
- [x] #7 An owner name has a permanent thin underline
- [x] #8 Every value of a filter stays in place while searching, dimmed with the count 0
- [x] #9 A line above the results shows one removable chip per active filter, with Reset filters
- [x] #10 The count gives the items and the rows, and a foot line always visible gives the rows shown out of the total with the Show more button
- [x] #11 Full export sits outside the results toolbar, at the bottom of the search window, with its explanation written under it
- [x] #12 The filter block All / Active / Archived no longer carries the word used for the place of an item
- [x] #13 Opening a group selects no copy: the card opens only on a click on a copy
- [x] #14 The syntax help of the search field is written at a readable size; an example button still replaces the search
- [x] #15 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [x] #16 The card of the chosen item is a column docked at the right of the rows, with square frames, in three blocks: the description, the favourite lists, the copies or the set pieces; it never leaves the window and is not movable
- [x] #17 A copy in the card is one line, owner then place, the current one gold and bold; the header of a runeword is like the one of a unique
- [x] #18 The selected row has a gold highlight; the gold line of a selected copy sits on the line of its group, after the indent
- [x] #19 The star of a row opens a rounded menu with the favourite lists and the creation of a list
- [x] #20 The choice All / Active / Archived is the shared selector, over the width of the column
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
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 1 | 0 | frontend-developer | Extraction without a change of the render: ItemFilters.vue, ItemResultRow.vue, itemRow.css, itemFilters.ts | f979e73d / into the branch | PASS, 2717 tests | Done |
| 2 | 1 | frontend-developer | Windows Search and Items, card column only with a chosen item, cross, .card-beside, threshold 1002 px of the container | a0c69f1e / eebcb12f | PASS, 2741 tests | Done |
| 2 | 6 | frontend-developer | Words of the status marks, hidden until a parent switches them on | 62876fdf / eebcb12f | PASS, 2741 tests | Done |
| 2 | 8 | frontend-developer | Permanent thin underline of an owner | 47156660 / eebcb12f | PASS, 2741 tests | Done |
| 3 | 2 | frontend-developer | Results bar: items and rows, chips of the active filters, fixed foot, help line | 6c45ca87, 2968e4b4, 0a5249c3, 96bbb204 / d4714d96 | PASS, 2776 tests | Done |
| 3 | 9 | frontend-developer | Filter values without item kept, disabled unless chosen; cross of the search field; chosen value outlined; two lists side by side | 9479dee4, 76d9d038 / d4714d96 | PASS, 2776 tests | Done |
| 4 | 10, 11 | frontend-developer | Export at the bottom of the Search window, second Reset removed; block renamed Saves; readable syntax help | 0cfbceb1, d4cde49c, 9bd2ea95 / into the branch | PASS | Done |
| 5 | 3 | frontend-developer | Fixed last column for the buttons; words of the marks switched on where the room exists | 39e484b4 / into the branch | PASS | Done |
| 5 | 4 | frontend-developer | Lines that differ between copies (properties and defense) | 33ede9c6 / into the branch | PASS | Done |
| 5 | 5 | frontend-developer | Opening a group selects nothing; folding removes the selection | fab07e92 / into the branch | PASS | Done |
| 6 | 7 | frontend-developer | One star that opens the menu of the lists | a97f8cb0, de87ff0f / into the branch | PASS, 2813 tests in 121 files | Done |
| 6 | 12 | frontend-developer | Card: lists block second with its count, runeword header with the category, copies block third | d518646a / into the branch | PASS, 2813 tests in 121 files | Done |
| 7 | 14 | frontend-developer | Keys typed in the star menu no longer reach the list; a click anywhere on a group banner opens it; the cross of the card gives the focus back to the row | 8410db2d, a7153012, de6d762f / feb87d57 | PASS, 2817 tests | Done |
| 8 | 15 | frontend-developer | Approved dead code removed: keys items.pick, favourite.inNone, favourite.inNoList, favourite.newList; rules .preview-window, .preview, .none | d0af0f34, 5c57936a / 1bb94fd7 | PASS, 3148 tests in 131 files, 100% lines and branches (a4d76675) | Done |
| 9 | 13 | writer, doc-reviewer | Documents (functional-specification.md, frontend.md, frontend-item-move.md, ui-design.md, ui-design-character-sheet.md, architecture.md, development.md, four procedures, READMEs of the mockups, testing.md), wording review of each, screenshots against the mockup | 27c79bca, 8168963d, 76cc831a, 3fc0e535, 3e7c86ef, 12149bb3, f860021b, ac53b528, cc90457d, 8cd9221d / 1bb94fd7 | documents only | Done |
<!-- SECTION:PLAN:END -->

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

Decisions (2026-12-22):

| Decision | By |
|---|---|
| Each green layout task is merged into main and pushed, its branch deleted; the user guide is entirely in TASK-147 | user |
| The block All / Active / Archived is named Saves / Sauvegardes | user |
| Status marks: short words per statistic, in English and French | user |
| The copies block is always the third block of the card, as the mockup (criterion 3 to reword) | user |
| Lines compared between copies: properties and defense | user |
| A single star, which opens the menu of the lists; no button to the Favourites (criterion 6 to reword) | user |
| Keyboard unchanged; folding a group removes the selection | user |
| No card column before a click; the cross closes the card | user |
| A filter value at 0 is disabled unless chosen: types, qualities, charm sizes; not the owners; reference query, no backend change | user |
| The runeword header keeps the category | user |
| Mockup extras followed: widths and threshold, lists block always there and star menu, filters (cross in the field, chosen value outlined in gold, Min. sockets and Owner side by side); not followed: a copy titled by its base | user |
| Texts accepted: Filters:, No filter., '12 items · 7 rows', '7 of 7 rows shown' always visible, 'Click a row to see the item. ↑ ↓ to navigate.'; window titles Search and Items | user |
| The searched text counts as an active filter, with its chip | developer, as the mockup |
| Two reference queries, the second inside the charm category, because the charm sizes are served there only | developer |
| The second Reset filters button, at the bottom of the Search window, is removed (cut by the frame, the mockup keeps the one of the bar) | orchestrator, told to the user |
| The branch holds the closable card of TASK-105 (c83f030b), the same commit on both branches | developer |

Still to ask the user: the table of the words of the marks and its two widths; the texts 'Clear the search' and 'Remove this filter'; whether the focus goes back to the row after the cross of the card; the dead-code candidates (key items.pick, rules .preview-window and .preview of ItemsView.vue, event open of FavouriteButtons).

State saved on 2026-12-23: the work of this task validated so far is merged into main (local, not pushed), its branch is at the tip of main and its worktree removed. Front runner on main content: 3136 tests in 131 files, 100% lines and branches; Rust GATES OK, 3349 tests. Left before Done: the documents of the task, their wording review, the screenshots compared with the mockup, the tables of this record.

Decisions and checks at the end of the task (2026-12-22 and 2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | The star of a row is framed: an exception to the rule of the icon-only buttons, written in CLAUDE.md and ui-design.md | user |
| 2026-12-22 | After the cross of the card, the focus goes back to the row of the item | user |
| 2026-12-22 | An item in one list: the block writes '1 list' and the chip under it | user |
| 2026-12-23 | The favourite lists block is not shown for an item in no list (e53d3b48): the line 'lists block always there' of the decisions above no longer holds | user |
| 2026-12-23 | The star and the buffer button of a row are alike, without the stone plate (TASK-151, 9bc94856) | user |
| 2026-12-23 | Dead code approved and removed: keys items.pick, favourite.inNone, favourite.inNoList, favourite.newList; rules .preview-window and .preview of ItemsView.vue, .none of ItemFavouriteLists.vue | user |
| 2026-12-23 | Not removed (no approval): the event open of FavouriteButtons, openFavourites of the store and its watchers, the filter 'Lists of this item' of FavouritesView and its keys, listNames() | user |
| 2026-12-23 | Criteria 3 and 6 reworded after the decisions of 2026-12-22: the copies block is always the third block; a single star opens the menu | orchestrator |
| 2026-12-23 | The owners list keeps no value at 0, as decided on 2026-12-22 | user |

| Check | Result |
|---|---|
| Front runner on the merged result | PASS, 3148 tests in 131 files, 100% lines and branches (a4d76675) |
| Rust runner | GATES OK, 3349 tests (b3119597; backend unchanged since) |
| Screenshots 1440 x 900, 1100 px and 3840 x 2160 against items-1440.png, items-1100.png, items-star-1440.png | two windows over the height, fixed buttons column, card docked in three blocks, gold row, star menu rounded, selector over the column; the words of the marks are hidden under 1300 px with a card |
| doc_links.py | 0 problems |
| groma scan and lint, after the merge | scan ok; lint 0 new finding; two overlaps of source units reported for itemRow.css (shared by ItemResultRow.vue and ItemsView.vue); curation put off by the user until the layout tasks end |

Left to other tasks: the user guide still describes the two former favourite buttons (TASK-147). The mockup still names the block Location and titles a copy by its base: its README says so.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Items tab is two windows, Search and Items, that fill the height and scroll alone. The filters keep their values at 0, the active filters are removable chips, the count gives items and rows, and the foot gives the rows shown with Show more. A row has a fixed column for its two buttons; the star opens a rounded menu of the favourite lists. An open group shows the lines that differ between its copies and selects nothing. The card of the chosen item is docked at the right, in three blocks, with its cross. Runners: front 3148 tests in 131 files, 100% lines and branches; Rust GATES OK, 3349 tests. Merge commits into main: feb87d57, then 1bb94fd7. Ships in release 1.8. The user guide follows in TASK-147.
<!-- SECTION:FINAL_SUMMARY:END -->
