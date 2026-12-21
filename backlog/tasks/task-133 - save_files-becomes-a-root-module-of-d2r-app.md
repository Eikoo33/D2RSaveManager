---
id: TASK-133
title: save_files becomes a root module of d2r-app
status: Done
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:04Z'
updated_date: '2026-12-21T22:01:47Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
modified_files:
  - backend/crates/d2r-app/src/archive.rs
  - backend/crates/d2r-app/src/backup/copies.rs
  - backend/crates/d2r-app/src/backup/kept_copies.rs
  - backend/crates/d2r-app/src/backup/mode_files.rs
  - backend/crates/d2r-app/src/backup/older_copies.rs
  - backend/crates/d2r-app/src/backup/restore.rs
  - backend/crates/d2r-app/src/error_messages/item_move.rs
  - backend/crates/d2r-app/src/item_move/buffer.rs
  - backend/crates/d2r-app/src/item_move/move_service.rs
  - backend/crates/d2r-app/src/item_move/save_items.rs
  - backend/crates/d2r-app/src/lib.rs
  - backend/crates/d2r-app/src/save_files.rs
  - backend/crates/d2r-app/src/scan.rs
  - backend/crates/d2r-app/src/scan/cached_read.rs
  - backend/crates/d2r-app/src/scan/character_scan.rs
  - backend/crates/d2r-app/src/scan/homonyms.rs
  - backend/crates/d2r-app/src/scan/read_queries.rs
  - backend/crates/d2r-app/src/scan/snapshot.rs
  - backend/crates/d2r-app/src/scan/stash_scan.rs
  - backend/crates/d2r-app/src/settings.rs
  - backend/crates/d2r-app/src/testing/disk.rs
  - backend/crates/d2r-infra/tests/measure_store_queries.rs
  - backend/crates/d2r-server/src/logging.rs
  - doc/technical/architecture.md
  - doc/technical/rules-implementation.md
  - tools/groma-accepted.txt
type: refactor
ordinal: 141000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Cut T1 (link settings -> scan): scan/save_files.rs (326 lines, tests included) becomes the root module save_files. Public paths change in d2r-server (save_files::case_key) and in the tests of d2r-infra (character_files, is_archive_folder). One line of tools/groma-accepted.txt names scan/save_files.rs: its path is changed (approved by the user on 2026-12-21).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 scan/save_files.rs is the root module save_files, and settings no longer cites scan
- [x] #2 The line of tools/groma-accepted.txt names the new path, and groma lint reports no new finding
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
| 1 | 1 | rust-developer | scan/save_files.rs becomes the root module save_files; citing files and documents updated | f1f3e2ac / cd823f89 | GATES OK in its worktree (cargo xtask verify --without-mutants), same test names, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
scan/save_files.rs became the root module save_files; settings no longer cites scan. Checked on the merged result: cargo xtask verify --without-mutants GATES OK (3338 tests passed, 0 failed, 2 ignored), golden files and openapi.yaml unchanged, npm run test:coverage (2006 tests) and npm run build green; no change visible to the user, so the user guide is unchanged. groma scan after the merge: created 0, refreshed 122; lint: 31 findings, all accepted, 0 new. Merged into main by commit 807d11b8 (feature/app-module-layers); ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
