---
type: C4 Component
title: Overlay windows
status: stable
groma:
  id: overlay-windows
  parent: d2r-overlay
  code:
    - scanner: rust
      file: backend/crates/d2r-overlay/src/native.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/session.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/shell.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/desktop.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/win32.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/game_window.rs
    - scanner: rust
      file: backend/crates/d2r-overlay/src/shortcut.rs
  technology: Rust
description: The real windows, the shortcut, the keyboard and the window of the game
---
