---
type: C4 Component
title: Backups kept
status: stable
groma:
  id: kept-copies
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/kept_copies.rs
      symbol: remove_old_copies
  technology: Rust, crate d2r-app
description: Removes the oldest dated backups beyond the number kept
---

Run by the save backup after each backup that ended without error. It lists the backup folder, groups the dated folders by game mode (those without a mode suffix form a group of their own), keeps the newest ones of each group up to the number of the settings and removes the others for good through the backup target port, never a folder the backup just wrote. Zero keeps everything; a removal that fails is logged and does not fail the backup.
