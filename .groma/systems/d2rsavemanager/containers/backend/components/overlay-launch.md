---
type: C4 Component
title: Overlay launch
status: stable
groma:
  id: overlay-launch
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-server/src/overlay_control.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/overlay_link.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/game_follower.rs
  technology: Rust
description: Starts and stops the overlay from the application, with the game when the setting asks for it
---
