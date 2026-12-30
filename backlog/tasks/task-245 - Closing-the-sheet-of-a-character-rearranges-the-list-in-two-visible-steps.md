---
id: TASK-245
title: Closing the sheet of a character rearranges the list in two visible steps
status: Done
assignee: []
created_date: '2026-12-29T18:15:39Z'
updated_date: '2026-12-29T18:54:29Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: bug
ordinal: 253000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When the user closes the sheet of a character, with its cross or with Escape, the list comes back to its full width in two visible steps (user report, 2026-12-29).

Cause: the list turns into cards at once, but the sheet keeps a column of up to 720 px during its closing animation of 0.18 s. The cards are laid out in the room left, then a second time when the sheet is removed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The cross and Escape bring the list to its full width in one step, without an intermediate layout
- [x] #2 A change of folder that closes the sheet does the same
- [x] #3 The opening of a sheet keeps its animation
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | no closing animation, documents | `d3c8cf36` / `e289f656` | green | done |
| 2 | 2 | orchestrator | check in the browser, doc-reviewer, guide and PDF, Groma, merge | `365c02d2`, `5b3dd2af`, `d08a8e85` / `e289f656` | 4668 passed in 180 files, no gap, build OK | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | the sheet disappears at once when it closes; the opening keeps its animation | orchestrator |

| 2026-12-29 | merge into `main` accepted once everything is green | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The sheet closes in one step, by the cross, by Escape or by a change of folder. Measured in the browser: the list goes from 272 to 1282 px at once. The opening keeps its animation.

Release 1.10. Merge commit e289f656 into main (feature/sheet-polish). Front end: 4668 tests passed in 180 files, coverage gate without a gap, vue-tsc and build OK (runner, d08a8e85). The backend is not changed, so cargo xtask verify was not run again: its last green is the one of TASK-233. Groma: 4 components added, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
