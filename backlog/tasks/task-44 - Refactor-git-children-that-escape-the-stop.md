---
id: TASK-44
title: 'Refactor: git children that escape the stop'
status: Done
assignee: []
created_date: '2026-12-16T19:02:28Z'
updated_date: '2026-12-19T22:50:02Z'
labels:
  - backend
  - docs
milestone: m-10
dependencies: []
references:
  - backend/crates/d2r-infra/src/git_process.rs
modified_files:
  - backend/crates/d2r-infra/src/git_process.rs
  - backend/crates/d2r-infra/Cargo.toml
  - backend/Cargo.lock
  - backend/deny.toml
  - doc/technical/architecture.md
  - doc/development/testing.md
  - CLAUDE.md
type: refactor
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found on 2026-12-11. git_process::stop_with_children finds the descendants of git by their parent PID and kills them one taskkill /F at a time (sysinfo), from the top down. A process started by fork then exec in the shell of Git for Windows (sleep 3 in sleep 3; echo …) has for parent an intermediate process that no longer exists: it escapes the tree and is never killed. A single command (sh -c 'ssh …', the case of GIT_SSH_COMMAND) stays reachable. The clean fix is a Windows Job Object, which needs unsafe (forbidden) or a new dependency (win32job, command-group: licence to check, user's decision); taskkill /F /T in one command would stop the tree faster without reaching these orphans. Related: the flaky test task on the git stop.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A git that does not answer is stopped with everything it started, a process whose parent already ended included: a real test starts such an orphan through the shell of Git for Windows and sees it end
- [x] #2 The stop no longer lists the processes of the machine nor kills descendants one by one: git runs in a Windows Job Object closed at the stop
- [x] #3 The server itself and the processes it did not start through git are never stopped
- [x] #4 unsafe_code stays forbidden; the new dependency (process-wrap) has an allowed licence, cargo deny and the licence notice of the installer pass
- [x] #5 The behaviour of a git call is otherwise unchanged: own hidden console, no input, output read apart and abandoned when a child keeps it open, timeout answer NoAnswer
- [x] #6 architecture.md, development.md and the documents that describe the stop of git are up to date
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 groma scan and groma lint run after the merge and reported
- [x] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Branch `feature/git-job-object`, created from `main`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | process-wrap checked (job from the start of git, no kill at the normal end); git started in a Job Object ended at the timeout; search of the descendants and its five tests removed; real test of an orphan; architecture.md | `89e30d37` / `a7d0315f` | GATES OK, 2862 passed, 2 ignored; git adapter tests run three times, 19 passed each; no sleep.exe nor git.exe left; ledgers unchanged | Merged |
| 2 | 2 | orchestrator | CLAUDE.md, testing.md, groma text of the component Git process | in `a7d0315f`, groma apart | no code change | Done |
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

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-19 | The loop polls git itself, not the whole job, so that a git that answers in time is not waited for until its children end: behaviour of a normal end unchanged | developer, accepted by the orchestrator |
| 2026-12-19 | The ten duplicate versions of the windows crates (0.101 through process-wrap, 0.62 through sysinfo and trash) stay warnings of cargo deny, without skip entries; the existing syn@2 entry names both origins | orchestrator, reported to the user |
| 2026-12-19 | A job that cannot be created makes the call answer NotStarted, a job that cannot be terminated is ignored: no new log event | developer, accepted by the orchestrator |

| Check | Result |
| --- | --- |
| Orphan test on the old code | fails: the orphan survives the stop |
| Orphan test on the new code | passes; the orphan ends with the job |
| Mutations on the diff | 3 caught, 1 unviable with a 120 s timeout; with the automatic 30 s timeout of a run on d2r-infra alone the mutant that empties the stop ends as a timeout: to watch at the next full mutation run |
| No user-visible change | the Definition of Done item on the user guide does not apply |
| groma after the merge | scan created 0; lint 29 findings, 29 accepted, 0 new, 0 stale |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
git runs in a Windows Job Object (crate process-wrap): a git that does not answer is stopped with every process it started, one whose parent already ended included. The search of the descendants through the list of the processes of the machine is removed. A git that answers in time behaves as before. Runner green (GATES OK, 2862 passed, 2 ignored). Merge commit into main: a7d0315f. Ships in release 1.7.
<!-- SECTION:FINAL_SUMMARY:END -->
