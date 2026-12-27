# Max ten worktrees

Never keep more than 10 git worktrees at a time (main clone included). A worktree of the patch branch `1.8.x` does not count in these 10 (user, 2026-12-26: "la 1.8.x ne compte pas dans ces 10"; see `maintenance-branch-1-8-x.md`). Remove the worktree and the branch of an increment as soon as it is merged, and check `git worktree list` before creating one.

**Why:** on 2026-12-23 the user found about 36 worktrees open ("trop d'ouvert") and asked for a cleanup and for this rule in CLAUDE.md. See `parallel-agents-ten.md`.

**How to apply:** after each merge of an agent's increment, `git worktree remove` + `git branch -d` at once, not at the end of the task.
