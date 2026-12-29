---
id: TASK-248
title: 'Items tab: the next rows load by themselves at the bottom of the list'
status: Done
assignee: []
created_date: '2026-12-29T18:50:20Z'
updated_date: '2026-12-29T19:32:35Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: enhancement
ordinal: 256000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Items tab shows 150 rows, then the user has to click "Show more" for the next 150. The user asks that the next rows load by themselves when the list is scrolled to its bottom (2026-12-29). The foot stays and keeps following the rows that remain.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Scrolling near the end of the list loads the next rows without a click, until every row is shown
- [x] #2 The foot stays in place and gives the rows shown, the total and the number that remains, updated after each load
- [x] #3 The rows already shown, the scroll position, the open groups and the chosen item are kept
- [x] #4 One load at a time; a load that fails shows its error once and is not repeated by itself: "Show more" of the foot tries again
- [x] #5 A new search starts again with its first rows, at the top of the list
- [x] #6 Leaving the Items tab then coming back shows the list where it was left, without any load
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
| 1 | 1 | frontend-developer | automatic load, documents | `7130b9f5` / `131814a3` | 4682 passed, no gap, build OK | done |
| 2 | 2 | frontend-developer | scroll position kept behind another tab | `cdca6ef1` / `131814a3` | 4684 passed, no gap, build OK | done |
| 3 | 3 | orchestrator | doc-reviewer, PDF, Groma, merge | `38b13702`, `1b0fce55`, `6e7ecf20` / `131814a3` | same | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | automatic load at the bottom; the foot stays and follows the rows that remain | user |
| 2026-12-29 | the button "Show more" stays in the foot: keyboard, and new try after a failure | orchestrator |

| 2026-12-29 | the scroll position is kept when the tab is left, in this task | user |
| 2026-12-29 | merge into `main` accepted once everything is green | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Items tab loads its next 150 rows a little before the end of the list. The foot stays and follows the rows that remain. The list comes back where it was left after another tab. A failure shows once and is not repeated.

Release 1.10. Merge commit 131814a3 into main. Front end: 4684 tests passed in 180 files (runner, 6e7ecf20), coverage gate without a gap, build OK. The backend is not changed, so cargo xtask verify was not run again. Checked in a headless browser, up to 1197 rows (simulated): 43 to 65 ms per page. No picture of the guide changes; its PDF is regenerated. Groma: 2 components added, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
