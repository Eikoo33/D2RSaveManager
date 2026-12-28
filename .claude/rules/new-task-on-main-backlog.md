# New task on main backlog

When the user says "nouvelle tâche" (new task), unless they say otherwise, create it in the Backlog **of `main`**, not on the feature branch currently checked out (user rule, 2026-12-17).

**Why:** tasks created on a feature branch stay invisible on main until the merge (or get lost with the branch); the backlog of record is main's.

**How to apply:** use a git worktree on `main` (e.g. `git worktree add ../D2RSaveManager-main main` if none exists), run `backlog task create …` there (after `backlog instructions task-creation`), commit `backlog/` alone in a `docs:` commit on main (no push unless asked), then remove the worktree. Follow `backlog-ac-dod.md` and `backlog-tables.md`; ask choices through the dialog (`questions-through-the-ui.md`).
