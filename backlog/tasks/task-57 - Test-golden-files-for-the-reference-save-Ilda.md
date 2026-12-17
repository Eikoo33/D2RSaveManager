---
id: TASK-57
title: 'Test: golden files for the reference save Ilda'
status: Done
assignee: []
created_date: '2026-12-17T17:59:41Z'
updated_date: '2026-12-17T19:10:00Z'
labels:
  - backend
milestone: m-4
dependencies: []
type: chore
ordinal: 65000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the documentation audit (TASK-52). Ilda.d2s is the only reference save without a describe/en and describe/fr golden file (golden_describe.rs has no Ilda case) and without an /api/character golden request (d2r-replay API_REQUESTS). User decision (2026-12-17): add them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 golden_describe.rs covers Ilda in en and fr, with its golden files generated and reviewed
- [x] #2 API_REQUESTS holds the /api/character request of Ilda, its golden files generated in en and fr, the contract validation green
- [x] #3 backend/testdata/golden/README.md and the request count of api.md / development.md updated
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
| 1 | R4 | rust-developer | Golden files of Ilda: describe and /api/character, en and fr | 21e8d236 / 3c03ae75 | RED confirmed, then GATES OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | One branch for the latent bugs and chores of the audit, feature/latent-fixes | orchestrator |
| 2026-12-17 | Same pattern as Valhara; the expected counts of xtask compare and of the contract test are derived from the added request, api.md gives no count | orchestrator |

| Check | Result |
|---|---|
| Front end | 1459 tests, 82 files, 100% lines and branches, build OK |
| Backend | cargo xtask verify --without-mutants: GATES OK, 2428 passed, 1 ignored |
| Merged code | identical to the code tested (empty diff of backend/ and frontend/) |
| groma scan, groma lint | 32 findings, unchanged |
| User guide | nothing to change |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Ilda has her describe and API golden files in both languages; 173 golden requests, no existing file changed. Merge commit 3c03ae75, ships in 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
