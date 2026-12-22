---
id: TASK-146
title: >-
  Collection restore window: a long list in a low window is cut and cannot be
  scrolled
status: To Do
assignee: []
created_date: '2026-12-22T08:12:20Z'
updated_date: '2026-12-22T10:05:03Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 154000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen during TASK-104 (graphic base) by a developer who rendered the window, and present before that task: in the window that restores a collection (CollectionRestoreDialog), a long list of collections in a window of small height is clipped and cannot be scrolled, because the block of the copies (.copies) has overflow hidden. The user decided on 2026-12-22 to treat it as a bug of its own, after TASK-104. To confirm first by a test and on a screenshot at 1440 x 600: which lists are cut, and whether the buttons of the window stay reachable.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test reproduces the defect first: with more collections than the window can show, the last one cannot be reached
- [ ] #2 Every collection of the list can be reached by scrolling, with the pointer and with the keyboard, in a window 600 px high
- [ ] #3 The title and the buttons of the window stay visible while the list scrolls
- [ ] #4 The window is checked on a screenshot at 1440 x 600 and at 1100 x 600: no text cut, no control out of reach
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-22 | The defect was corrected as a side effect of TASK-104 (branch feature/graphic-base, increment 18: the content of a window scrolls inside its frame), checked by its developer at 500 px of height. This task is kept, reduced: once TASK-104 is merged, write the regression test and take the screenshots of its criteria | user |
<!-- SECTION:NOTES:END -->
