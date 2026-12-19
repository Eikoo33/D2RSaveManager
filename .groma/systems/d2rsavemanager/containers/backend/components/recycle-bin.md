---
type: C4 Component
title: Recycle bin adapter
status: stable
groma:
  id: recycle-bin
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-infra/src/recycle_bin.rs
      symbol: send_to_trash
  technology: Rust, crate d2r-infra, trash crate
description: Sends a folder to the Windows Recycle Bin
---

Adapter of the recycle bin port: it moves the folder to the Recycle Bin of Windows through the trash crate, on a thread of its own because of the COM initialisation, and returns the reason when Windows refuses.
