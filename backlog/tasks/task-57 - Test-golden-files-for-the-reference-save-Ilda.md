---
id: TASK-57
title: 'Test: golden files for the reference save Ilda'
status: To Do
assignee: []
created_date: '2026-12-17T17:59:41Z'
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
- [ ] #1 golden_describe.rs covers Ilda in en and fr, with its golden files generated and reviewed
- [ ] #2 API_REQUESTS holds the /api/character request of Ilda, its golden files generated in en and fr, the contract validation green
- [ ] #3 backend/testdata/golden/README.md and the request count of api.md / development.md updated
- [ ] #4 cargo xtask verify --without-mutants is green
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
