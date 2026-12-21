---
id: TASK-143
title: The DTOs of the API move to their domains and models disappears
status: Done
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:51Z'
updated_date: '2026-12-21T22:01:52Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
  - TASK-141
modified_files:
  - CLAUDE.md
  - backend/crates/d2r-app/src/archive.rs
  - backend/crates/d2r-app/src/archive/archive_dto.rs
  - backend/crates/d2r-app/src/backup.rs
  - backend/crates/d2r-app/src/backup/copies.rs
  - backend/crates/d2r-app/src/backup/restore.rs
  - backend/crates/d2r-app/src/backup/restore_dto.rs
  - backend/crates/d2r-app/src/collection.rs
  - backend/crates/d2r-app/src/collection/backup_copies.rs
  - backend/crates/d2r-app/src/collection/backup_copies/dated_tests.rs
  - backend/crates/d2r-app/src/collection/backup_copies/tests.rs
  - backend/crates/d2r-app/src/collection/collection_dto.rs
  - backend/crates/d2r-app/src/collection/collection_service.rs
  - backend/crates/d2r-app/src/collection/collection_service/dated_tests.rs
  - backend/crates/d2r-app/src/collection/collection_service/rune_tests.rs
  - backend/crates/d2r-app/src/collection/collection_service/tests.rs
  - backend/crates/d2r-app/src/collection/collection_service/view_tests.rs
  - backend/crates/d2r-app/src/collection/collection_view.rs
  - backend/crates/d2r-app/src/collection/dated_collections_dto.rs
  - backend/crates/d2r-app/src/collection/dated_restore.rs
  - backend/crates/d2r-app/src/collection/dated_service.rs
  - backend/crates/d2r-app/src/data.rs
  - backend/crates/d2r-app/src/data/data_dto.rs
  - backend/crates/d2r-app/src/data/data_import.rs
  - backend/crates/d2r-app/src/export.rs
  - backend/crates/d2r-app/src/export/export_dto.rs
  - backend/crates/d2r-app/src/export/grouping.rs
  - backend/crates/d2r-app/src/export/inventory.rs
  - backend/crates/d2r-app/src/export/rows.rs
  - backend/crates/d2r-app/src/facade/archive_commands.rs
  - backend/crates/d2r-app/src/facade/collection_commands.rs
  - backend/crates/d2r-app/src/facade/data_commands.rs
  - backend/crates/d2r-app/src/facade/dated_collections.rs
  - backend/crates/d2r-app/src/facade/log_commands.rs
  - backend/crates/d2r-app/src/facade/restore_commands.rs
  - backend/crates/d2r-app/src/facade/tests/collection_commands.rs
  - backend/crates/d2r-app/src/facade/tests/data_commands.rs
  - backend/crates/d2r-app/src/facade/tests/dated_collections.rs
  - backend/crates/d2r-app/src/facade/tests/favourites_commands.rs
  - backend/crates/d2r-app/src/facade/tests/move_commands.rs
  - backend/crates/d2r-app/src/facade/tests/restore_commands.rs
  - backend/crates/d2r-app/src/favourites/favourite_items.rs
  - backend/crates/d2r-app/src/favourites/favourite_list.rs
  - backend/crates/d2r-app/src/favourites/favourites_view.rs
  - backend/crates/d2r-app/src/inbound/archive_commands.rs
  - backend/crates/d2r-app/src/inbound/collection_commands.rs
  - backend/crates/d2r-app/src/inbound/data_commands.rs
  - backend/crates/d2r-app/src/inbound/log_commands.rs
  - backend/crates/d2r-app/src/inbound/restore_commands.rs
  - backend/crates/d2r-app/src/item_move/buffer_view.rs
  - backend/crates/d2r-app/src/item_move/move_answer.rs
  - backend/crates/d2r-app/src/lib.rs
  - backend/crates/d2r-app/src/logs.rs
  - backend/crates/d2r-app/src/logs/log_line.rs
  - backend/crates/d2r-app/src/logs/logs_dto.rs
  - backend/crates/d2r-app/src/logs/recent_logs.rs
  - backend/crates/d2r-app/src/models.rs
  - backend/crates/d2r-app/src/scan.rs
  - backend/crates/d2r-app/src/scan/character_scan.rs
  - backend/crates/d2r-app/src/scan/homonyms.rs
  - backend/crates/d2r-app/src/scan/item_search.rs
  - backend/crates/d2r-app/src/scan/items_dto.rs
  - backend/crates/d2r-app/src/scan/quests_dto.rs
  - backend/crates/d2r-app/src/scan/read_queries.rs
  - backend/crates/d2r-app/src/scan/saves_dto.rs
  - backend/crates/d2r-app/src/scan/search_index.rs
  - backend/crates/d2r-app/src/scan/sets_and_uniques_dto.rs
  - backend/crates/d2r-app/src/scan/skills_dto.rs
  - backend/crates/d2r-app/src/scan/snapshot.rs
  - backend/crates/d2r-app/src/scan/stash_scan.rs
  - backend/crates/d2r-app/src/scan/statistics_dto.rs
  - backend/crates/d2r-http/src/fakes/archive_commands.rs
  - backend/crates/d2r-http/src/fakes/collection_commands.rs
  - backend/crates/d2r-http/src/fakes/data_commands.rs
  - backend/crates/d2r-http/src/fakes/log_commands.rs
  - backend/crates/d2r-http/src/fakes/restore_commands.rs
  - backend/crates/d2r-http/src/router.rs
  - backend/crates/d2r-http/src/router/archive/tests.rs
  - backend/crates/d2r-http/src/router/collection.rs
  - backend/crates/d2r-http/src/router/collection/tests.rs
  - backend/crates/d2r-http/src/router/data.rs
  - backend/crates/d2r-http/src/router/data/tests.rs
  - backend/crates/d2r-http/src/router/export/tests.rs
  - backend/crates/d2r-http/src/router/favourites/tests.rs
  - backend/crates/d2r-http/src/router/logs.rs
  - backend/crates/d2r-http/src/router/logs/tests.rs
  - backend/crates/d2r-http/src/router/restore.rs
  - backend/crates/d2r-http/src/router/restore/tests.rs
  - backend/crates/d2r-http/src/router/tests.rs
  - backend/crates/d2r-http/src/views/archive.rs
  - backend/crates/d2r-http/src/views/of_snapshot.rs
  - backend/crates/d2r-http/src/views/saves.rs
  - backend/crates/d2r-server/src/logging.rs
  - backend/crates/d2r-server/src/services.rs
  - doc/procedures/game-data-update.md
  - doc/procedures/new-class-or-skills.md
  - doc/procedures/new-item-location.md
  - doc/procedures/new-item-quality-or-field.md
  - doc/technical/architecture.md
  - doc/technical/data-model.md
  - doc/technical/rules-implementation.md
  - tools/groma-accepted.txt
type: refactor
ordinal: 151000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Move T11, chosen by the user against the recommendation of the study (which kept models as a shared module): after the views of the move, the buffer and the favourites have moved, the fourteen files left in models/ go to their domains (items, saves, quests, skills, statistics, sets_and_uniques to scan; collection, dated_collections to collection; and so on), and models disappears. 59 files of d2r-app and 27 of the other crates cite models:: (194 places). The documentation names models about 40 times, CLAUDE.md included. Open points to ask at the start: the domain of each of the fourteen files, shown as a table; where the DTOs that belong to no single domain go; whether the layers of the gate change.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The module models no longer exists: each DTO is defined in the domain that builds it
- [x] #2 The layers file of the gate no longer lists models, and the ledger stays empty
- [x] #3 data-model.md, architecture.md, the procedures, llm.md and CLAUDE.md name each DTO at its new place
- [x] #4 The golden files and openapi.yaml are unchanged, and the test names of d2r-app are the same as before, apart from their module path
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
| 4 | 1 | rust-developer | the thirteen files of models/ move to their domains as <topic>_dto.rs; models disappears; models removed from the layers file (26c35c57) | c99fb96f, 6232f7bf, d7a5e5d1 / 90bc0e05 | GATES OK in its worktree (cargo xtask verify --without-mutants), same test names, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | Domain of each file: archive -> archive; collection, dated_collections -> collection; data -> data; export -> export; logs -> logs; restore -> backup; items, quests, saves, sets_and_uniques, skills, statistics -> scan. No DTO is left without a domain | user |
| 2026-12-21 | The thirteen files take the suffix _dto in their domain: archive/archive_dto.rs (archive becomes a folder), backup/restore_dto.rs, collection/collection_dto.rs, collection/dated_collections_dto.rs, data/data_dto.rs, export/export_dto.rs, logs/logs_dto.rs, scan/items_dto.rs, quests_dto.rs, saves_dto.rs, sets_and_uniques_dto.rs, skills_dto.rs, statistics_dto.rs | user |
| 2026-12-21 | Layers of the gate: models leaves the layers file, nothing else changes | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The module models is gone: each DTO is defined in its domain, in a file named <topic>_dto.rs. Checked on the merged result: cargo xtask verify --without-mutants GATES OK (3338 tests passed, 0 failed, 2 ignored), golden files and openapi.yaml unchanged, npm run test:coverage (2006 tests) and npm run build green; no change visible to the user, so the user guide is unchanged. groma scan after the merge: created 0, refreshed 122; lint: 31 findings, all accepted, 0 new. Merged into main by commit 807d11b8 (feature/app-module-layers); ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
