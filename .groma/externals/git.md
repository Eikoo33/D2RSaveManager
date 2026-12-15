---
type: C4 System
title: Git
status: stable
groma:
  id: git
  technology: git executable
---

The git command-line tool installed by the player (Git for Windows). When the git option of the backup is on, the backend runs it in the saves folder, which must be a git repository, to commit the saves and push them to their remote.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [Git](git.md "git") | [Saves git remote](saves-git-remote.md "saves-git-remote") | Pushes backup commits | git push |
