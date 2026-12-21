---
id: TASK-112
title: One write with its log for the global and the dated collection
status: Done
assignee: []
created_date: '2026-12-21T13:57:47Z'
updated_date: '2026-12-21T14:19:47Z'
labels:
  - backend
milestone: m-10
dependencies: []
type: refactor
ordinal: 120000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
groma lint reports `write` (backend/crates/d2r-app/src/collection/collection_service.rs) and `write_dated` (collection/dated_service.rs) as the same shape. Each writes its collection through its own port and logs a failure the same way: an error the first time, debug while the disk keeps failing. Found after the merge of TASK-86. The user asked for a refactor task on 2026-12-21.

Open question, to ask when the task is launched: one shared function for the log of a failed write, or one generic write over the two ports.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The rule of the log of a failed write (error first, debug while it keeps failing) is written once
- [x] #2 The log lines of both collections keep their exact text and level, checked by the existing log_capture tests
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
| 2026-12-21 | One shared function for the rule of the log of a failed write; each service keeps its write through its own port and its error type; no generic write | user |
| 2026-12-21 | The shared function takes the error as a Display reference, not a generic, so that one body is covered | developer |

| Check | Result |
| --- | --- |
| Rust runner on the three refactors merged (5c7e54fb) | GATES OK, 3289 passed, 2 ignored, openapi copies identical |
| Front end | not touched by the three refactors; last runner green on the same front tree (106 files, 1945 tests, 100 %, build OK) |
| groma scan and lint on main | 31 findings, 31 accepted, 0 new, 0 stale lines |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
log_unwritable (collection_service.rs) holds the rule of the log of a failed write: an error the first time, debug while the disk keeps failing. write and write_dated call it; the four log texts and their levels are unchanged. Work commit 87628189, merge commit b1ba1591 on main; ships in release 1.7.
<!-- SECTION:FINAL_SUMMARY:END -->
