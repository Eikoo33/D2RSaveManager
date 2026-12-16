---
id: TASK-40
title: 'Flaky test: a git without answer is stopped with its children'
status: To Do
assignee: []
created_date: '2026-12-16T19:02:18Z'
updated_date: '2026-12-16T19:34:51Z'
labels:
  - backend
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
