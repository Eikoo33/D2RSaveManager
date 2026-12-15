---
type: C4 Component
title: Git process
status: stable
groma:
  id: git-process
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-infra/src/git_process.rs
  technology: Rust, crate d2r-infra
description: Runs the git executable for the git sync
---

Implements `GitClient` by running `git` as a detached process without a terminal, with bounded output and a timeout that kills the process and its children.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-infra/src/git_process.rs](../../../../../../backend/crates/d2r-infra/src/git_process.rs) | [Git](../../../../../externals/git.md "git") | Runs git commands | Child process |
