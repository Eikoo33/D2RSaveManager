---
id: TASK-56
title: 'Bug: favourite lists box shown on the read-only sheet of a backup'
status: Done
assignee: []
created_date: '2026-12-17T17:59:36Z'
updated_date: '2026-12-17T18:45:17Z'
labels:
  - frontend
milestone: m-4
dependencies: []
type: bug
ordinal: 64000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the documentation audit (TASK-52). frontend/src/components/CharacterDetail.vue (around line 660) shows <ItemFavouriteLists> without checking readOnly: on the read-only sheet of a backed-up character (Backups tab), an item whose game identifier is also in a current favourite list shows the '★ Favourite lists' box, while EF-RST-02 says that sheet carries no favourite mark. User decision (2026-12-17): hide it there. Check on screen first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A Vitest test shows the box on the read-only backup sheet before the fix
- [x] #2 The ★ Favourite lists box is not shown on a read-only sheet; it still shows on the live character and stash sheets
- [x] #3 EF-RST-02 and frontend.md state it
- [x] #4 npm run test:coverage and npm run build are green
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | F2 | frontend-developer | Favourite lists box hidden on a read-only sheet, test on both sheets | d6bc842f / db33f9bd | red confirmed, then 1449 passed, gates OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Fixed with the other defects of the review on one branch, feature/review-fixes | orchestrator |
| 2026-12-17 | Hidden by a condition on readOnly where the box is placed, the component unchanged | orchestrator |

| Check | Result |
|---|---|
| rust-test-runner on the merged branch: cargo xtask verify --without-mutants | GATES OK, 2426 passed, 0 failed, 1 ignored |
| frontend-test-runner on the merged content: npm run test:coverage, npm run build | 1455 tests passed, 100% lines and branches, build OK |
| User guide | no change needed: no described behaviour nor screenshot changed |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The sheet of a backed-up character no longer shows the favourite lists box under the card of an item; EF-RST-02 and frontend.md say so. Merge commit on main: 6be03710. Ships in release 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
