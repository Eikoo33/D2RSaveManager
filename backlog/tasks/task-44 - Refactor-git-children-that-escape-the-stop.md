---
id: TASK-44
title: 'Refactor: git children that escape the stop'
status: To Do
assignee: []
created_date: '2026-12-16T19:02:28Z'
updated_date: '2026-12-16T19:34:53Z'
labels:
  - backend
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
