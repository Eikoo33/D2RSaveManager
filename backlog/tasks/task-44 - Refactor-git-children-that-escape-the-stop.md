---
id: TASK-44
title: 'Refactor: git children that escape the stop'
status: In Progress
assignee: []
created_date: '2026-12-16T19:02:28Z'
updated_date: '2026-12-19T22:32:06Z'
labels:
  - backend
  - docs
milestone: m-10
dependencies: []
references:
  - backend/crates/d2r-infra/src/git_process.rs
type: refactor
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found on 2026-12-11. git_process::stop_with_children finds the descendants of git by their parent PID and kills them one taskkill /F at a time (sysinfo), from the top down. A process started by fork then exec in the shell of Git for Windows (sleep 3 in sleep 3; echo …) has for parent an intermediate process that no longer exists: it escapes the tree and is never killed. A single command (sh -c 'ssh …', the case of GIT_SSH_COMMAND) stays reachable. The clean fix is a Windows Job Object, which needs unsafe (forbidden) or a new dependency (win32job, command-group: licence to check, user's decision); taskkill /F /T in one command would stop the tree faster without reaching these orphans. Related: the flaky test task on the git stop.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A git that does not answer is stopped with everything it started, a process whose parent already ended included: a real test starts such an orphan through the shell of Git for Windows and sees it end
- [ ] #2 The stop no longer lists the processes of the machine nor kills descendants one by one: git runs in a Windows Job Object closed at the stop
- [ ] #3 The server itself and the processes it did not start through git are never stopped
- [ ] #4 unsafe_code stays forbidden; the new dependency (process-wrap) has an allowed licence, cargo deny and the licence notice of the installer pass
- [ ] #5 The behaviour of a git call is otherwise unchanged: own hidden console, no input, output read apart and abandoned when a child keeps it open, timeout answer NoAnswer
- [ ] #6 architecture.md, development.md and the documents that describe the stop of git are up to date
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 groma scan and groma lint run after the merge and reported
- [ ] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Branch `feature/git-job-object`, created from `main`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | Check process-wrap (API, Job Object on spawn, dependencies, licences); git started in a Job Object closed at the stop; search of the descendants removed; real test of the orphan; documents | | | In progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-19 | The clean fix is done with a Windows Job Object through the crate process-wrap (licence Apache-2.0 OR MIT, already allowed): new dependency accepted | user |
| 2026-12-19 | Milestone 1.7, developed now (the user accepted without naming a milestone) | orchestrator |
| 2026-12-19 | win32job set aside: it attaches git to the job after its start, a child started in between can escape; taskkill /F /T set aside: it does not reach orphans | orchestrator |

| Check | Result |
| --- | --- |
| Code read on 2026-12-19 | the limit is still there and written in the comment of stop_descendants; ssh started by git stays reachable, an orphan of a shell script is not |
| Licences (cargo info) | process-wrap 11.1.0 Apache-2.0 OR MIT, rust-version 1.88 (toolchain 1.100.1); command-group 5.0.1 Apache-2.0 OR MIT; win32job 2.1.0 MIT OR Apache-2.0 |
<!-- SECTION:NOTES:END -->
