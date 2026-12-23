---
id: TASK-175
title: 'Backups state and scan owners: a late answer no longer replaces a newer one'
status: In Progress
assignee: []
created_date: '2026-12-23T18:45:40Z'
updated_date: '2026-12-23T18:45:55Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 183000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by TASK-172 (2026-12-23). Two readings have no guard against a late answer. In backups.ts, a periodic reading of api.backup() started before the end of Back up now can land after its answer: the old state comes back until the next reading, and finishedRuns goes up twice too many, which reads the list of dated backups again for nothing; keepOverview() also receives the answers of the save and of the backup, so the rule of order has to be decided, not only a request number. In scans.ts, readOwners() has no guard either, at each new store.revision (low risk).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A reading of the backups state that started before a newer answer (reading, save or backup) never replaces it: a test makes the older answer arrive last
- [ ] #2 finishedRuns counts each finished run once
- [ ] #3 readOwners keeps the answer of its last request only
- [ ] #4 frontend.md describes the rule
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
