---
id: TASK-138
title: The ids and the numbering of the items move to scan
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:27Z'
updated_date: '2026-12-21T21:23:42Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
modified_files:
  - backend/crates/d2r-app/src/error_messages/buffer.rs
  - backend/crates/d2r-app/src/error_messages/item_move.rs
  - backend/crates/d2r-app/src/facade/buffer_commands.rs
  - backend/crates/d2r-app/src/facade/favourites_commands.rs
  - backend/crates/d2r-app/src/facade/move_commands.rs
  - backend/crates/d2r-app/src/facade/tests.rs
  - backend/crates/d2r-app/src/facade/tests/buffer_commands.rs
  - backend/crates/d2r-app/src/facade/tests/favourites_commands.rs
  - backend/crates/d2r-app/src/facade/tests/move_commands.rs
  - backend/crates/d2r-app/src/favourites/favourite_items.rs
  - backend/crates/d2r-app/src/inbound/buffer_commands.rs
  - backend/crates/d2r-app/src/inbound/favourites_commands.rs
  - backend/crates/d2r-app/src/inbound/move_commands.rs
  - backend/crates/d2r-app/src/item_move.rs
  - backend/crates/d2r-app/src/item_move/buffer.rs
  - backend/crates/d2r-app/src/item_move/move_log.rs
  - backend/crates/d2r-app/src/item_move/move_request.rs
  - backend/crates/d2r-app/src/item_move/move_service.rs
  - backend/crates/d2r-app/src/item_move/move_service/series.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests/game_modes.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests/limited_charms.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests/logs.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests/potions.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests/series.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests/stash.rs
  - backend/crates/d2r-app/src/item_move/save_items.rs
  - backend/crates/d2r-app/src/models/buffer.rs
  - backend/crates/d2r-app/src/models/item_move.rs
  - backend/crates/d2r-app/src/scan.rs
  - backend/crates/d2r-app/src/scan/cached_read.rs
  - backend/crates/d2r-app/src/scan/homonyms.rs
  - backend/crates/d2r-app/src/scan/item_id.rs
  - backend/crates/d2r-app/src/scan/item_identities.rs
  - backend/crates/d2r-app/src/scan/item_key.rs
  - backend/crates/d2r-app/src/scan/item_keys.rs
  - backend/crates/d2r-app/src/scan/numbered_items.rs
  - backend/crates/d2r-app/src/scan/snapshot.rs
  - backend/crates/d2r-app/src/scan/stash_scan.rs
  - backend/crates/d2r-http/src/fakes/buffer_commands.rs
  - backend/crates/d2r-http/src/fakes/favourites_commands.rs
  - backend/crates/d2r-http/src/fakes/move_commands.rs
  - backend/crates/d2r-http/src/router/buffer/tests.rs
  - backend/crates/d2r-http/src/router/favourites/tests.rs
  - backend/crates/d2r-http/src/router/item_move.rs
  - backend/crates/d2r-http/src/router/item_move/tests.rs
  - backend/crates/d2r-http/src/router/item_move/tests/series.rs
  - backend/crates/d2r-http/src/router/tests.rs
  - backend/crates/d2r-server/src/services.rs
  - doc/procedures/new-item-location.md
  - doc/procedures/new-item-type.md
  - doc/procedures/new-language.md
  - doc/technical/architecture.md
  - doc/technical/rules-implementation.md
type: refactor
ordinal: 146000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Cut T4 (link scan -> item_move): item_move/item_id.rs (135 lines) and item_move/item_key.rs (192) go to scan/. item_move/save_items.rs (389) is split: Origin, NumberedItem, character_items, stash_items, numbered and listed go to scan/; owner_file, OwnerFileError and is_stash stay; NumberedItem::movable becomes a function of item_move, because it returns RefusedSource. Public path changes: d2r-http uses ItemId, OwnerId, ItemKey. About 45 citing files in d2r-app and 17 elsewhere. The procedures cite save_items 19 times. Easier after the task that moves save_files.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 item_id, item_key and the numbering of the items are in scan; scan no longer cites item_move
- [ ] #2 NumberedItem and the two listing functions stay pub(crate)
- [ ] #3 The procedures that cite save_items name each function at its new place
- [ ] #4 The lines of this cut are removed from the ledger of the layers gate
- [ ] #5 The golden files and openapi.yaml are unchanged, and the test names of d2r-app are the same as before, apart from their module path
- [ ] #6 architecture.md (tree, tables, diagrams), the procedures and llm.md name the moved items at their new place (checked with grep on the names touched)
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
| 2 | 1 | rust-developer | item_id.rs and item_key.rs move to scan/, the numbering of the items to scan/numbered_items.rs, movable becomes a function of item_move::save_items | a20414b1, 34244b11 / b0d920c3 | GATES OK in its worktree (cargo xtask verify --without-mutants), same test names, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The two tests the_items_of_a_character / of_a_shared_stash_are_numbered_and_listed_as_the_scan_does move whole to scan/numbered_items.rs: the test code of scan still cites item_move for movable and RefusedSource (the gate does not read test code). Splitting them would have added two tests | orchestrator |
<!-- SECTION:NOTES:END -->
