---
id: TASK-114
title: with_zip written with with_body in the router
status: In Progress
assignee: []
created_date: '2026-12-21T13:58:02Z'
updated_date: '2026-12-21T13:58:21Z'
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
- [ ] #1 The reading of the body and the refusal of an unreadable body are written once in router.rs
- [ ] #2 Every route keeps its answers and its error codes: golden files and contract unchanged
- [ ] #3 groma lint no longer reports the finding, and no line of tools/groma-accepted.txt is added for it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
