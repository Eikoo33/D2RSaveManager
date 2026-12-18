---
type: C4 Component
title: File system adapters
status: stable
groma:
  id: file-system-adapters
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-infra/src/fs_save_store.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/fs_backup_target.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/lib.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/log_folder.rs
  technology: Rust, crate d2r-infra
description: Real disk access for saves and backups
---

Implement the save store ports and the backup target on the Windows file system: reads, safe moves, writes flushed to disk before a rename, replacement by a single rename, and the backup copy that skips hidden folders, links and temporary files.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-infra/src/fs_save_store.rs](../../../../../../backend/crates/d2r-infra/src/fs_save_store.rs) | [Diablo II: Resurrected](../../../../../externals/diablo-ii-resurrected.md "diablo-ii-resurrected") | Reads and rewrites saves | Files of the saves folder |
| [backend/crates/d2r-infra/src/fs_save_store.rs](../../../../../../backend/crates/d2r-infra/src/fs_save_store.rs) | [backend/crates/d2r-app/src/save_store.rs](../../../../../../backend/crates/d2r-app/src/save_store.rs) | Implements the ports | Rust traits |
