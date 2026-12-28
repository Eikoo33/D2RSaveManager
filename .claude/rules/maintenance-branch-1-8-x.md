# Patch versions X.Y.Z

User rules of 2026-12-25: a version is `X.Y.Z`, `Z` being a patch release; release `X.Y` is `X.Y.0`. A patch version does not exist by default: create it only when the user says so, always from the tag `X.Y`, on a branch named `X.Y.x`. As soon as a branch `X.Y.x` is created, its version is `X.Y.1-beta` everywhere the version goes, until its release. As soon as a Backlog milestone `X.Y.1` is declared, create the branch `X.Y.x` and set `X.Y.1-beta` in the same task (`./release.sh branch X.Y`). A release is made from `main` (tag and version `X.Y`, unchanged) or from `X.Y.x` (tag and version `X.Y.Z`). A release of `X.Y.x` also merges that branch into `main`. The branch `1.8.x` exists (from tag `1.8`) and is kept alive for some time, for other bugs: never delete it unasked.

**Why:** the user wants to patch the released 1.8 without shipping the work in progress of `main` (1.9 beta) nor of `feature/overlay`.

**How to apply:** a bug of a patch version is fixed in a worktree branch created from `X.Y.x` and merged back into it. The rule is written in `CLAUDE.md` on `main` (2026-12-25). `release.sh`, `release.yml` and `release.md` only knew `X.Y` on `main` at that date: check them, and settle the open choices with the user, before the first patch release. See `no-push-of-main.md` and `max-ten-worktrees.md`.
