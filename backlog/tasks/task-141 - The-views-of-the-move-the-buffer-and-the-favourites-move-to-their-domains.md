---
id: TASK-141
title: The views of the move, the buffer and the favourites move to their domains
status: Done
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:41Z'
updated_date: '2026-12-21T22:01:51Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
modified_files:
  - CLAUDE.md
  - backend/crates/d2r-app/src/error_messages/item_move.rs
  - backend/crates/d2r-app/src/facade/favourites_commands.rs
  - backend/crates/d2r-app/src/facade/tests/favourites_commands.rs
  - backend/crates/d2r-app/src/favourites.rs
  - backend/crates/d2r-app/src/favourites/favourite_items.rs
  - backend/crates/d2r-app/src/favourites/favourites_view.rs
  - backend/crates/d2r-app/src/inbound/favourites_commands.rs
  - backend/crates/d2r-app/src/item_move.rs
  - backend/crates/d2r-app/src/item_move/buffer_view.rs
  - backend/crates/d2r-app/src/item_move/move_answer.rs
  - backend/crates/d2r-app/src/models.rs
  - backend/crates/d2r-http/src/fakes/favourites_commands.rs
  - backend/crates/d2r-http/src/router/buffer.rs
  - backend/crates/d2r-http/src/router/favourites.rs
  - backend/crates/d2r-http/src/router/favourites/tests.rs
  - backend/crates/d2r-http/src/router/item_move.rs
  - doc/procedures/game-data-update.md
  - doc/procedures/new-class-or-skills.md
  - doc/procedures/new-item-quality-or-field.md
  - doc/technical/architecture.md
  - doc/technical/data-model.md
type: refactor
ordinal: 149000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Cut T9 (links models -> item_move, models -> favourites): models/buffer.rs (397 lines) and models/item_move.rs (683) go to item_move/, models/favourites.rs (175) goes to favourites/. Public paths change in d2r-http (BufferView, MoveAnswer, SeriesAnswer, SeriesItemAnswer, FavouritesView, BufferedFavourites, FavouritesBufferResult). Once this task and the other eight cuts are merged, the ledger of the layers gate is empty and the cycle is gone.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The three files are in item_move and favourites, and models cites neither
- [x] #2 The lines of this cut are removed from the ledger of the layers gate
- [x] #3 data-model.md names the moved DTOs at their new place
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
| 2 | 1 | rust-developer | models/item_move.rs to item_move/move_answer.rs, models/buffer.rs to item_move/buffer_view.rs, models/favourites.rs to favourites/favourites_view.rs | 904d64b8 / abe8b438 | GATES OK in its worktree (cargo xtask verify --without-mutants), same test names, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | File names: item_move/move_answer.rs, item_move/buffer_view.rs, favourites/favourites_view.rs | developer, accepted by the orchestrator |
| 2026-12-21 | item_move now cites models for ContentHash: a downward link (layer 7 to 4), then to scan after TASK-143 | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The views of the item move, the buffer and the favourites left models for item_move and favourites. Checked on the merged result: cargo xtask verify --without-mutants GATES OK (3338 tests passed, 0 failed, 2 ignored), golden files and openapi.yaml unchanged, npm run test:coverage (2006 tests) and npm run build green; no change visible to the user, so the user guide is unchanged. groma scan after the merge: created 0, refreshed 122; lint: 31 findings, all accepted, 0 new. Merged into main by commit 807d11b8 (feature/app-module-layers); ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
