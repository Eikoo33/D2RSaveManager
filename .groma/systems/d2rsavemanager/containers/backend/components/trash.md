---
type: C4 Component
title: Recycle bin port
status: stable
groma:
  id: trash
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/trash.rs
      symbol: send_to_trash
  technology: Rust, crate d2r-app
description: Port that sends a folder to the recycle bin
---

The trait the deletion of a dated backup by the user goes through, so that the backup can be put back by hand. Its Windows adapter is the recycle bin adapter; the tests use a hand-written fake.
