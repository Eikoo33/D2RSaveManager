---
id: TASK-174
title: 'Front end: the French left in the code is translated to English'
status: In Progress
assignee: []
created_date: '2026-12-23T18:27:40Z'
updated_date: '2026-12-23T18:27:47Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: chore
ordinal: 182000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Request of the user (2026-12-23): translate at once the French left in the code of the front end, instead of waiting for each file to be touched. Measure of the day: about 40 files with French comments (about 170 lines) and about 31 test files with French test names (about 170 names), outside locales/. No behaviour changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No comment, test name (describe, it) nor identifier in French is left in frontend/ (src, scripts, configuration), outside the data that stay French (locales/fr.ts, French strings expected by tests)
- [ ] #2 A test name cited in doc/ is updated with its translation (grep)
- [ ] #3 No behaviour changes: the same number of tests pass, coverage stays 100%
- [ ] #4 CLAUDE.md no longer says that untouched files wait for their turn
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
