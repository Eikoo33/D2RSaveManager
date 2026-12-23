---
id: TASK-159
title: >-
  Shared stash of the Transfer tab: an Overview sub-tab that shows the five tabs
  together
status: Done
assignee: []
created_date: '2026-12-23T13:25:36Z'
updated_date: '2026-12-23T13:59:41Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 167000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23, on a screenshot of the Move sub-tab: the panel of the shared stash shows one tab at a time (Tab 1 to Tab 5, each with its count of free cells) and leaves most of the panel empty. Wanted: one more sub-tab, Overview / Vue d'ensemble, that shows the five normal tabs together. User decisions (dialog of 2026-12-23): Overview is the first sub-tab and the stash opens on it; in it each grid behaves as a normal grid (hover for the card, click to select, drag and drop between tabs and with the other panel); the shared stash sheet of the Characters tab (TASK-153) gets the same view, with the same component. Open points for the developer to settle and report: the size of a cell so that five grids of 10 x 10 fit the panel at 1440 x 900 and at 1100 px (wrap or scroll), the title of each grid (name of the tab and its free cells), the materials tab (not a grid: left to its own sub-tab if the panel shows one).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The shared stash panel of the Move sub-tab has a first sub-tab Overview, open by default, that shows the five normal tabs together, each with its name and its free cells
- [x] #2 In Overview an item can be hovered, selected, dragged to another tab of the stash and to or from the other panel, like in the grid of one tab
- [x] #3 The sub-tabs Tab 1 to Tab 5 still show one grid at its full size
- [x] #4 The five grids fit the panel without overlapping at 1440 x 900 and at 1100 px of width; what does not fit scrolls inside the panel
- [x] #5 The texts exist in English and in French, and the view is described in ui-design.md, frontend-item-move.md and functional-specification.md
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
| 1 | 1 | frontend-developer | `StashGrids.vue` (the grids of the normal tabs, together or one alone), `StashTabs.vue` with a first tab Overview open by default, `stashSpace` and `freeCellsText` in `freeSpace.ts`, texts `stash.overview`, `stash.freeCells`, documents | 6187f800, d536228b / merge of main bf6e8e86 | PASS on bf6e8e86: 3686 tests in 155 files, 100% lines (4594) and branches (3513), build OK | Done |
| 2 | review | doc-reviewer (six) | Wording of functional-specification, frontend-item-move, ui-design, architecture, frontend-character-sheet, new-item-location | f0680a3d | documents only | Done |
| 3 | 2 | frontend-developer | French name « Vue d'ensemble » on the character sheet too (side margin of its tabs computed again), facts of the review corrected, test of a failed read of the stash | 8d87cd3e, c8d4219c / 4ac8afb6 | PASS on c8d4219c: 3687 tests in 155 files, 100% lines (4594) and branches (3513), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Overview is the first sub-tab and the stash opens on it; each grid behaves as a normal grid; the stash sheet (TASK-153) reuses the component | user |
| 2026-12-23 | Three grids per row (two under 524 px of the container, one under 348 px), cells from 16 to 34 px: 17 px at 1440, about 18 px at 1100 | developer, accepted by the user |
| 2026-12-23 | The floating card opens beside the hovered grid, as everywhere, even when it covers a neighbour grid | user |
| 2026-12-23 | In French the name is « Vue d'ensemble » everywhere: the sub-tab « Vue globale » of the character sheet is renamed | user |
| 2026-12-23 | In the small cells the corner marks stay, reduced to 60 % | user |
| 2026-12-23 | Title of a grid: name, count of items, free cells (« Tab 1 (38) 33 free »); the line above gives the total; no number beside Overview; nothing remembered between two stashes | developer, shown to the user |
| 2026-12-23 | The tabs of the gems, runes and materials are not shown, as before | developer |

| Check | Result |
|---|---|
| Final runner | PASS on c8d4219c (same tree as the merge 4ac8afb6): 3687 tests in 155 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Screenshots on a test server (build of bf6e8e86) | 1440 x 900 and 1100 x 800, English: Overview open, five grids, titles and free cells; the bar of the tabs takes two rows at 1100 px |
| Not checked | hover, selection and drag with a real mouse in Overview; the French screen; the build of the last commit in a browser (French tabs of the character sheet near 800 px measured by the developer on a static page only) |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 29 findings, 29 accepted, 0 new, 0 stale |

Documents modified: functional-specification.md, frontend-item-move.md, frontend-character-sheet.md, ui-design.md, ui-design-character-sheet.md, architecture.md, new-item-location.md, testing.md.

Definition of Done item 3 left unchecked: the user guide, its screenshots and its PDF follow in TASK-147. Left for TASK-153: `StashGrids` needs a way to dim the items of a filter and to switch off the moves.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The shared stash of the Transfer tab opens on a first sub-tab Overview that shows the grids of its normal tabs together, three per row, each usable like a grid alone (hover, selection, drag and drop). The component StashGrids is ready for the stash sheet of TASK-153. The French name « Vue d'ensemble » is also the one of the character sheet. Merge commit 4ac8afb6 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
