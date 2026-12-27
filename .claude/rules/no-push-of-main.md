# No push of main

Never push `main` (nor anything else) to GitHub: the user does the pushes himself. Said on 2026-12-23, while I was pushing `main` after each merged task: « ne push pas depuis main c'est moi qui m'en occupe. exception lors d'une release là tu as le droit ».

**Why:** the user wants to keep the hand on what goes to GitHub. It replaces the earlier decision of 2026-12-22 (push after each merged green task) and the "main is pushed before the branch is deleted" part of the feature-branch rule.

**How to apply:** after a merge into `main`: commit, close the Backlog task, remove the worktree and the local branch, and stop there; say in the report that `main` is ahead of GitHub. During a release (`release.sh publish`, the tag, the next beta commit if asked) the push is allowed as the release procedure says. My interpretation: the deletion of a remote feature branch is a push too, so it is asked first. See `max-ten-worktrees.md`.

**Work branches (added later on 2026-12-23):** while working on `feature/overlay`, the user wrote « quand tu es sur une branche de travail tu peux push ». A work branch (`feature/<short-name>`) may be pushed without asking, through SSH, after validated merges into it. `main` stays pushed by the user only. My interpretation: the worktree branches of the increments (`wt/...`) stay local. The rule is written in `CLAUDE.md`. See `new-task-on-main-backlog.md` for Backlog commits made on `main` from a feature branch.
