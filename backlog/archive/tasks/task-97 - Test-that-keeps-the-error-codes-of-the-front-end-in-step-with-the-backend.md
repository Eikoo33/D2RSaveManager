---
id: TASK-97
title: Test that keeps the error codes of the front end in step with the backend
status: Done
assignee: []
created_date: '2026-12-20T16:59:55Z'
updated_date: '2026-12-20T20:09:19Z'
labels:
  - frontend
  - backend
milestone: m-10
dependencies: []
type: task
ordinal: 105000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The front end lists the error codes of the API in the type ApiErrorCode (frontend/src/api.ts). The backend defines them in d2r-http. Nothing compares the two lists: a code added or renamed in the backend can stay unknown to the front end. Found by the wording review of TASK-94 (CHARACTER_NOT_FOUND was documented while the backend answers NOT_FOUND).

Open questions, to ask when the task is launched:
- which release (milestone) it goes into;
- where the single list lives: generated from the contract openapi.yaml, or a test on each side that reads the same file.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test fails when a code the backend can answer is missing from ApiErrorCode
- [x] #2 A test fails when ApiErrorCode holds a code the backend never answers
- [x] #3 doc/development/testing.md describes the check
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
|---|---|---|
| 2026-12-20 | Release 1.7 | user |
| 2026-12-20 | The contract openapi.yaml is the reference: a Rust test checks the backend answers exactly its codes, a front-end test checks ApiErrorCode holds them all and nothing else; no generated code | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by b17d5e9d, ships in release 1.7. The contract openapi.yaml is the reference of the error codes. A Rust test checks that the backend answers exactly its 49 codes (ErrorCode and HttpErrorCode, listed by the macro listed_codes). A front-end test checks that API_ERROR_CODES of api.ts holds them all and nothing else. Documents: testing.md, api.md, frontend.md, architecture.md. No change visible to the user: guide unchanged. Runners on the merged code (branch tip 1a34c6a4, identical code on main): Rust GATES OK, 3065 passed, 2 ignored; front end 105 files, 1798 tests, 100% lines and branches, build OK. groma after the merges: 30 findings, 30 accepted, 0 new, 0 stale line.
<!-- SECTION:FINAL_SUMMARY:END -->
