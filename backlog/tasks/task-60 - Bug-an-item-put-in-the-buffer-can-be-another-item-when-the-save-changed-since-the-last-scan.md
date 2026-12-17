---
id: TASK-60
title: >-
  Bug: an item put in the buffer can be another item when the save changed since
  the last scan
status: Done
assignee: []
created_date: '2026-12-17T18:23:24Z'
updated_date: '2026-12-17T18:45:18Z'
labels:
  - backend
milestone: m-4
dependencies: []
references:
  - backend/crates/d2r-app/src/item_move/buffer.rs
  - backend/crates/d2r-app/src/facade.rs
priority: high
type: bug
ordinal: 68000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of 1.4..main on 2026-12-17 (read in the code, not reproduced in the application). The API names an item by its game identifier, but the facade turns it into an order number from the snapshot of the last scan, and `BufferService::reference` (`item_move/buffer.rs`, around line 255) takes the item at that number in the file read again, without checking its identifier. If the game saved in between, another item enters the buffer, and can be moved later; a favourite list reports it under the name of the favourite. Both the single add and the favourite list go through this path.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A Rust test where the file changed since the scan (the item at that number has another identifier) puts the wrong item in the buffer before the fix
- [x] #2 An item put in the buffer, alone or through a favourite list, always carries the game identifier requested; otherwise it is refused and the buffer is unchanged for it
- [x] #3 business-rules.md states the rule, and api.md and openapi.yaml are updated if an error code changes
- [x] #4 cargo xtask verify --without-mutants is green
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | R1 | rust-developer | ScannedItem (number and identifier seen by the scan), check in BufferService, ITEM_CHANGED, contract | 06c194dc / 4b9610ab | red confirmed (7), then gates OK, 10 mutants, 0 missed | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Fixed with the other defects of the review on one branch, feature/review-fixes | orchestrator |
| 2026-12-17 | An item whose identifier differs is refused with the existing code ITEM_CHANGED and its text, like the move; no search elsewhere in the file | orchestrator |

| Check | Result |
|---|---|
| rust-test-runner on the merged branch: cargo xtask verify --without-mutants | GATES OK, 2426 passed, 0 failed, 1 ignored |
| frontend-test-runner on the merged content: npm run test:coverage, npm run build | 1455 tests passed, 100% lines and branches, build OK |
| User guide | no change needed: no described behaviour nor screenshot changed |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An item put in the buffer, alone or through a favourite list, must have the game identifier the last scan saw; otherwise it is refused (ITEM_CHANGED), or reported as not found for a list. Items present twice in their own save are checked too. Merge commit on main: 6be03710. Ships in release 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
