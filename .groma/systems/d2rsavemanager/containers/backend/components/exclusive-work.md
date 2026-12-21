---
type: C4 Component
title: Exclusive work
status: stable
groma:
  id: exclusive-work
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/exclusive_work.rs
  technology: Rust, crate d2r-app
description: Names the work that holds the save copies
---

The `ExclusiveWork` enum lists the works that must not run while a copy of the saves runs, and the reverse. When a backup, a restore or another such work is refused, it names what holds the copies, so that the refusal can say why.
