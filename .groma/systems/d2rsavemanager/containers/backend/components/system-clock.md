---
type: C4 Component
title: System clock
status: stable
groma:
  id: system-clock
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-infra/src/system_clock.rs
  technology: Rust, crate d2r-infra, jiff
description: Real clock and time zone
---

Implements the `Clock` port with the system time and the local time zone.
