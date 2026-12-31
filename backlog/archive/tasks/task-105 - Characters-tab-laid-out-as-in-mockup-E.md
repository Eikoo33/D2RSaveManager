---
id: TASK-105
title: Characters tab laid out as in mockup E
status: Done
assignee: []
created_date: '2026-12-21T11:27:53Z'
updated_date: '2026-12-23T08:24:51Z'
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
- [x] #1 A character beside an open sheet takes one line: small portrait, name in the colour of its class, class in small, level, checkbox; no game mode, item count nor date
- [x] #2 The card closes with Escape and with a click outside, and the keyboard reaches it
- [x] #3 The sheet shows the modification date on one short line; the file name is in a tooltip
- [x] #4 Each filter list has a label above it, Free space and Sort, and short values that are never cut
- [x] #5 A short help line stays visible under the strip Room left for, and says what the numbers mean and that hovering a size shows where it fits
- [x] #6 Hovering a size shows the free spots with their thick dashed green outline and a very light fill: the grid stays visible underneath
- [x] #7 The Locations sidebar has a fixed width that never shrinks; its labels are whole at 1440 px and at 1100 px
- [x] #8 frontend.md, ui-design.md and functional-specification.md describe the new tab; the user guide follows in TASK-147
- [x] #9 The windows of the tab fill the height of the browser window: each list shows as many rows as the screen allows and scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [x] #10 The card of an item is a floating column over the layouts, at the right of the sheet, rounded: the description, the favourite lists, the copies; the right column is gone and the character sheet takes its width
- [x] #11 The card never leaves the window, can be moved by its top band, and its description is never cut
- [x] #12 The tick box of a character shows only while the pointer is on its line
- [x] #13 With the game mode locked, the header shows the mode without selectors, with a padlock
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
| 1 | 4 | frontend-developer | Sheet: line 'modified {date}', help line under the free room | e500e1c6 / into the branch | PASS, 2681 tests | Done |
| 1 | 5 | frontend-developer | Closable floating card: cross, role dialog, close event | c83f030b / into the branch | PASS, 2685 tests | Done |
| 2 | 1, 2, 9 | frontend-developer | CharacterRow, rows only beside an open sheet, list 264 / 236 px, room count before the level | 01977293 / 13d4a67e | PASS, 2725 tests | Done |
| 2 | 6 | frontend-developer | floatingPlace.ts: place of a floating card at its opening | 2d8ffd5d / 13d4a67e | PASS, 2725 tests | Done |
| 3 | 7 | frontend-developer | Overview: right column removed, the item card floats beside the grid of the item | 6d00eb92, ffa21431 / d313a37a | PASS, 2750 tests | Done |
| 4 | 11 | frontend-developer | Several floating cards: shifted place, pin, Escape closes the card focused last, limit read from the settings | 9ee5af73, e4723c46, 9a0c98da, c32e82a0 / into the branch | PASS, 2795 tests in 120 files | Done |
| 4 | 11b | rust-developer | Setting maxFloatingCards, in settings.json only (10 by default), read again at each save | 9e75c1f8, 994f476e / into the branch | GATES OK, 3349 tests | Done |
| 5 | 3 | frontend-developer | Filters: label above Free space and Sort, short values; class of a long name hidden on the row; sort value Last played in full | 6e768eb0, 4d689142, fc042c70, d86d387e / into the branch | PASS, 2796 tests | Done |
| 6 | 12 | frontend-developer | Cards kept after a scan for the items still there (rereadItem.ts) | dd08aea9 / 64097103 | PASS | Done |
| 7 | 13 | frontend-developer | No favourite lists block under the card of an item in no list | e53d3b48 / 717ab91f | PASS, 3136 tests in 131 files | Done |
| 8 | 14 | frontend-developer | A floating card that grows stays in the window (ResizeObserver, raisedPlace) | 85e68fe5, 653960ed / 1bb94fd7 | PASS, 3149 tests in 131 files | Done |
| 8 | 15 | frontend-developer | Approved dead code removed: keys detail.files and others, prop open, props selectable and draggable and rule .card.open of CharacterCard | d0af0f34, 5c57936a / 1bb94fd7 | PASS, 3148 tests in 131 files, 100% lines and branches (a4d76675) | Done |
| 9 | 8, 10 | writer, doc-reviewer | Documents (functional-specification.md, frontend.md, frontend-character-sheet.md, ui-design.md, ui-design-character-sheet.md, configuration.md, api.md, data-model.md, architecture.md, new-class-or-skills.md, testing.md), wording review of each, screenshots against the mockup | 091f8b6a, 3eccce79, 5efd1a37, 83dffc25, b1a93698, f860021b, ac53b528, cc90457d, 8cd9221d / 1bb94fd7 | documents only | Done |
<!-- SECTION:PLAN:END -->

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

Decisions (2026-12-22):

| Decision | By |
|---|---|
| Each green layout task is merged into main and pushed, its branch deleted, without asking again; the user guide is entirely in TASK-147 | user |
| The class is written in small on the row, after the name | user |
| Marks on the row: the alerts only (dead, partial read, namesakes); Mule, Ladder, RotW and the Hardcore banner leave the row | user |
| The count of a room search goes before the level on the row | user |
| No sheet open: the list keeps the full width in rich cards (CharacterCard as today); sheet open: narrow list, one row per character. CharacterCard and the drawer behaviour stay | user |
| Band of the item card on the sheet: owner, place, size | user |
| Overview: no room reserved at the right of the grids; the card covers the neighbouring grids | user |
| Several floating cards at once: a pin in the band keeps a card open, the next click then opens another one; Escape closes the card focused last; each card has its cross | user |
| This holds for every floating card (Overview, Transfer, Favourites); the Items tab keeps its docked card. Base and Overview in this task, Transfer in TASK-119, Favourites in TASK-129 | user, split by the orchestrator |
| Maximum number of cards: 10, a setting of settings.json only, never shown in the interface; key named maxFloatingCards | user, name by the orchestrator |
| The task therefore changes the backend and the API (one setting served), against its first description | orchestrator |
| Another item chosen after a move of the card: the place is computed again and the move forgotten | developer, to show to the user |

Still to ask the user: the mark of a dead character (sign with a tip, or a text chip); the dead-code candidates (key detail.files, prop open and rule .card.open of CharacterCard).

State saved on 2026-12-23: the work of this task validated so far is merged into main (local, not pushed), its branch is at the tip of main and its worktree removed. Front runner on main content: 3136 tests in 131 files, 100% lines and branches; Rust GATES OK, 3349 tests. Left before Done: the documents of the task, their wording review, the screenshots compared with the mockup, the tables of this record.

| 2026-12-23 | The block of the favourite lists is not shown under the card of an item in no list (docked and floating card), as EF-FAV-03 says; commit e53d3b48, merge 717ab91f | user |

Decisions and checks at the end of the task (2026-12-22 and 2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | When the limit of floating cards is reached, the oldest card closes, even pinned | user |
| 2026-12-22 | After a scan, the cards of the items still there stay open; only the cards of items gone or moved elsewhere close | user |
| 2026-12-22 | An item is found again by its game identifier, otherwise by its place and its content; the card of an item moved inside the same character stays | orchestrator |
| 2026-12-22 | The mark of a dead character is the sign with a tooltip | user |
| 2026-12-23 | Dead code approved and removed: keys detail.files, the prop open and the rule .card.open of CharacterCard, its props selectable and draggable (always passed) | user |
| 2026-12-23 | Not removed (no approval): the key chars.spaceFor, the watch of ItemCardColumn made redundant by the ResizeObserver | user |
| 2026-12-23 | The mockups keep their pages; their README says that the application shows no favourite lists block for an item in no list | user |
| 2026-12-23 | Criteria 1 and 8 reworded after the decisions of 2026-12-22: the class is written in small on the row, the user guide follows in TASK-147 | orchestrator |
| 2026-12-23 | A card never moved goes up only when it becomes higher than ever and does not come down again; a card taller than the window starts at the top and passes the bottom, its band in view | developer, to show to the user |
| 2026-12-23 | Another item chosen after a move of the card forgets the move | developer, to show to the user |

| Check | Result |
|---|---|
| Front runner on the merged result | PASS, 3148 tests in 131 files, 100% lines and branches (a4d76675) |
| Rust runner | GATES OK, 3349 tests (b3119597; backend unchanged since) |
| Screenshots 1440 x 900, 1100 px and 3840 x 2160 against e.png | list in rows beside the sheet, labels of the sidebar whole, windows over the height, floating card rounded with its band, its pin and its cross |
| Card opened on a low item, in the browser | the card and its copies block stay whole inside the window |
| doc_links.py | 0 problems |
| groma scan and lint, after the merge | scan ok; lint 0 new finding; curation of the new components put off by the user until the layout tasks end |

Left to other tasks: the card of the other tabs of the sheet (TASK-131); the floating cards of Move (TASK-119) and of the Favourites (TASK-129), whose card never moved is still cut at the bottom until the tab scrolls; the user guide (TASK-147). French wording to look at: 'Carte de l objet' beside 'Epingler cette fiche'.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Beside an open sheet, the Characters tab lists one line per character; without a sheet it keeps its rich cards. The filters have their labels, the sidebar a fixed width, and each window fills the height and scrolls alone. On the Overview the right column is gone: the card of an item floats over the layouts, rounded, movable by its band, with a pin and a cross. Up to maxFloatingCards cards (10, set in settings.json only) stay open; they survive a scan and stay inside the window when they grow. Runners: front 3148 tests in 131 files, 100% lines and branches; Rust GATES OK, 3349 tests. Merge commits into main: 64097103, 717ab91f, then 1bb94fd7. Ships in release 1.8. The user guide follows in TASK-147.
<!-- SECTION:FINAL_SUMMARY:END -->
