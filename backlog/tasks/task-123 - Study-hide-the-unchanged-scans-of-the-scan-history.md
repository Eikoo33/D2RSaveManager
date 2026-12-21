---
id: TASK-123
title: 'Study: hide the unchanged scans of the scan history'
status: To Do
assignee: []
created_date: '2026-12-21T17:13:08Z'
labels:
  - frontend
  - backend
milestone: m-11
dependencies: []
type: spike
ordinal: 131000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the review of the Scans tab (TASK-110, finding 5): every scan is recorded, unchanged ones included. At the default settings an automatic scan runs every 10 minutes: 144 rows a day, 20 per page, and the user pages through unchanged rows to find one change. The mockup folds consecutive unchanged rows inside the loaded page; the user asked on 2026-12-21 for a study of a filter instead. The paging is done by the server, so a filter needs a parameter of the API. It is a study: its result is a proposal and a follow-up task, not code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The study says what the API would need (parameter, counts of the pager) and what it costs in the history store
- [ ] #2 The alternative without a change of the API (folding inside the loaded page) is compared, with its limits
- [ ] #3 The user chose a form, and the choice is a Backlog task or a recorded refusal
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
