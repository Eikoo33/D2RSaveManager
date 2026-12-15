---
type: C4 Component
title: Git sync
status: stable
groma:
  id: git-sync
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/git_sync.rs
  technology: Rust, crate d2r-app
description: Commits and pushes the saves folder after a backup
---

When the git option is on, commits the saves folder (a git repository) with the configured message and pushes it, through a `GitClient` port; also detects the repository and its remote shown in the Backups tab.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/backup/git_sync.rs](../../../../../../backend/crates/d2r-app/src/backup/git_sync.rs) | [backend/crates/d2r-infra/src/git_process.rs](../../../../../../backend/crates/d2r-infra/src/git_process.rs) | Runs git | GitClient port |
