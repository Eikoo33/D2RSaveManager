---
id: TASK-97
title: Test that keeps the error codes of the front end in step with the backend
status: In Progress
assignee: []
created_date: '2026-12-20T16:59:55Z'
updated_date: '2026-12-20T18:40:28Z'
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
- [ ] #1 A test fails when a code the backend can answer is missing from ApiErrorCode
- [ ] #2 A test fails when ApiErrorCode holds a code the backend never answers
- [ ] #3 doc/development/testing.md describes the check
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-20 | Release 1.7 | user |
| 2026-12-20 | The contract openapi.yaml is the reference: a Rust test checks the backend answers exactly its codes, a front-end test checks ApiErrorCode holds them all and nothing else; no generated code | user |
<!-- SECTION:NOTES:END -->
