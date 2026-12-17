---
id: TASK-63
title: 'Bug: success and error messages shown together after a second restore'
status: Done
assignee: []
created_date: '2026-12-17T18:23:32Z'
updated_date: '2026-12-17T18:45:18Z'
labels:
  - frontend
milestone: m-4
dependencies: []
references:
  - frontend/src/components/BackupRestore.vue
priority: medium
type: bug
ordinal: 71000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of 1.4..main on 2026-12-17 (read in the code, not reproduced in the application). In `BackupRestore.vue`, `restore()` (around line 101) does not clear the outcome of the previous attempt; only `openCharacter()` does. A restore refused because the game runs, then retried with success on the same sheet, keeps the red error next to the success message, and the reverse also happens.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Vitest tests show both messages together before the fix, for an error then a success and for a success then an error
- [x] #2 Only the outcome of the last confirmed restore is shown
- [x] #3 npm run test:coverage and npm run build are green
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
| 2 | F1b | frontend-developer | Previous outcome cleared once a restore is confirmed | 09461593 / with F1a | red confirmed (2), then 1455 passed, gates OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Fixed with the other defects of the review on one branch, feature/review-fixes | orchestrator |
| 2026-12-17 | Cleared after the confirmation: a cancelled restore keeps the last outcome | orchestrator |

| Check | Result |
|---|---|
| rust-test-runner on the merged branch: cargo xtask verify --without-mutants | GATES OK, 2426 passed, 0 failed, 1 ignored |
| frontend-test-runner on the merged content: npm run test:coverage, npm run build | 1455 tests passed, 100% lines and branches, build OK |
| User guide | no change needed: no described behaviour nor screenshot changed |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Only the outcome of the last confirmed restore is shown; a cancelled confirmation keeps the previous one. Merge commit on main: 6be03710. Ships in release 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
