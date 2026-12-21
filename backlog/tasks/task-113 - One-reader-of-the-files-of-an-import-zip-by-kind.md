---
id: TASK-113
title: One reader of the files of an import zip by kind
status: Done
assignee: []
created_date: '2026-12-21T13:57:55Z'
updated_date: '2026-12-21T14:19:47Z'
labels:
  - backend
milestone: m-10
dependencies: []
type: refactor
ordinal: 121000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
groma lint reports `dated_collections`, `trophies` and `collections` of `CheckedImport` (backend/crates/d2r-app/src/data/data_import.rs) as the same shape: each filters the files of the zip by kind and gives the game mode with the content. Found after the merge of TASK-86. The user asked for a refactor task on 2026-12-21.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The three readings of the zip by kind share one piece of code
- [x] #2 The inspection and the import give the same answers: golden files and contract unchanged
- [x] #3 groma lint no longer reports the finding, and no line of tools/groma-accepted.txt is added for it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | One private generic reader of_kind in CheckedImport, with accessors on CheckedContent and DataFile::collection_mode; a first form with three closures was dropped because groma still reported it | developer |

| Check | Result |
| --- | --- |
| Rust runner on the three refactors merged (5c7e54fb) | GATES OK, 3289 passed, 2 ignored, openapi copies identical |
| Front end | not touched by the three refactors; last runner green on the same front tree (106 files, 1945 tests, 100 %, build OK) |
| groma scan and lint on main | 31 findings, 31 accepted, 0 new, 0 stale lines |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
CheckedImport reads the files of the zip by kind through one generic reader, of_kind. The three readers hold in one line each. One test added for the new paths; no golden file nor contract changed. Work commit 663e448e, merge commit 0f55b451 on main; ships in release 1.7.
<!-- SECTION:FINAL_SUMMARY:END -->
