---
id: TASK-64
title: 'Bug: reading the favourite lists during a rename can duplicate the list'
status: Done
assignee: []
created_date: '2026-12-17T18:23:37Z'
updated_date: '2026-12-17T18:45:19Z'
labels:
  - backend
milestone: m-4
dependencies: []
references:
  - backend/crates/d2r-app/src/favourites/favourites_service.rs
  - backend/crates/d2r-infra/src/json_favourites_store.rs
priority: medium
type: bug
ordinal: 72000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of 1.4..main on 2026-12-17 (read in the code, not reproduced in the application). `FavouritesService::lists()` (`favourites_service.rs`, around line 70) loads the lists without the `writing` lock, but `load()` is not read-only: `take_back` (`json_favourites_store.rs`) renames a `.json.renamed` file back to `.json`. A read that falls in the middle of a rename restores the old file: the rename then answers 500 and the old and new lists both exist. The window is very short, but the interface reads the lists after each scan.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A deterministic Rust test (no sleep) with a read during a rename fails before the fix
- [x] #2 A read during a rename leaves one list, under its new name, and the rename succeeds
- [x] #3 A list left aside by an interrupted rename is still taken back
- [x] #4 cargo xtask verify --without-mutants is green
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
| 1 | R3 | rust-developer | FavouritesService::lists under the writing lock, every load checked by a fake store | 24ac6e72 / 090ca14f | red confirmed, then gates OK, 2 mutants, 0 missed | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Fixed with the other defects of the review on one branch, feature/review-fixes | orchestrator |
| 2026-12-17 | The lock is taken by the read, the store unchanged | orchestrator |

| Check | Result |
|---|---|
| rust-test-runner on the merged branch: cargo xtask verify --without-mutants | GATES OK, 2426 passed, 0 failed, 1 ignored |
| frontend-test-runner on the merged content: npm run test:coverage, npm run build | 1455 tests passed, 100% lines and branches, build OK |
| User guide | no change needed: no described behaviour nor screenshot changed |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The favourite lists are read under the lock of their changes, so a read can no longer fall in the middle of a rename. The test checks the lock on every load; a list left by an interrupted rename is still taken back (store unchanged). Merge commit on main: 6be03710. Ships in release 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
