---
id: TASK-61
title: 'Bug: the characters of one backup can be listed under the date of another'
status: Done
assignee: []
created_date: '2026-12-17T18:23:26Z'
updated_date: '2026-12-17T18:45:18Z'
labels:
  - frontend
milestone: m-4
dependencies: []
references:
  - frontend/src/components/BackupRestore.vue
priority: high
type: bug
ordinal: 69000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of 1.4..main on 2026-12-17 (read in the code, not reproduced in the application). In `BackupRestore.vue`, `openCopy()` (around line 76) writes its answer without checking that the backup shown is still the one it asked for. Opening a backup, going back and opening another one lets a slow first answer fill the list of the second. Opening or restoring a character then uses the day of the second backup: the version restored is not the one shown on the card.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A Vitest test with the first answer arriving after the second shows the wrong characters before the fix
- [x] #2 A late answer, success or error, changes neither the list, the error nor the loading state of the backup shown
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
| 1 | F1a | frontend-developer | Request number in BackupRestore openCopy | 5661b3cd / with F1b | red confirmed (3), then 1451 passed, gates OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Fixed with the other defects of the review on one branch, feature/review-fixes | orchestrator |
| 2026-12-17 | The answer is compared with the request in progress, so that opening the same backup twice is safe too | orchestrator |

| Check | Result |
|---|---|
| rust-test-runner on the merged branch: cargo xtask verify --without-mutants | GATES OK, 2426 passed, 0 failed, 1 ignored |
| frontend-test-runner on the merged content: npm run test:coverage, npm run build | 1455 tests passed, 100% lines and branches, build OK |
| User guide | no change needed: no described behaviour nor screenshot changed |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A late answer or refusal of a backup that was left no longer changes the list, the error or the loading state of the backup shown. Merge commit on main: 6be03710. Ships in release 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
