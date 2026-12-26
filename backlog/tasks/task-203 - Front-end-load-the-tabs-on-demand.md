---
id: TASK-203
title: 'Front end: load the tabs on demand'
status: In Progress
assignee: []
created_date: '2026-12-26T17:14:11Z'
updated_date: '2026-12-26T17:39:22Z'
labels:
  - frontend
milestone: m-12
dependencies: []
type: enhancement
ordinal: 211000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's decision (2026-12-26): the build of the front end warns that a chunk is larger than 500 kB after minification. The user chose to split the application instead of raising the limit of the warning: the views are loaded on demand (dynamic import), so that no chunk passes the limit. Open points, to ask when the task is launched: which views are split (each tab, the character sheet, the overlay pages), what the user sees while a view loads.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 npm run build prints no chunk-size warning
- [ ] #2 Each tab still opens, also when the backend serves the built front end
- [ ] #3 frontend.md and development.md describe the split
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
| 2026-12-26 | Split: each tab and the character sheet, each in its own file | user |
| 2026-12-26 | While a view loads: a discreet text Loading, shown only if the load takes more than a fraction of a second | user |
<!-- SECTION:NOTES:END -->
