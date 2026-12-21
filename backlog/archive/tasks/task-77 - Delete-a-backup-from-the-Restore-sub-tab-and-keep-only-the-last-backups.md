---
id: TASK-77
title: Delete a backup from the Restore sub-tab and keep only the last backups
status: Done
assignee: []
created_date: '2026-12-18T20:46:20Z'
updated_date: '2026-12-19T07:51:20Z'
labels:
  - backend
  - frontend
milestone: m-9
dependencies: []
modified_files:
  - CLAUDE.md
  - README.md
  - backend/Cargo.lock
  - backend/crates/d2r-app/src/backup.rs
  - backend/crates/d2r-app/src/backup/copies.rs
  - backend/crates/d2r-app/src/backup/explorer.rs
  - backend/crates/d2r-app/src/backup/kept_copies.rs
  - backend/crates/d2r-app/src/backup/recorded_backups.rs
  - backend/crates/d2r-app/src/backup/restore_error.rs
  - backend/crates/d2r-app/src/backup/trash.rs
  - backend/crates/d2r-app/src/error_messages.rs
  - backend/crates/d2r-app/src/error_messages/restore.rs
  - backend/crates/d2r-app/src/facade.rs
  - backend/crates/d2r-app/src/facade/tests.rs
  - backend/crates/d2r-app/src/folder_opener.rs
  - backend/crates/d2r-app/src/inbound.rs
  - backend/crates/d2r-app/src/inbound/restore_commands.rs
  - backend/crates/d2r-app/src/lib.rs
  - backend/crates/d2r-app/src/logs.rs
  - backend/crates/d2r-app/src/settings.rs
  - backend/crates/d2r-app/src/settings/settings_store.rs
  - backend/crates/d2r-app/src/testing.rs
  - backend/crates/d2r-app/src/testing/backup_target.rs
  - backend/crates/d2r-app/src/testing/folder_opener.rs
  - backend/crates/d2r-app/src/testing/settings_store.rs
  - backend/crates/d2r-app/src/testing/trash.rs
  - backend/crates/d2r-core/translations/en.json
  - backend/crates/d2r-core/translations/fr.json
  - backend/crates/d2r-http/src/api_error.rs
  - backend/crates/d2r-http/src/fakes.rs
  - backend/crates/d2r-http/src/fakes/restore_commands.rs
  - backend/crates/d2r-http/src/router.rs
  - backend/crates/d2r-http/src/router/backup_writes.rs
  - backend/crates/d2r-http/src/router/backup_writes/tests.rs
  - backend/crates/d2r-http/src/router/logs.rs
  - backend/crates/d2r-http/src/router/restore.rs
  - backend/crates/d2r-http/src/router/restore/tests.rs
  - backend/crates/d2r-http/src/router/tests.rs
  - backend/crates/d2r-http/src/views/state.rs
  - backend/crates/d2r-http/tests/contract_golden.rs
  - backend/crates/d2r-infra/Cargo.toml
  - backend/crates/d2r-infra/src/fs_backup_target.rs
  - backend/crates/d2r-infra/src/json_settings_store.rs
  - backend/crates/d2r-infra/src/lib.rs
  - backend/crates/d2r-infra/src/recycle_bin.rs
  - backend/crates/d2r-replay/src/index.rs
  - backend/crates/d2r-server/src/browser.rs
  - backend/crates/d2r-server/src/services.rs
  - backend/crates/d2r-server/src/startup.rs
  - backend/crates/d2r-server/tests/golden_replay.rs
  - backend/crates/d2r-server/tests/inventory_export.rs
  - backend/crates/d2r-server/tests/restore.rs
  - backend/testdata/openapi.yaml
  - backend/xtask/src/compare.rs
  - doc/development/development.md
  - doc/development/testing.md
  - doc/functional/business-rules.md
  - doc/functional/functional-specification.md
  - doc/functional/images/user-guide/backups.png
  - doc/functional/images/user-guide/restore-copies.png
  - doc/functional/user-guide.md
  - doc/procedures/new-language.md
  - doc/technical/api.md
  - doc/technical/architecture.md
  - doc/technical/configuration.md
  - doc/technical/data-model.md
  - doc/technical/frontend.md
  - doc/technical/openapi.yaml
  - doc/technical/rules-implementation.md
  - doc/technical/ui-design.md
  - frontend/public/user-guide.pdf
  - frontend/src/api.test.ts
  - frontend/src/api.ts
  - frontend/src/components/BackupRestore.test.ts
  - frontend/src/components/BackupRestore.vue
  - frontend/src/components/BackupSettings.test.ts
  - frontend/src/components/BackupSettings.vue
  - frontend/src/components/BackupView.test.ts
  - frontend/src/locales/en.ts
  - frontend/src/locales/fr.ts
type: feature
ordinal: 85000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request (2026-12-18). The Restore sub-tab of the Backups tab lists the dated backups of the game mode shown (Backlog task TASK-76: one folder per mode, YYYYMMDD-<suffix>). Today nothing ever deletes a backup. Two additions: (1) a button to delete a backup from the Restore sub-tab, after a confirmation; (2) an automatic deletion of the oldest backups once more than X are kept, X being a setting, 10 by default. To decide with the user before the first increment (question dialog): whether X counts the dated backups per game mode or the days over all modes; whether 0 or an empty value turns the automatic deletion off; whether the automatic deletion applies to the folders written before the game modes (YYYYMMDD without a suffix), which the application no longer lists; whether a deleted backup goes to the recycle bin or is removed for good; when the automatic deletion runs (after each backup). The rule 'the backup deletes nothing' of the documents changes with this task. Events to log: a backup deleted by the user, the backups deleted automatically, a deletion that failed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A delete button on each backup of the Restore sub-tab removes the dated folder of the game mode shown after a confirmation naming the day, and the list is read again
- [x] #2 Only a folder that the Restore sub-tab lists can be deleted: a name that is not a dated backup of the mode shown, or a path outside the backup folder, is refused
- [x] #3 A setting gives the number of backups kept, 10 by default, editable in the Backups tab, stored in settings.json and described in configuration.md
- [x] #4 After a backup, the oldest dated backups beyond the number kept are deleted; the backup just written is never deleted
- [x] #5 The open questions of the description are answered by the user and recorded in the decisions table before the first increment
- [x] #6 Each deletion (manual, automatic, failed) writes its line to the log, checked with log_capture and listed in the table 'What the logs record'
- [x] #7 business-rules.md, functional-specification.md, api.md, openapi.yaml, storage.md, the user guide and the golden files describe the deletion; the sentences saying that nothing is ever deleted are corrected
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
| 1 | 1 | rust-developer | DELETE /api/backup/copies/{day} to the recycle bin (Trash port, RecycleBin adapter with the trash crate), setting keptCopies (key backupKeptCopies, 10, 0 keeps everything), older backups removed per game mode after each backup, code BACKUP_RUNNING, log lines, contract, golden files, technical documents | 5f742a1e | first run red (one line of recorded_backups.rs not covered) | Done |
| 2 | 2 | rust-developer | Merge with TASK-79 and main (14 conflicts), one helper for the routes without an answer, deletions no longer replayed by xtask compare, coverage of unless_running | 6a9a3355, faca0420 | GATES OK, 2702 passed, 2 ignored | Done |
| 2 | 3 | frontend-developer | Delete button with a confirmation on each backup of the Restore sub-tab, field of the copies kept per game mode with its visible help, introduction of the tab corrected, i18n, frontend.md, ui-design.md | eddc9d9d / a705526b | 87 files, 1575 tests, gate without any gap, build green | Done |
| 3 | 4 | general-purpose and orchestrator | functional-specification.md (EF-COP-04, RG-COP-08, EF-RST-03, EF-RST-04, RG-RST-08), user guide, screenshots (backups.png retaken, restore-copies.png added), PDF, README, CLAUDE.md, testing.md | 583ab861 | | Done |
| 3 | 5 | orchestrator | Check on a copy, merge into main 97389783, groma (2 findings accepted by the user, 5 components described and grouped) | 97389783 | green | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-19 | The number of backups kept counts the dated backups of each game mode: each mode keeps its N most recent dated folders | user |
| 2026-12-19 | 0 (or an empty value, stored as 0) keeps everything: the automatic deletion is off; default 10 | user |
| 2026-12-19 | The folders YYYYMMDD without a mode suffix (written before the game modes) are counted too, as a group of their own: the N most recent are kept; they have no button since they are not listed | user |
| 2026-12-19 | The delete button sends the dated folder to the Windows recycle bin; the automatic deletion removes for good | user |
| 2026-12-19 | The automatic deletion runs after each backup; the backup just written is never deleted | user (description of the task) |

| 2026-12-19 | The manual deletion is refused while a backup runs; a failed automatic deletion is logged and does not fail the backup | orchestrator |
| 2026-12-19 | Dependency: the trash crate (MIT) for the recycle bin, behind a new port of d2r-app | orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-19 | The interface says clearly, next to the field of the number of backups kept, that the count is per game mode | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-19 | No property nor environment variable for the number kept; a negative value found in settings.json is read as 0 | developer, accepted by the orchestrator |
| 2026-12-19 | xtask compare never replays a deletion: a real folder of that name would go to the real recycle bin | orchestrator |
| 2026-12-19 | The help of the field does not mention the folders without a mode suffix, which the application does not list | orchestrator, told to the user |
| 2026-12-19 | Merge into main approved; the two groma findings accepted and the five new components described and grouped | user |

Check on a copy of the reference saves (2026-12-19), 2 copies kept: 3 folders of the Expansion mode and 2 folders without a suffix removed, the 2 newest of each group kept, a folder with an invalid date and a folder notes left; a negative number refused (400); the deletion of a backup of another mode, without a suffix, unknown or with .. refused (404); a listed backup deleted (204) and gone from the list; log lines as documented. Known: the trash crate describes itself as unmaintained on crates.io according to the developer (not checked by the orchestrator), no security advisory.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Each dated backup of the Restore sub-tab can be deleted after a confirmation: it goes to the Windows recycle bin, refused while a backup runs. A setting, 10 by default and 0 to keep everything, gives the number of dated backups kept per game mode; after each backup that ended without error the older ones are removed for good, the folders without a mode suffix forming a group of their own. The interface says that the count is per game mode. Requirements EF-COP-04, RG-COP-08, EF-RST-04, RG-RST-08. New dependency: trash (MIT). Runners green on the merged branch (GATES OK, 2702 passed, 2 ignored; front 1575 tests, gate without any gap, build green); groma: 30 findings, all accepted. Merge commit 97389783, ships in release 1.6.
<!-- SECTION:FINAL_SUMMARY:END -->
