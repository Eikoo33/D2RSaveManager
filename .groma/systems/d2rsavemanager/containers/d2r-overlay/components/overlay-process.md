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

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-overlay/src/startup.rs](../../../../../../backend/crates/d2r-overlay/src/startup.rs) | [backend/crates/d2r-server/src/config.rs](../../../../../../backend/crates/d2r-server/src/config.rs) | Reads the configuration | Rust |
| [backend/crates/d2r-overlay/src/startup.rs](../../../../../../backend/crates/d2r-overlay/src/startup.rs) | [backend/crates/d2r-server/src/logging.rs](../../../../../../backend/crates/d2r-server/src/logging.rs) | Writes its logs | Rust |
| [backend/crates/d2r-overlay/src/startup.rs](../../../../../../backend/crates/d2r-overlay/src/startup.rs) | [backend/crates/d2r-server/src/overlay_link.rs](../../../../../../backend/crates/d2r-server/src/overlay_link.rs) | Locks its data folder | File lock |
| [backend/crates/d2r-overlay/src/backend.rs](../../../../../../backend/crates/d2r-overlay/src/backend.rs) | [backend/crates/d2r-http/src/router.rs](../../../../../../backend/crates/d2r-http/src/router.rs) | Reads the settings | HTTP, GET /api/settings |
| [backend/crates/d2r-overlay/src/main.rs](../../../../../../backend/crates/d2r-overlay/src/main.rs) | [backend/crates/d2r-overlay/src/desktop.rs](../../../../../../backend/crates/d2r-overlay/src/desktop.rs) | Runs the windows | Rust |
| [backend/crates/d2r-overlay/src/channel.rs](../../../../../../backend/crates/d2r-overlay/src/channel.rs) | [backend/crates/d2r-overlay/src/overlay.rs](../../../../../../backend/crates/d2r-overlay/src/overlay.rs) | Turns orders into events | Rust |
