---
id: TASK-62
title: >-
  Bug: an existing archive folder named backup can no longer be renamed nor
  emptied
status: Done
assignee: []
created_date: '2026-12-17T18:23:29Z'
updated_date: '2026-12-17T18:45:18Z'
labels:
  - backend
milestone: m-4
dependencies: []
references:
  - backend/crates/d2r-app/src/archive.rs
  - backend/crates/d2r-app/src/item_move/save_items.rs
priority: high
type: bug
ordinal: 70000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of 1.4..main on 2026-12-17 (read in the code, not reproduced in the application). Since restores from a backup, the name `backup` is reserved, but `validate_folder_name` applies the rule to existing folders too: the old name in `rename_folder` (`archive.rs`, around line 221), the source folder in `plan()` (around line 304) and the folder of the owner in `item_move/save_items.rs` (around line 58). RG-ARC-05 keeps such a folder listed when it holds a `.d2s`, and the error `error.restore.setAsideFolderInUse` tells the user to rename it, which the application refuses. The only way out is Windows Explorer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Rust tests show the refusal before the fix for each case: rename the folder backup, move a character out of it, move an item of one of its characters
- [x] #2 An existing archive folder named backup (any case) can be renamed to another name, and its characters and their items can be moved out
- [x] #3 Creating a folder named backup or renaming another folder to backup is still refused
- [x] #4 RG-ARC-05 and business-rules.md state the difference between an existing folder and a new name
- [x] #5 cargo xtask verify --without-mutants is green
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
| 1 | R2 | rust-developer | existing_folder / resolve_existing_folder, used by the rename, the move out and the owner of an item | e27f1f6f / 6a64244b | red confirmed (3), then gates OK, 12 mutants caught | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Fixed with the other defects of the review on one branch, feature/review-fixes | orchestrator |
| 2026-12-17 | Accepted only while it holds a .d2s (RG-ARC-05): the folder of the versions set aside stays out of reach; new names and move targets still refuse backup | orchestrator |

| Check | Result |
|---|---|
| rust-test-runner on the merged branch: cargo xtask verify --without-mutants | GATES OK, 2426 passed, 0 failed, 1 ignored |
| frontend-test-runner on the merged content: npm run test:coverage, npm run build | 1455 tests passed, 100% lines and branches, build OK |
| User guide | no change needed: no described behaviour nor screenshot changed |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An existing archive folder named backup (a .d2s at its top) can be renamed, its characters and their items moved out. Creating it, renaming to it, moving into it and deleting it stay refused, and the folder of the versions set aside stays out of reach. Not covered: restoring a character of such a folder from a backup (restore.rs), left to the user. Merge commit on main: 6be03710. Ships in release 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
