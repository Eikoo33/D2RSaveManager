---
id: TASK-69
title: 'Groma: show only the findings not yet accepted'
status: Done
assignee: []
created_date: '2026-12-17T21:20:58Z'
updated_date: '2026-12-17T22:18:17Z'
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
- [x] #1 A finding of the accepted list is not shown; a finding outside it, or a new function joining an accepted group, is shown with its files and lines
- [x] #2 A line of the list that Groma no longer reports, in whole or in part, is listed as to remove or trim
- [x] #3 The exit code is 0 only without new finding nor stale line; an error of groma is reported, never read as no finding
- [x] #4 The list, its rules and the command are documented, and CLAUDE.md names the command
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | T1 | orchestrator | tools/groma_lint.py, its tests and the accepted list | f55bf518 / 3546c044 | 12 Python tests; GATES OK; front 1456 tests | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | A script and a versioned list, rather than excluding files in Groma (they would leave the map) | user |
| 2026-12-17 | 28 lines from the analysis, then onKey and the four routes of the buffer and the favourites: 30 lines | user |
| 2026-12-17 | Written in Python, which no Groma scanner reads: the map is unchanged | orchestrator |
| 2026-12-17 | A failed scanner stops the script, since its findings would be incomplete | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
python3 tools/groma_lint.py shows only the findings outside tools/groma-accepted.txt, and the lines of the list that Groma no longer reports. Documents: development.md, architecture.md, llm.md, CLAUDE.md. Result on main: 30 findings, 30 accepted, 0 new. Merge commit 3546c044, ships in 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
