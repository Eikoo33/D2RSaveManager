---
id: TASK-40
title: 'Flaky test: a git without answer is stopped with its children'
status: In Progress
assignee: []
created_date: '2026-12-16T19:02:18Z'
updated_date: '2026-12-17T19:17:44Z'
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
Debt set aside on 2026-12-10: d2r-infra git_process::tests::a_git_without_answer_is_stopped_with_its_children fails intermittently when the machine is loaded: a child of git (sleep 3; echo late > late.txt) sometimes survives the stop after the 1 s time-out and writes late.txt. It passes 20 times out of 20 on an idle machine. Find out whether stop_with_children can miss a child started late (a real bug: an orphaned ssh after a time-out) or only the test's timing is fragile, by simulating the delay in the test, never by loading the machine: no load generator, at most one cargo build at a time with limited jobs (-j 2), bounded loops (user's request, 2026-12-10). Until then, a failure of this test alone in cargo xtask verify is rerun before concluding. Related: the refactoring task on git children that escape the stop.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test simulates, without loading the machine, a child of git started after the list of the processes was read, and fails before the fix
- [ ] #2 A git without answer is stopped with every descendant that can be reached by its parent, including those started during the stop
- [ ] #3 The stop always ends, and never kills a process that is not a descendant of git (reused process identifier)
- [ ] #4 The test passes 20 times in a row on an idle machine; cargo xtask verify --without-mutants is green
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result
- [ ] #2 Documentation of the category up to date
- [ ] #3 groma scan and groma lint run after the merge and reported
- [ ] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | G1 | rust-developer | Descendants listed again after each stop, until none is left | | | In progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | The open bug tasks are taken in parallel with TASK-59 and TASK-67 | user |
| 2026-12-17 | No new dependency and no Job Object here: the processes whose parent has already ended stay in TASK-44 | orchestrator |
<!-- SECTION:NOTES:END -->
