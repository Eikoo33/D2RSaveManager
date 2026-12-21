---
id: TASK-142
title: Invalidate moves to scan::library
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:45Z'
updated_date: '2026-12-21T21:25:43Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
modified_files:
  - backend/crates/d2r-app/src/archive.rs
  - backend/crates/d2r-app/src/backup/restore.rs
  - backend/crates/d2r-app/src/item_move/move_service.rs
  - backend/crates/d2r-app/src/item_move/move_service/tests.rs
  - backend/crates/d2r-app/src/scan/library.rs
  - doc/technical/architecture.md
type: refactor
ordinal: 150000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Move T10, kept by the user: backup/restore.rs and item_move/move_service.rs cite archive for the trait Invalidate only, whose one real impl is for SaveLibrary. Invalidate and its three impl blocks (archive.rs) go to scan::library. Three citing files, none outside d2r-app. item_move then comes down one layer: the layers file of the gate is updated.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Invalidate is defined in scan::library; backup and item_move no longer cite archive for it
- [ ] #2 The layers file of the gate gives item_move its new layer
- [ ] #3 The golden files and openapi.yaml are unchanged, and the test names of d2r-app are the same as before, apart from their module path
- [ ] #4 architecture.md (tree, tables, diagrams), the procedures and llm.md name the moved items at their new place (checked with grep on the names touched)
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
| 1 | 1 | rust-developer | Invalidate and its three impls move from archive.rs to scan/library.rs | ad48e605 / 05b37bc9 | GATES OK in its worktree (cargo xtask verify --without-mutants), same test names, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | item_move goes from layer 7 to layer 6: it cites nothing above scan (layer 5), and archive, collection and export neither cite it nor are cited by it. Runner: GATES OK, 3336 tests, no layers message | orchestrator |
<!-- SECTION:NOTES:END -->
