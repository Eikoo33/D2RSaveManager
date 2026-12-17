---
id: TASK-51
title: 'Stash sheet: item card column from the top, beside the layout'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-17T13:55:18Z'
updated_date: '2026-12-17T17:11:42Z'
labels:
  - frontend
milestone: m-4
dependencies: []
type: bug
ordinal: 59000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User report (2026-12-17, screenshot of the shared stash sheet SC, 'Tous les onglets'): the right column holding the item card, its size line, the copies box (and now the Favourite lists box) only starts below the Disposition block, at the level of the item rows. The space to the right of the layout grids, under the tab filter bar, stays empty, and the card sits far down the page. The user wants this column moved up so that it runs the whole height of the sheet, starting just under the search / filter bar ("Filtrer les objets…"), beside the layout and the rows. Check whether the character sheet (CharacterDetail) has the same layout and, if so, ask the user whether it gets the same fix.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 On the shared stash sheet, the item card column starts just under the tab and filter bar, level with the top of the Disposition block
- [x] #2 The card column runs the whole height of the sheet beside the layout and the item rows, and the card stays visible while scrolling (sticky, as today)
- [x] #3 The layout grids and the item rows take the remaining width to the left of the column; nothing overlaps at common window widths
- [x] #4 Narrow windows keep a usable layout (the column goes below or the sheet stacks, as today)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
|---|---|---|---|---|---|---|
| 1 | F1 | frontend-developer | `StashDetail` "all tabs" view laid out like the one-tab view: layout in the left column above the list, card column on every row from the top; `single-tab` class removed | 32775a6 / d159cb7 | 1448 tests, 100%, build OK | done |
| 1 | D1 | orchestrator | on-screen check: overlap found at a 1440 px window (drawer ~500 px, left column 74 px, grids under the card); nothing committed | — | — | done (defect) |
| 2 | F2 | frontend-developer | adaptive: container query `stash-sheet` on `.detail`, from 766 px of sheet width (2 × 190 + 12 + 14 + 360) the card column from the top, below it the layout full width above the list and the card (pre-F1); same rule for one tab | f79efc9 / 8a6b07d | 1448 tests, 100%, build OK | done |
| 2 | D1b | orchestrator | on-screen check at 1440, 1731 / 1732 (switch between 765 and 766 px), 1920, 2560, one tab, Runes / Gems / Materials: no overlap, sticky card; stash-sheet.png (1440, narrow layout) unchanged, guide unchanged | — | — | done |
| 3 | V1 | runners | final check of the branch (front; backend unchanged) | 33a8b5c | front 82 files, 1448 tests, 100%, build OK | done |
| 4 | M1 | orchestrator | merge into `main`, runners on the merged result, groma scan and lint, push of `main`, branch deleted | 1e75835 | GATES OK, 2410 passed, 1 ignored, cmp identical; front 82 files, 1448 tests, 100%, build OK; groma: no change, 31 lint findings as before | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

| Date | Decision | By |
|---|---|---|
| 2026-12-17 | The card column of the shared stash sheet starts just under the filter bar and runs the whole height of the sheet, beside the layout and the item rows | user |
| 2026-12-17 | The character sheet already has its card column on the whole height (`.body` two columns, `.preview-column` from the top): not affected, so the question planned in the description is moot | orchestrator |
| 2026-12-17 | Work on branch `feature/stash-card-column` | orchestrator |
| 2026-12-17 | The placement depends on the width: from the room for two layout grids beside the card (766 px of sheet) the card column starts at the top, otherwise the previous layout (layout full width above) | user |
| 2026-12-17 | The one-tab view follows the same threshold, so the layout does not jump between one tab and all tabs; a CSS container query, no measuring in JavaScript | developer, accepted by the orchestrator |
| 2026-12-17 | No wide-layout screenshot in the guide: its screenshots are taken at 1440 (narrow layout) and the guide does not describe the card position | orchestrator |

### Known issues, not caused by this task

| Issue | Width |
|---|---|
| In the narrow layout the item list of the stash sheet is about 100 px wide (names truncated) and the card shows in a 200 px high row | 1440 window |
| The stash sheet drawer is too narrow to be usable (about 170 px) | 1100 window |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Shared stash sheet: the item card column starts at the top, beside the layout, merged into main by 1e75835 (feature/stash-card-column), shipped in release 1.5 (milestone m-4).

- StashDetail: the all-tabs and one-tab views share one placement; a CSS container query (stash-sheet, 766 px = room for two layout grids beside the 360 px card) puts the card column from the top beside the layout on a wide sheet, and keeps the previous layout (layout full width above the list and the card) on a narrow one, so nothing overlaps at a 1440 px window.
- Checked on screen at 1440, 1731 / 1732 (switch), 1920 and 2560 px, one tab and Runes / Gems / Materials; the user-guide screenshot (1440, narrow layout) and the guide are unchanged.
- Checks on the merged result: cargo xtask verify --without-mutants GATES OK (2410 passed, 1 ignored), npm run test:coverage 1448 tests 100% and build OK; groma unchanged.
- Known issues left, older than this task: at 1440 the item list of the stash sheet is about 100 px wide; at 1100 the drawer is unusable.
<!-- SECTION:FINAL_SUMMARY:END -->
