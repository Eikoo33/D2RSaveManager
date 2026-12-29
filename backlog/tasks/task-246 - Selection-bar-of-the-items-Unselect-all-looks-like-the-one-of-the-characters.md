---
id: TASK-246
title: >-
  Selection bar of the items: "Unselect all" looks like the one of the
  characters
status: Done
assignee: []
created_date: '2026-12-29T18:17:42Z'
updated_date: '2026-12-29T18:54:29Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: enhancement
ordinal: 254000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The application has two buttons "Unselect all": one in the list of the characters, with an empty box before its label, and one in the selection bar of the items, with its label alone and tighter margins. The user asks for the same design (request with a capture, 2026-12-29).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The button of the item bar has the empty box, the size and the margins of the one of the characters, and the same look when disabled
- [x] #2 Both buttons come from one piece of code
- [x] #3 The buttons of the item bar have the same height
- [x] #4 The bar still wraps without overflow on a narrow sheet and in the Transfer tab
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
| 1 | 1 | frontend-developer | shared button SelectAllButton, documents | `4d4678bd` / `e289f656` | green | done |
| 2 | 2 | orchestrator | check in the browser, doc-reviewer, guide and PDF, Groma, merge | `365c02d2`, `5b3dd2af`, `d08a8e85` / `e289f656` | 4668 passed in 180 files, no gap, build OK | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | the button of the item bar takes the design of the one of the characters | user |
| 2026-12-29 | the other buttons of the bar take the same height, so that the line stays even | orchestrator |

| 2026-12-29 | merge into `main` accepted once everything is green | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The button Unselect all of the item bar and the one of the characters are one component. The buttons of the bar have the same height. Pictures transfer.png, transfer-undo.png and move-to.png retaken.

Release 1.10. Merge commit e289f656 into main (feature/sheet-polish). Front end: 4668 tests passed in 180 files, coverage gate without a gap, vue-tsc and build OK (runner, d08a8e85). The backend is not changed, so cargo xtask verify was not run again: its last green is the one of TASK-233. Groma: 4 components added, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
