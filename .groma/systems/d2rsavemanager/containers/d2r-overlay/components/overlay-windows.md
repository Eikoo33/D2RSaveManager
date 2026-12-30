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

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-overlay/src/shell.rs](../../../../../../backend/crates/d2r-overlay/src/shell.rs) | [backend/crates/d2r-overlay/src/overlay.rs](../../../../../../backend/crates/d2r-overlay/src/overlay.rs) | Asks what to do | Rust |
| [backend/crates/d2r-overlay/src/game_window.rs](../../../../../../backend/crates/d2r-overlay/src/game_window.rs) | [backend/crates/d2r-infra/src/game_probe.rs](../../../../../../backend/crates/d2r-infra/src/game_probe.rs) | Recognises the game process | Rust |
| [backend/crates/d2r-overlay/src/game_window.rs](../../../../../../backend/crates/d2r-overlay/src/game_window.rs) | [Diablo II: Resurrected](../../../../../externals/diablo-ii-resurrected.md "diablo-ii-resurrected") | Finds the game window | Win32 |
| [backend/crates/d2r-overlay/src/native.rs](../../../../../../backend/crates/d2r-overlay/src/native.rs) | [backend/crates/d2r-server/src/server.rs](../../../../../../backend/crates/d2r-server/src/server.rs) | Loads the overlay page | HTTP, WebView2 |
| [backend/crates/d2r-overlay/src/native.rs](../../../../../../backend/crates/d2r-overlay/src/native.rs) | [frontend/src/overlayOrders.ts](../../../../../../frontend/src/overlayOrders.ts) | Sends orders to the page | WebView2 script |
