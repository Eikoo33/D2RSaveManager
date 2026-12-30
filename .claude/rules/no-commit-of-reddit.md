# No commit of the Reddit folder

Never commit `doc/reddit/` (user rule, 2026-12-30: "ne commit jamais la partie reddit"). It holds the user's drafts of posts.

**Why:** the drafts are personal and are not part of the project. The repository is public.

**How to apply:**
- never stage a file of `doc/reddit/`, on any branch, whatever the task;
- the folder stays untracked: do not list it in `llm.md`, `doc/index.md` nor in another document;
- never delete nor move it, even when a worktree or a branch is cleaned;
- give this rule to the agents that commit in the main clone. See `user-files-in-working-tree.md`.
