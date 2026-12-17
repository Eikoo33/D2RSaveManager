---
id: TASK-62
title: >-
  Bug: an existing archive folder named backup can no longer be renamed nor
  emptied
status: To Do
assignee: []
created_date: '2026-12-17T18:23:29Z'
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
- [ ] #1 Rust tests show the refusal before the fix for each case: rename the folder backup, move a character out of it, move an item of one of its characters
- [ ] #2 An existing archive folder named backup (any case) can be renamed to another name, and its characters and their items can be moved out
- [ ] #3 Creating a folder named backup or renaming another folder to backup is still refused
- [ ] #4 RG-ARC-05 and business-rules.md state the difference between an existing folder and a new name
- [ ] #5 cargo xtask verify --without-mutants is green
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
