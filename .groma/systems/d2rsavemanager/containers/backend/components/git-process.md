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

Implements GitClient by running git in a Windows Job Object, in a hidden console of its own and without a terminal, with bounded output and a timeout that ends the whole job: git and every process it started, even one whose parent already ended.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-infra/src/git_process.rs](../../../../../../backend/crates/d2r-infra/src/git_process.rs) | [Git](../../../../../externals/git.md "git") | Runs git commands | Child process |
