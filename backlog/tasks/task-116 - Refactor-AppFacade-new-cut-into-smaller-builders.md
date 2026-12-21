---
id: TASK-116
title: 'Refactor: AppFacade::new cut into smaller builders'
status: In Progress
assignee: []
created_date: '2026-12-21T15:24:26Z'
updated_date: '2026-12-21T16:06:13Z'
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
- [ ] #1 AppFacade::new reads as a short list of steps, each one a named private function
- [ ] #2 The order of the steps of the closure run after each scan is unchanged: favourites refreshed, then collection recorded
- [ ] #3 No behaviour changes: golden files and openapi.yaml unchanged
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
| --- | --- | --- |
| 2026-12-21 | Form of the split: private named functions, no builder type | user |
| 2026-12-21 | Launched after TASK-102 is merged into main, not in parallel with it | user |
<!-- SECTION:NOTES:END -->
