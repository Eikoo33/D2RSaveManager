---
id: TASK-116
title: 'Refactor: AppFacade::new cut into smaller builders'
status: Done
assignee: []
created_date: '2026-12-21T15:24:26Z'
updated_date: '2026-12-21T17:13:04Z'
labels:
  - backend
milestone: m-11
dependencies:
  - TASK-102
type: refactor
ordinal: 124000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
`AppFacade::new` (backend/crates/d2r-app/src/facade.rs) is 143 lines: it assembles every service and holds the closure run after each scan. TASK-102 only moves code and leaves it whole. The user asked for a task of its own on 2026-12-21, to do after TASK-102.

Open question, to ask when the task is launched: private builder functions per domain, or a builder type.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 AppFacade::new reads as a short list of steps, each one a named private function
- [x] #2 The order of the steps of the closure run after each scan is unchanged: favourites refreshed, then collection recorded
- [x] #3 No behaviour changes: golden files and openapi.yaml unchanged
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | new cut into named private functions, private struct Shared, test of the order of the step after each scan, architecture.md | 2ee8d4d3, db587f40 / 06faffe2 | GATES OK, 3290 passed, 0 failed, 2 ignored | Done |
| 1 | 2 | doc-reviewer, orchestrator | wording of architecture.md, SharedCollections named, row of recorded_scans completed, testing.md 3290 | 4de895e2 (branch) / 06faffe2 | doc_links 0 problems | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | Form of the split: private named functions, no builder type | user |
| 2026-12-21 | Launched after TASK-102 is merged into main, not in parallel with it | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | Private struct Shared, without method, carries the settings, the saves, the clock, the library, the game and the write lock from one step to the next | developer, accepted by the user |
| 2026-12-21 | No test pinned the order of the step after each scan (the two steps swapped left the 1451 tests green): the test each_scan_refreshes_the_favourite_lists_before_it_records_the_collection was added first | developer, accepted by the orchestrator |

| Check | Result |
| --- | --- |
| Front end | not rerun: frontend/ untouched |
| groma scan and lint after the merge | created 0; 31 findings, 31 accepted, 0 new |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
AppFacade::new goes from 140 to 68 lines: it reads as a list of named private functions, with a private struct Shared for what the steps share. The order of the step after each scan (favourite lists, then collections) is now pinned by a test. No behaviour change: golden files and openapi.yaml unchanged, GATES OK with 3290 tests. Merge commit 06faffe2 on main, pushed; ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
