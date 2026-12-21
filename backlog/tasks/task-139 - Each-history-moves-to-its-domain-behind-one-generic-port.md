---
id: TASK-139
title: Each history moves to its domain, behind one generic port
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:31Z'
updated_date: '2026-12-21T21:23:40Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
modified_files:
  - backend/crates/d2r-app/src/backup.rs
  - backend/crates/d2r-app/src/backup/backup_history.rs
  - backend/crates/d2r-app/src/backup/recorded_backups.rs
  - backend/crates/d2r-app/src/facade.rs
  - backend/crates/d2r-app/src/facade/application.rs
  - backend/crates/d2r-app/src/facade/tests/data_commands.rs
  - backend/crates/d2r-app/src/history.rs
  - backend/crates/d2r-app/src/history/history_store.rs
  - backend/crates/d2r-app/src/inbound.rs
  - backend/crates/d2r-app/src/lib.rs
  - backend/crates/d2r-app/src/logs/log_line.rs
  - backend/crates/d2r-app/src/scan.rs
  - backend/crates/d2r-app/src/scan/recorded_scans.rs
  - backend/crates/d2r-app/src/scan/scan_history.rs
  - backend/crates/d2r-app/src/scan/scan_scheduler.rs
  - backend/crates/d2r-app/src/testing/history_store.rs
  - backend/crates/d2r-app/src/testing/log_capture.rs
  - backend/crates/d2r-http/src/fakes.rs
  - backend/crates/d2r-http/src/router/tests.rs
  - backend/crates/d2r-http/src/views/history.rs
  - backend/crates/d2r-infra/src/data_folder.rs
  - backend/crates/d2r-infra/src/json_history_store.rs
  - doc/development/testing.md
  - doc/procedures/new-language.md
  - doc/technical/architecture.md
  - doc/technical/storage.md
  - tools/groma-accepted.txt
type: refactor
ordinal: 147000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Cut T6 (links history -> scan, history -> backup), form chosen by the user: history/scan_history.rs (810 lines) goes to scan/, history/backup_history.rs (278) to backup/. history keeps guarded.rs, RunPage, HistoryPageSize and page_of. The port HistoryStore, which names both data types today, becomes one generic port HistoryStore<T>. Touches JsonHistoryStore (d2r-infra), FakeHistoryStore, Ports::Histories of facade.rs and 5 files of d2r-http. The two moved log lines keep the category history (decision of the user: no change for the reader of the log): two rows are added to CATEGORIES of d2r_app::logs::log_line, before the rows of scan and backup. One line of tools/groma-accepted.txt names both files: its paths are changed (approved by the user on 2026-12-21).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The history of the scans is in scan, the history of the backups in backup, and history cites neither
- [ ] #2 One generic port HistoryStore<T> serves both histories, in d2r-app, d2r-infra and the fakes
- [ ] #3 The log lines of both histories still carry the category history, checked by a test with log_capture
- [ ] #4 The histories written to the data folder are byte-identical to before
- [ ] #5 The line of tools/groma-accepted.txt names the new paths, and groma lint reports no new finding
- [ ] #6 The lines of this cut are removed from the ledger of the layers gate
- [ ] #7 The golden files and openapi.yaml are unchanged, and the test names of d2r-app are the same as before, apart from their module path
- [ ] #8 architecture.md (tree, tables, diagrams), the procedures and llm.md name the moved items at their new place (checked with grep on the names touched)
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | scan_history.rs moves to scan/, backup_history.rs to backup/, generic port HistoryStore<T>, two rows of CATEGORIES keep the category history | e9150a3f, 4345f70f, ab9c95de / 74fb594e | GATES OK in its worktree, 3293 tests, the baseline names plus the three new tests, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | HistoryStore<T> has load and save; T is the stored content (ScanHistoryData, BackupHistoryData); JsonHistoryStore and FakeHistoryStore keep one type with two impls | developer, accepted by the orchestrator |
| 2026-12-21 | Three tests added: the category history of each moved log line, and captured_with_targets of log_capture, which they need | developer, accepted by the orchestrator |
| 2026-12-21 | history::guarded becomes pub(crate): both moved histories use Guarded | developer, accepted by the orchestrator |
<!-- SECTION:NOTES:END -->
