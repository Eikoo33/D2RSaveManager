---
type: C4 Component
title: Overlay process
status: stable
groma:
  id: overlay-process
  parent: d2r-overlay
  code:
    - scanner: rust
      file: backend/crates/d2r-overlay/src/main.rs
      symbol: main
    - scanner: rust
      file: backend/crates/d2r-overlay/src/lib.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/startup.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/backend.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/channel.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/settings_answer.rs
  technology: Rust
description: Start of the overlay, its settings read from the backend and the orders of the icon
---
