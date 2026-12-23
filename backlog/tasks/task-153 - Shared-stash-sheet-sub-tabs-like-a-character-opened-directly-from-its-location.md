---
id: TASK-153
title: >-
  Shared stash sheet: sub-tabs like a character, opened directly from its
  location
status: Done
assignee: []
created_date: '2026-12-23T08:58:05Z'
updated_date: '2026-12-23T15:57:02Z'
labels:
  - frontend
milestone: m-11
dependencies:
  - TASK-131
type: enhancement
ordinal: 161000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Second half of TASK-131, split on the user's decision of 2026-12-23. The sheet of the shared stash is laid out like the sheet of a character (mockup of the character sheet in doc/design/). Increments 13 to 17 of the audit of TASK-131; it reuses the single filter rule, the dimming of the grids and the legend row delivered by TASK-131. User decisions of 2026-12-23: two shared stashes of one game mode cannot exist, so there is no chooser; the sheet of the stash has no close cross, the user changes place with the left column.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The sheet of a shared stash has sub-tabs like a character (Overview with its grids and the dimming filter, Items, Runes, Gems, Materials) and the same short header line
- [x] #2 The column that offered the choice of the shared stash is gone: its location opens the sheet directly, and the sheet has no close cross
- [x] #3 A filter field in Overview dims the tiles of the grids that do not match, and a row of the Items list writes the place of its item
- [x] #4 The windows fill the height of the browser window and each list scrolls inside its window, at 1440 x 900, at 1100 px of width and on a taller screen
- [x] #5 In the Items sub-tab the card of the item is a column docked at the right of the list, like the Items tab
- [x] #6 The help line of the layouts is a legend row that starts with the word Legend, between two rules
- [x] #7 The stash sheet has the Overview of the five tabs made by TASK-159, with the same component
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Sheet of the shared stash in sub-tabs like a character: Overview (grids of TASK-159 through `StashGrids`, filter that dims, legend, floating cards), Items (`SheetItems`, docked card), Runes, Gems, Materials (`StashStacks`); new `StashOverview.vue`, `sheetCards.ts`; the location opens the sheet directly, no close cross | 411b51f8, 7b8afaa7, 5b4b2240, 0c672e73, b9c6211c, c82869b6, 3adfaf1c, d3d88798 | developer: 3742 tests in 157 files | Done |
| 2 | review | doc-reviewer | Wording of the documents changed by the task | e96d1035 | documents only | Done |
| 3 | 2 | frontend-developer | Approved dead code removed (CSS of the old stash cards, unused texts, title classes, prop `size` of `ItemCardColumn`, optional `resume` of `useListKeys`); facts of the review corrected in five documents | 1ccb4f5e, 6d4bf9d6, 83d707f0 | PASS on 6d4bf9d6: 3756 tests in 157 files, 100% lines (4606) and branches (3511) | Done |
| 4 | 3 | frontend-developer | Last approved dead rule removed (`.layout.has-drawer .grid`), seven facts of the second review corrected | 65fbfa74, a8334746, 03595717 / merge of main f31ae1ea, merge 8c5e589e | PASS on a8334746: 3808 tests in 158 files, 100% lines (4635) and branches (3548), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-23, user (dialog): the shared stash sheet gets the same Overview of the five tabs as the Transfer tab (TASK-159).

Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The cells of the Overview stay at 34 px, three grids per row; the sheet scrolls to show tabs 4 and 5 (the mockup had 23 px) | user, on a screenshot |
| 2026-12-23 | Runes, Gems and Materials are tabs of their own with a filter, no longer folding groups; Overview and Items show the same counter | user |
| 2026-12-23 | Dead code approved and removed: CSS of the old stash cards of `CharactersView.vue` with its guards, texts `stash.card.*`, `stash.allTabs`, `stash.modified`, `layout.title`, classes `.layout-title` and `.layout-tab-title`, prop `size` of `ItemCardColumn`, optional `resume` of `useListKeys`, rule `.layout.has-drawer .grid` | user |
| 2026-12-23 | The key `stashLayout` left in the browsers is not erased: nothing reads it any more | developer, accepted by the orchestrator |
| 2026-12-23 | A stale line of `tools/groma-accepted.txt` removed (its finding is gone) | developer, reported to the user |

| Check | Result |
|---|---|
| Final runner | PASS on a8334746 (the commit after it holds documents only; same tree as the merge 8c5e589e): 3808 tests in 158 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Screenshots of the developer on a test server (first increment): Overview at 1920, 1440 and 1100 px, Items at 1920, 1440 and 1100 px, Runes, Gems, docked card | sub-tabs, header line, legend, grids, list with the place of each item, docked card at the right |
| Not checked on screen | the state after the dead code removal (a card both ticked and hovered in the list of characters), the drag in the Overview |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 28 findings, 28 accepted, 0 new, 0 stale |

Remarks of the last review left as they are: the procedure of a new stash tab does not cite the shorter way through `MATERIALS`; "one group per tab" does not say that an empty tab has no group.

Documents modified: functional-specification.md, frontend.md, ui-design.md, architecture.md, new-item-location.md, README of the character-sheet mockup, testing.md, tools/groma-accepted.txt.

Definition of Done item 3 left unchecked: the user guide, its screenshots and its PDF follow in TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The sheet of a shared stash has the sub-tabs of a character sheet: Overview with the five grids and a filter that dims, Items with the place of each item and a docked card, Runes, Gems and Materials. Its location opens it directly. What the old sheet left unused is removed. Merge commit 8c5e589e on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
