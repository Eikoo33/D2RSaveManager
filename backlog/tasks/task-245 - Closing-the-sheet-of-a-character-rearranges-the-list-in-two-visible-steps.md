---
id: TASK-245
title: Closing the sheet of a character rearranges the list in two visible steps
status: In Progress
assignee: []
created_date: '2026-12-29T18:15:39Z'
updated_date: '2026-12-29T18:47:45Z'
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
- [ ] #1 The cross and Escape bring the list to its full width in one step, without an intermediate layout
- [ ] #2 A change of folder that closes the sheet does the same
- [ ] #3 The opening of a sheet keeps its animation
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
| 1 | 1 | frontend-developer | no closing animation, documents | | | in progress |
| 2 | 2 | orchestrator | runner, check in the browser, merge | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | the sheet disappears at once when it closes; the opening keeps its animation | orchestrator |

| 2026-12-29 | merge into `main` accepted once everything is green | user |
<!-- SECTION:NOTES:END -->
