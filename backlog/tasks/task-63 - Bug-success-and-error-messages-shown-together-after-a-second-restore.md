---
id: TASK-63
title: 'Bug: success and error messages shown together after a second restore'
status: To Do
assignee: []
created_date: '2026-12-17T18:23:32Z'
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
- [ ] #1 Vitest tests show both messages together before the fix, for an error then a success and for a success then an error
- [ ] #2 Only the outcome of the last confirmed restore is shown
- [ ] #3 npm run test:coverage and npm run build are green
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
