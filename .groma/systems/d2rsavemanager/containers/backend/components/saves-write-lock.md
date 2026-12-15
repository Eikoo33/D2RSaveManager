---
type: C4 Component
title: Saves write lock
status: stable
groma:
  id: saves-write-lock
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/saves_write_lock.rs
      symbol: hold
  technology: Rust, crate d2r-app
description: Keeps writes to the saves from crossing
---

One in-memory lock shared by every service that writes or copies the saves (item move, archiving, backup copy, git commit): a second write waits for the first.
