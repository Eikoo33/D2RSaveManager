---
id: TASK-172
title: 'Histories: a late answer no longer replaces a newer one'
status: In Progress
assignee: []
created_date: '2026-12-23T18:27:30Z'
updated_date: '2026-12-23T18:27:46Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 180000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of the front end (2026-12-23), already noted in TASK-165. usePagedHistory.load (pagedHistory.ts) writes its answer without checking that it is the last request started. An older answer still on its way (the 5-second poll, Scan now, a previous click) can replace a newer one: the Scans tab can list unchanged scans under a ticked box, or the page of before, until the next poll. The module is shared with the Backups tab.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Only the answer of the last request started is shown, in the Scans and Backups histories: a test makes an older answer arrive after a newer one
- [ ] #2 A failure of an outdated request shows no error
- [ ] #3 frontend.md describes the rule
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
