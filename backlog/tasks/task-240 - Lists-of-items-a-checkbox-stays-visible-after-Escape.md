---
id: TASK-240
title: 'Lists of items: a checkbox stays visible after Escape'
status: Done
assignee: []
created_date: '2026-12-29T10:56:17Z'
updated_date: '2026-12-29T12:42:45Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: bug
ordinal: 248000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In a list of items of a sheet, the checkbox of a row shows on hover. After the user selects an item and presses Escape, the checkbox of this row stays visible, although nothing is selected any more. Seen by the user on 2026-12-29 (Items tab of a character).

Cause: `.hover-check-host:focus-within .hover-check` of `style.css`. Escape closes the card and gives the focus back to the row, so the row still holds the focus. The cards and the rows of the characters use the same rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After an item is selected then Escape is pressed, no checkbox stays visible, unless the mouse is over the row
- [x] #2 After a box is ticked with the mouse then unticked by Escape, no checkbox stays visible, unless the mouse is over the row
- [x] #3 A checkbox reached with the Tab key is visible
- [x] #4 The cards and the rows of the characters behave the same way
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
All the increments of TASK-237 to TASK-242 are gathered on the branch `feature/active-skills`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | the checkbox shows on hover, when it holds the keyboard focus itself, or while a box of the list is ticked | `79788290` / `b8e7540c` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 2 | 2 | orchestrator | pictures and PDF of the guide, Groma, merge into `main` | | | in progress |
<!-- SECTION:PLAN:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A checkbox no longer stays visible after Escape. It stays visible when it is reached with the Tab key.

Merged into `main` by `0d2e37d5`, shipped in release 1.10. Checks: backend GATES OK, 4093 tests passed; front end 4592 tests passed, coverage without a gap, build OK. Groma scanned and curated, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
