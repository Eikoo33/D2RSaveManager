---
id: TASK-137
title: The data shared with backup move below the domains
status: Done
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:22Z'
updated_date: '2026-12-21T22:01:49Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
modified_files:
  - backend/crates/d2r-app/src/backup/collection_copies.rs
  - backend/crates/d2r-app/src/backup/copies.rs
  - backend/crates/d2r-app/src/backup/recorded_backups.rs
  - backend/crates/d2r-app/src/backup/restore.rs
  - backend/crates/d2r-app/src/collection/backup_copies.rs
  - backend/crates/d2r-app/src/collection/backup_copies/tests.rs
  - backend/crates/d2r-app/src/collection/collection_service/dated_tests.rs
  - backend/crates/d2r-app/src/collection/copy_store.rs
  - backend/crates/d2r-app/src/collection/dated_service.rs
  - backend/crates/d2r-app/src/data/data_import.rs
  - backend/crates/d2r-app/src/error_messages/collection.rs
  - backend/crates/d2r-app/src/error_messages/dated_blocked.rs
  - backend/crates/d2r-app/src/exclusive_work.rs
  - backend/crates/d2r-app/src/facade/collection_commands.rs
  - backend/crates/d2r-app/src/facade/data_commands.rs
  - backend/crates/d2r-app/src/facade/restore_commands.rs
  - backend/crates/d2r-app/src/facade/tests/dated_collections.rs
  - backend/crates/d2r-app/src/lib.rs
  - backend/crates/d2r-app/src/storage_layout.rs
  - backend/crates/d2r-http/src/router/collection/tests.rs
  - doc/technical/architecture.md
  - doc/technical/rules-implementation.md
type: refactor
ordinal: 145000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Cut T7 (links collection -> backup, data -> backup): ExclusiveWork (backup/recorded_backups.rs) goes to the new root module exclusive_work; DatedFolder (backup/copies.rs) and SET_ASIDE_DIR (backup/restore.rs) go to the new root module storage_layout; COPY_FILE, DATED_COPY_FILE and TROPHIES_COPY_FILE (backup/collection_copies.rs) go to collection::copy_store. The module names were approved by the user. Only the tests of d2r-http use ExclusiveWork from outside.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 exclusive_work and storage_layout exist as root modules and hold the items named; the three constants are in collection::copy_store
- [x] #2 collection and data no longer cite backup
- [x] #3 The lines of this cut are removed from the ledger of the layers gate
- [x] #4 The golden files and openapi.yaml are unchanged, and the test names of d2r-app are the same as before, apart from their module path
- [x] #5 architecture.md (tree, tables, diagrams), the procedures and llm.md name the moved items at their new place (checked with grep on the names touched)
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
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | ExclusiveWork to exclusive_work, DatedFolder and SET_ASIDE_DIR to storage_layout, the three copy file names to collection::copy_store | 04b1fa4b / 47983eb1 | GATES OK in its worktree (cargo xtask verify --without-mutants), same test names, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
New root modules exclusive_work and storage_layout; the three copy file names are in collection::copy_store; collection and data no longer cite backup. Checked on the merged result: cargo xtask verify --without-mutants GATES OK (3338 tests passed, 0 failed, 2 ignored), golden files and openapi.yaml unchanged, npm run test:coverage (2006 tests) and npm run build green; no change visible to the user, so the user guide is unchanged. groma scan after the merge: created 0, refreshed 122; lint: 31 findings, all accepted, 0 new. Merged into main by commit 807d11b8 (feature/app-module-layers); ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
