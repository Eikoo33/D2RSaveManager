---
type: C4 Component
title: Storage layout
status: stable
groma:
  id: storage-layout
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/storage_layout.rs
  technology: Rust, crate d2r-app
description: Places shared by the backups and their readers
---

`DatedFolder` names a dated folder of the backup folder, with its day and its game mode. `SET_ASIDE_DIR` is the folder of the data folder where a replaced file is set aside. The backup and the domains that read its copies (collections, restore) share these two definitions.
