# Front end tests on the Linux disk

The front end tests always run on the Linux disk of WSL, never under `/mnt/c` (user rule, 2026-12-28: "lance toujours maintenant les tests front sur linux").

**Why:** measured on 2026-12-28 during TASK-228, the same suite with its coverage takes 4 min 58 s on `/mnt/c` and about 16 s on the Linux disk. On `/mnt/c`, a run also failed because a Vitest worker did not start.

**How to apply:**
- a commit to check: a copy made with `git archive`, as described in `doc/development/development.md`, section "Front-end tests from WSL";
- an increment of `frontend-developer`: its git worktree is created on the Linux disk, so that uncommitted changes are tested there too. It still counts in `max-ten-worktrees.md`;
- the orchestrator gives the Linux folder to `frontend-developer` and `frontend-test-runner` in each request;
- this covers Vitest, the coverage gate, `vue-tsc` and the build made to check. The Rust tests stay on Windows, through `cargo.exe`.
