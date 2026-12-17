---
id: TASK-51
title: 'Stash sheet: item card column from the top, beside the layout'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-17T13:55:18Z'
updated_date: '2026-12-17T15:50:48Z'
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
- [ ] #1 On the shared stash sheet, the item card column starts just under the tab and filter bar, level with the top of the Disposition block
- [ ] #2 The card column runs the whole height of the sheet beside the layout and the item rows, and the card stays visible while scrolling (sticky, as today)
- [ ] #3 The layout grids and the item rows take the remaining width to the left of the column; nothing overlaps at common window widths
- [ ] #4 Narrow windows keep a usable layout (the column goes below or the sheet stacks, as today)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
|---|---|---|---|---|---|---|
| 1 | F1 | frontend-developer | `StashDetail` "all tabs" view: the layout moves into the left column (row 1, above the list) and the card column spans every row from the top, as in the one-tab view; layout grids wrap within the left column; sticky card kept; narrow windows unchanged | — | — | to do |
| 1 | D1 | orchestrator | screenshots of the stash sheet (stash-sheet.png and any other showing the all-tabs view), PDF | — | — | to do |
| 2 | V1 | runners | final check of the branch | — | — | to do |
| 3 | M1 | orchestrator | merge into `main` when the user says the task is finished | — | — | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

| Date | Decision | By |
|---|---|---|
| 2026-12-17 | The card column of the shared stash sheet starts just under the filter bar and runs the whole height of the sheet, beside the layout and the item rows | user |
| 2026-12-17 | The character sheet already has its card column on the whole height (`.body` two columns, `.preview-column` from the top): not affected, so the question planned in the description is moot | orchestrator |
| 2026-12-17 | Work on branch `feature/stash-card-column` | orchestrator |
<!-- SECTION:NOTES:END -->
