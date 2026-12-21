---
id: TASK-140
title: Each domain reports its own errors
status: Done
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:36Z'
updated_date: '2026-12-21T22:01:50Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
  - TASK-135
modified_files:
  - backend/crates/d2r-app/src/archive.rs
  - backend/crates/d2r-app/src/archive/archive_error_reports.rs
  - backend/crates/d2r-app/src/backup.rs
  - backend/crates/d2r-app/src/backup/backup_error_reports.rs
  - backend/crates/d2r-app/src/backup/restore_error_reports.rs
  - backend/crates/d2r-app/src/collection.rs
  - backend/crates/d2r-app/src/collection/collection_error_reports.rs
  - backend/crates/d2r-app/src/collection/dated_blocked_error_reports.rs
  - backend/crates/d2r-app/src/data.rs
  - backend/crates/d2r-app/src/data/data_error_reports.rs
  - backend/crates/d2r-app/src/error_messages.rs
  - backend/crates/d2r-app/src/export.rs
  - backend/crates/d2r-app/src/export/export_error_reports.rs
  - backend/crates/d2r-app/src/favourites.rs
  - backend/crates/d2r-app/src/favourites/favourites_error_reports.rs
  - backend/crates/d2r-app/src/item_move.rs
  - backend/crates/d2r-app/src/item_move/buffer_error_reports.rs
  - backend/crates/d2r-app/src/item_move/move_error_reports.rs
  - backend/crates/d2r-app/src/scan.rs
  - backend/crates/d2r-app/src/scan/scan_error_reports.rs
  - backend/crates/d2r-app/src/settings.rs
  - backend/crates/d2r-app/src/settings/settings_error_reports.rs
  - doc/development/testing.md
  - doc/procedures/game-data-update.md
  - doc/procedures/new-game-mode.md
  - doc/procedures/new-item-location.md
  - doc/procedures/new-language.md
  - doc/technical/architecture.md
  - doc/technical/rules-implementation.md
type: refactor
ordinal: 148000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Cut T8 (links error_messages -> nine domains and models), form chosen by the user: error_messages.rs keeps ErrorCode, ErrorReport, ToErrorReport, NoCharacterSelected, read_error_message, save_error_message and its helpers. Each impl ToErrorReport for an error goes to the domain of that error: the seven files of error_messages/ (2,525 lines) and five impl blocks of error_messages.rs, with their tests. The helpers (bad_request, io_error, not_found, error, owned, store_message) become pub(crate). No public path changes. The procedures cite error_messages 14 times. Needs SaveError moved first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 error_messages cites no domain module: it holds the codes, the report, the trait and the helpers
- [x] #2 Each impl ToErrorReport sits in the domain of its error, with its tests
- [x] #3 Every API error keeps its code, status and message in both languages
- [x] #4 The procedures that cite error_messages say where a new error of a domain is reported
- [x] #5 The lines of this cut are removed from the ledger of the layers gate
- [x] #6 The golden files and openapi.yaml are unchanged, and the test names of d2r-app are the same as before, apart from their module path
- [x] #7 architecture.md (tree, tables, diagrams), the procedures and llm.md name the moved items at their new place (checked with grep on the names touched)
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
| 3 | 1 | rust-developer | each impl ToErrorReport moves to a <topic>_error_reports.rs file of the domain of its error; error_messages keeps the codes, the report, the trait and the helpers | dcb44b6e / 599f33b7 | GATES OK in its worktree (cargo xtask verify --without-mutants), same test names, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The files are named <topic>_error_reports.rs, not _errors.rs: backup/restore_errors.rs would have been one letter away from backup/restore_error.rs, which defines RestoreError | developer, accepted by the orchestrator |
| 2026-12-21 | Eight helpers of error_messages.rs become pub(crate): bad_request, io_error, not_found, error, owned, store_message, store_path, folder_name_message | developer, accepted by the orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Each impl ToErrorReport sits in the domain of its error; error_messages cites no domain module. Checked on the merged result: cargo xtask verify --without-mutants GATES OK (3338 tests passed, 0 failed, 2 ignored), golden files and openapi.yaml unchanged, npm run test:coverage (2006 tests) and npm run build green; no change visible to the user, so the user guide is unchanged. groma scan after the merge: created 0, refreshed 122; lint: 31 findings, all accepted, 0 new. Merged into main by commit 807d11b8 (feature/app-module-layers); ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
