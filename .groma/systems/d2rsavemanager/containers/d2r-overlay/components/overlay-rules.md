---
type: C4 Component
title: Overlay rules
status: stable
groma:
  id: overlay-rules
  parent: d2r-overlay
  code:
    - scanner: rust
      file: backend/crates/d2r-overlay/src/overlay.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/event.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/view.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/placement.rs
      symbol: 'on'
    - scanner: rust
      file: backend/crates/d2r-overlay/src/page_guard.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/page_message.rs
      symbol: parse
    - scanner: rust
      file: backend/crates/d2r-overlay/src/page_order.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/look.rs
  technology: Rust
description: 'What each event does to the windows, without any window: commands, places, views and messages'
---
