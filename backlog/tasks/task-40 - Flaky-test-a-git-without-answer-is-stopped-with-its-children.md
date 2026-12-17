---
id: TASK-40
title: 'Flaky test: a git without answer is stopped with its children'
status: Done
assignee: []
created_date: '2026-12-16T19:02:18Z'
updated_date: '2026-12-17T20:04:08Z'
labels:
  - backend
milestone: m-4
dependencies: []
references:
  - backend/crates/d2r-infra/src/git_process.rs
type: bug
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Debt set aside on 2026-12-10: when git does not answer before the time limit, stop_with_children (d2r-infra git_process) read the list of the processes once, then stopped the tree found. A process started by git between that list and the stop survived (an orphaned ssh after a time-out). The test of that day (late.txt) failed when the machine was loaded; it was rewritten on 2026-12-11 (93a777ba) and no longer showed the bug, which was still there. A process whose parent had already ended before the stop is another case: TASK-44.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test simulates, without loading the machine, a child of git started after the list of the processes was read, and fails before the fix
- [x] #2 A git without answer is stopped with every descendant that can be reached by its parent, including those started during the stop
- [x] #3 The stop always ends, and never kills a process that is not a descendant of git (reused process identifier)
- [x] #4 The test passes 20 times in a row on an idle machine; cargo xtask verify --without-mutants is green
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result
- [x] #2 Documentation of the category up to date
- [x] #3 groma scan and groma lint run after the merge and reported
- [x] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | G1 | rust-developer | git stopped first, its descendants listed again after each round until none is left, 10 lists at most, start times compared | 56612509 / 0021ecf9 | red confirmed (3 failures); GATES OK, 2434 passed, 0 failed, 1 ignored; 17 mutants: 14 caught, 3 unviable, 0 missed; 20 runs out of 20 | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | The open bug tasks are taken in parallel with TASK-59 and TASK-67 | user |
| 2026-12-17 | No new dependency and no Job Object here: the processes whose parent has already ended stay in TASK-44 | orchestrator |
| 2026-12-17 | git itself is stopped first, through its handle, so that it starts nothing more during the stop | developer, accepted by the orchestrator |
| 2026-12-17 | A process is a descendant only if it started no earlier than its parent: a reused process identifier is never stopped | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
git is now stopped before its descendants, which are listed again after each round until none is left (10 lists at most), so a process started during the stop no longer survives. A process is stopped only if it started no earlier than its supposed parent. Merged into main by 0021ecf9, ships in 1.5. Documents: architecture.md, testing.md. Runner: GATES OK, 2434 passed, 0 failed, 1 ignored, 0 mutant missed, 20 runs out of 20 of the test; the merge adds only documents to the tested code. Left out: the processes whose parent had already ended (TASK-44).
<!-- SECTION:FINAL_SUMMARY:END -->
