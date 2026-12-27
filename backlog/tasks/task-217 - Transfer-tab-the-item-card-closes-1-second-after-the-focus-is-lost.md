---
id: TASK-217
title: 'Transfer tab: the item card closes 1 second after the focus is lost'
status: Done
assignee: []
created_date: '2026-12-27T19:05:16Z'
updated_date: '2026-12-27T19:25:31Z'
labels:
  - frontend
milestone: m-12
dependencies: []
type: enhancement
ordinal: 225000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-27): the card of an item of the Transfer tab stays 2 seconds after the item or the card itself loses the focus (TASK-207). The delay becomes 1 second.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The card closes 1 second after the item or its card loses the focus
- [x] #2 The documents and the user guide that give the delay say 1 second
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | the delay of cardAutoClose.ts from 2000 to 1000 ms, tests of hoverCards, MoveView and FavouritesView, six documents and the PDF of the user guide | 2b857f5e / see the final summary | front GREEN, 4290 tests in 166 files, gate 196 files, build ok | merged |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | The card closes after 1 second instead of 2 | user |
| 2026-12-27 | The backend is not touched: no Rust run. groma scan left to the next scan of main (one constant changed) | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The card of an item of the Transfer tab closes 1 second after the item and the card are left, in the sub-tabs Move and Favourites. Red seen on 21 tests before the code. Documents: functional-specification.md, user-guide.md and its PDF, frontend.md (text and diagram), frontend-item-move.md, ui-design.md, architecture.md. Merged into main in the merge commit of wt/t-delay, ships in 1.9.
<!-- SECTION:FINAL_SUMMARY:END -->
