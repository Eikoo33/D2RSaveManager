---
id: TASK-136
title: The identity of an item moves to scan
status: Done
assignee:
  - '@claude'
created_date: '2026-12-21T17:58:18Z'
updated_date: '2026-12-21T22:01:48Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-132
modified_files:
  - backend/crates/d2r-app/src/collection.rs
  - backend/crates/d2r-app/src/collection/collection_service/dated_tests.rs
  - backend/crates/d2r-app/src/collection/dated_collection.rs
  - backend/crates/d2r-app/src/collection/dated_store.rs
  - backend/crates/d2r-app/src/collection/start_snapshot.rs
  - backend/crates/d2r-app/src/collection/trophy.rs
  - backend/crates/d2r-app/src/scan.rs
  - backend/crates/d2r-app/src/scan/item_identities.rs
  - backend/crates/d2r-app/src/scan/item_identity.rs
  - backend/crates/d2r-app/src/scan/mode_entries.rs
  - backend/crates/d2r-app/src/scan/snapshot.rs
  - backend/crates/d2r-infra/src/json_collection_store/dated.rs
  - doc/technical/architecture.md
  - doc/technical/rules-implementation.md
type: refactor
ordinal: 144000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Part of the removal of the dependency cycle between the modules of d2r-app (study TASK-103, decisions of the user of 2026-12-21 in its notes). No logic, API answer, file format nor text changes: code moves, paths change. Cut T5 (link scan -> collection): collection/item_identity.rs (138 lines) goes to scan/, and SeenItem (collection/dated_collection.rs) goes to scan/item_identities.rs. Public path changes: d2r-infra uses ItemIdentity in the collection store. The text form of an identity (id:..., content:...) is the same code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 ItemIdentity and SeenItem are defined in scan, and scan no longer cites collection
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
| 1 | 1 | rust-developer | collection/item_identity.rs moves to scan/, SeenItem to scan/item_identities.rs | 17b8b646 / 3786bc9c | GATES OK in its worktree (cargo xtask verify --without-mutants), same test names, golden files unchanged | merged into feature/app-module-layers |
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
ItemIdentity and SeenItem are defined in scan; scan no longer cites collection. Checked on the merged result: cargo xtask verify --without-mutants GATES OK (3338 tests passed, 0 failed, 2 ignored), golden files and openapi.yaml unchanged, npm run test:coverage (2006 tests) and npm run build green; no change visible to the user, so the user guide is unchanged. groma scan after the merge: created 0, refreshed 122; lint: 31 findings, all accepted, 0 new. Merged into main by commit 807d11b8 (feature/app-module-layers); ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
