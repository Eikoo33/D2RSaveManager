---
id: TASK-135
title: SaveError moves next to SaveStoreError
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:12Z'
updated_date: '2026-12-21T21:23:38Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
modified_files:
  - backend/crates/d2r-app/src/collection/collection_service/rune_tests.rs
  - backend/crates/d2r-app/src/error_messages.rs
  - backend/crates/d2r-app/src/history/scan_history.rs
  - backend/crates/d2r-app/src/models/saves.rs
  - backend/crates/d2r-app/src/save_store.rs
  - backend/crates/d2r-app/src/scan.rs
  - backend/crates/d2r-app/src/scan/character_scan.rs
  - backend/crates/d2r-app/src/scan/snapshot.rs
  - backend/crates/d2r-app/src/scan/stash_scan.rs
  - backend/crates/d2r-http/src/router/tests.rs
  - backend/crates/d2r-http/src/views/history.rs
  - backend/crates/d2r-http/src/views/of_snapshot.rs
  - backend/crates/d2r-http/src/views/saves.rs
  - doc/technical/architecture.md
type: refactor
ordinal: 143000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Cut T3 (link models -> scan): the enum SaveError and its impl Serialize (scan.rs) go to save_store.rs. Public path changes: d2r-http uses scan::SaveError. The JSON written is the same code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 SaveError is defined in save_store, and models no longer cites scan for it
- [ ] #2 The lines of this cut are removed from the ledger of the layers gate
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
| 1 | 1 | rust-developer | SaveError and its Serialize move from scan.rs to save_store.rs | cc88d75b / d95a06d3 | GATES OK in its worktree (cargo xtask verify --without-mutants), same test names, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->
