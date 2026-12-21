---
id: TASK-134
title: The port of the game process becomes a root module of d2r-app
status: Done
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:08Z'
updated_date: '2026-12-21T22:01:47Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
modified_files:
  - backend/crates/d2r-app/src/archive.rs
  - backend/crates/d2r-app/src/backup.rs
  - backend/crates/d2r-app/src/backup/backup_scheduler.rs
  - backend/crates/d2r-app/src/backup/restore.rs
  - backend/crates/d2r-app/src/facade.rs
  - backend/crates/d2r-app/src/facade/application.rs
  - backend/crates/d2r-app/src/facade/tests.rs
  - backend/crates/d2r-app/src/facade/tray.rs
  - backend/crates/d2r-app/src/game_process.rs
  - backend/crates/d2r-app/src/item_move/move_service.rs
  - backend/crates/d2r-app/src/item_move/move_service/series.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests.rs
  - backend/crates/d2r-app/src/lib.rs
  - backend/crates/d2r-app/src/scan/scan_scheduler.rs
  - backend/crates/d2r-infra/src/game_probe.rs
  - backend/crates/d2r-server/src/services.rs
  - backend/crates/d2r-server/src/startup.rs
  - backend/crates/d2r-server/tests/collection_backups.rs
  - backend/crates/d2r-server/tests/data_zip.rs
  - backend/crates/d2r-server/tests/empty_game_mode.rs
  - backend/crates/d2r-server/tests/golden_replay.rs
  - backend/crates/d2r-server/tests/inventory_export.rs
  - backend/crates/d2r-server/tests/restore.rs
  - doc/technical/architecture.md
type: refactor
ordinal: 142000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Cut T2 (links scan -> backup, archive -> backup, item_move -> backup): backup/game_process.rs (136 lines: GameProbe, GameProcess) becomes the root module game_process. Public paths change in d2r-infra and d2r-server (GameProbe). The file logs nothing, so no log category changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 backup/game_process.rs is the root module game_process; scan, archive and item_move no longer cite backup for it
- [x] #2 The lines of this cut are removed from the ledger of the layers gate
- [x] #3 The golden files and openapi.yaml are unchanged, and the test names of d2r-app are the same as before, apart from their module path
- [x] #4 architecture.md (tree, tables, diagrams), the procedures and llm.md name the moved items at their new place (checked with grep on the names touched)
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
| 1 | 1 | rust-developer | backup/game_process.rs becomes the root module game_process; citing files and documents updated | a463badf / e6c2ab8c | GATES OK in its worktree (cargo xtask verify --without-mutants), same test names, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
backup/game_process.rs became the root module game_process; scan, archive and item_move no longer cite backup for it. Checked on the merged result: cargo xtask verify --without-mutants GATES OK (3338 tests passed, 0 failed, 2 ignored), golden files and openapi.yaml unchanged, npm run test:coverage (2006 tests) and npm run build green; no change visible to the user, so the user guide is unchanged. groma scan after the merge: created 0, refreshed 122; lint: 31 findings, all accepted, 0 new. Merged into main by commit 807d11b8 (feature/app-module-layers); ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
