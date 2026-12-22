---
id: TASK-149
title: Facade tests wait without limit for a backup that never starts
status: To Do
assignee: []
created_date: '2026-12-22T18:01:30Z'
labels:
  - backend
milestone: m-11
dependencies: []
priority: low
type: bug
ordinal: 157000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found on 2026-12-22 by the developer of the backend increment of TASK-121, on the code before that increment.

Four tests of `facade::tests` (crate `d2r-app`) wait without limit for a backup copy to start:
- `a_collection_is_not_restored_while_a_copy_runs`
- `an_import_is_refused_while_a_backup_runs`
- `a_dated_collection_is_neither_started_nor_deleted_while_a_backup_or_a_work_runs`
- `a_backup_is_not_deleted_while_a_copy_runs`

Under the mutant `delete !` on `if !self.saves.is_directory(&source)` in `BackupService::run`, the copy never starts and these tests never end. cargo-mutants reports a timeout, which the full mutation run counts as a survivor. This mutant is not in `backend/quality/mutants-survivors.txt`.

Consequence: the full mutation run (`cargo xtask mutants`, disabled for releases today) would fail on it the day it is turned back on. The same wait would also hang the test suite, instead of failing it, if a real regression stopped the copy from starting.

Fix expected: these tests wait with a limit and fail with a clear message when the copy has not started in time. No line is added to the ledgers.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each of the four tests waits for the start of the copy with a limit and fails with a message that names what was awaited
- [ ] #2 Under the mutant delete ! on the is_directory test of BackupService::run, the four tests fail instead of hanging: cargo-mutants reports it caught, checked with --re on backup.rs
- [ ] #3 No other test of d2r-app waits without limit for the same signal: checked by a search, the result written in the task
- [ ] #4 No line is added to backend/quality/mutants-survivors.txt
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
