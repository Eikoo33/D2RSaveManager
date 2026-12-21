---
id: TASK-114
title: with_zip written with with_body in the router
status: Done
assignee: []
created_date: '2026-12-21T13:58:02Z'
updated_date: '2026-12-21T14:19:48Z'
labels:
  - backend
milestone: m-10
dependencies: []
type: refactor
ordinal: 122000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
groma lint reports `with_body` and `with_zip` (backend/crates/d2r-http/src/router.rs) as the same shape. Both build a handler that reads the body of the request and refuse a body that axum could not read. `with_zip` also checks that the body is a zip (`zip_body`). About 12 lines are shared. Found after the merge of TASK-86. The user asked for a refactor task on 2026-12-21.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The reading of the body and the refusal of an unreadable body are written once in router.rs
- [x] #2 Every route keeps its answers and its error codes: golden files and contract unchanged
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
| 2026-12-21 | with_body and with_zip share one private function reading_body that builds the handler and refuses an unreadable body | developer |
| 2026-12-21 | reading_body joins the accepted groma group of the handler builders: the accepted line is extended to four functions | user |

| Check | Result |
| --- | --- |
| Rust runner on the three refactors merged (5c7e54fb) | GATES OK, 3289 passed, 2 ignored, openapi copies identical |
| Front end | not touched by the three refactors; last runner green on the same front tree (106 files, 1945 tests, 100 %, build OK) |
| groma scan and lint on main | 31 findings, 31 accepted, 0 new, 0 stale lines |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
reading_body (router.rs) builds the handler that reads the body and refuses an unreadable one. with_body and with_zip call it; with_zip keeps its zip check and its size limit. No route, golden file nor contract changed. Work commit 393ab447, merge commit d1c6e37e on main; ships in release 1.7.
<!-- SECTION:FINAL_SUMMARY:END -->
