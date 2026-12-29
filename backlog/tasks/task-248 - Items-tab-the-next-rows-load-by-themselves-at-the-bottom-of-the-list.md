---
id: TASK-248
title: 'Items tab: the next rows load by themselves at the bottom of the list'
status: In Progress
assignee: []
created_date: '2026-12-29T18:50:20Z'
updated_date: '2026-12-29T19:15:28Z'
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
- [ ] #1 Scrolling near the end of the list loads the next rows without a click, until every row is shown
- [ ] #2 The foot stays in place and gives the rows shown, the total and the number that remains, updated after each load
- [ ] #3 The rows already shown, the scroll position, the open groups and the chosen item are kept
- [ ] #4 One load at a time; a load that fails shows its error once and is not repeated by itself: "Show more" of the foot tries again
- [ ] #5 A new search starts again with its first rows, at the top of the list
- [ ] #6 Leaving the Items tab then coming back shows the list where it was left, without any load
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | automatic load, documents | | | in progress |
| 2 | 2 | orchestrator | runner, check in the browser, doc-reviewer, merge | | | to do |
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
