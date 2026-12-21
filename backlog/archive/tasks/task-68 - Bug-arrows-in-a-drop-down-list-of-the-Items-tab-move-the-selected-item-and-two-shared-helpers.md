---
id: TASK-68
title: >-
  Bug: arrows in a drop-down list of the Items tab move the selected item, and
  two shared helpers
status: Done
assignee: []
created_date: '2026-12-17T21:18:50Z'
updated_date: '2026-12-17T22:18:16Z'
labels:
  - frontend
  - backend
milestone: m-4
dependencies: []
priority: medium
type: bug
ordinal: 76000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the analysis of the 32 findings of groma lint on 2026-12-17. (1) ItemsView.vue: onKey is listened to on the whole layout and does not spare the select elements (sockets, owner, sort): with one of them focused, the up and down arrows change the selected item and the default action is prevented, so the option does not change. CharacterDetail.vue already ignores a SELECT target. Found by reading the code. (2) The item id of a request body is parsed the same way in router/buffer.rs, router/favourites.rs and router/item_move.rs, whose parse_item_id can be shared. (3) itemOwner of ItemMoveDialog.vue duplicates recordOwner of ownerLabel.ts. The 29 other findings are kept as they are: same shape, different role, or one to five lines in independent modules.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With a drop-down list of the Items tab focused, the up and down arrows leave the selected item unchanged and their default action is not prevented
- [x] #2 From the search field and the results, the arrows still move the selection
- [x] #3 The item id of a request body is parsed by one function, with unchanged answers (golden files unchanged)
- [x] #4 ItemMoveDialog uses recordOwner of ownerLabel.ts, with the same owner texts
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | F1 | frontend-developer | arrows left to the drop-down lists; recordOwner shared | 5bd08ecc / b0e618d1 | 1456 tests, 82 files, 100%, build OK | Done |
| 1 | R1 | rust-developer | item_id shared by the move, the buffer and the favourites | c616406f / b0e618d1 | GATES OK, 2451 passed, 1 ignored | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | The three corrections are made before 1.5, the 29 other findings left as they are | user |
| 2026-12-17 | series_item keeps its own order of refusals (missing id, cell, invalid id), so it does not use item_id | developer, accepted by the orchestrator |

| Check | Result |
|---|---|
| Red of the arrows test | failure on defaultPrevented, then green on the three lists |
| Mutations of the diff | 5 mutants, all unviable: nothing verified by them, the routes are held by their existing tests |
| Golden files, openapi.yaml | unchanged, identical copies |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In the Items tab, the arrows of a focused drop-down list change its option and no longer the selected item. The item id of a request body is parsed by one function, and ItemMoveDialog uses recordOwner. Documents: frontend.md, testing.md; the user guide does not describe this behaviour. Groma: 30 findings instead of 32. Merge commit b0e618d1, ships in 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
