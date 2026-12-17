---
id: TASK-69
title: 'Groma: show only the findings not yet accepted'
status: In Progress
assignee: []
created_date: '2026-12-17T21:20:58Z'
updated_date: '2026-12-17T21:21:03Z'
labels:
  - docs
milestone: m-4
dependencies: []
priority: low
type: chore
ordinal: 77000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
groma lint 0.8.0 has no way to ignore a finding, so the same false positives (same shape, different role) come back at every run. User decision of 2026-12-17: a script of the repository runs groma lint, compares its findings with a versioned list of accepted ones (file and function, no line number, with the reason) and shows only the new ones. The 29 findings analysed on 2026-12-17 are the starting list; a new line requires the user's approval.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A finding of the accepted list is not shown; a finding outside it, or a new function joining an accepted group, is shown with its files and lines
- [ ] #2 A line of the list that Groma no longer reports, in whole or in part, is listed as to remove or trim
- [ ] #3 The exit code is 0 only without new finding nor stale line; an error of groma is reported, never read as no finding
- [ ] #4 The list, its rules and the command are documented, and CLAUDE.md names the command
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
