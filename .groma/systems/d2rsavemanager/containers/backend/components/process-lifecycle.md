---
type: C4 Component
title: Process lifecycle
status: stable
groma:
  id: process-lifecycle
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-server/src/startup.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/single_instance.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/stop_signal.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/quit.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/browser.rs
      symbol: open
  technology: Rust, crate d2r-server, tokio
description: Single instance, clean stop, --quit and --open
---

Ensures one instance per data folder (a second launch opens the interface instead), stops cleanly on a signal or on `--quit` received through a named pipe, and opens the interface in the default browser.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-server/src/startup.rs](../../../../../../backend/crates/d2r-server/src/startup.rs) | [backend/crates/d2r-server/src/services.rs](../../../../../../backend/crates/d2r-server/src/services.rs) | Builds the services | Rust |
| [backend/crates/d2r-server/src/startup.rs](../../../../../../backend/crates/d2r-server/src/startup.rs) | [backend/crates/d2r-server/src/server.rs](../../../../../../backend/crates/d2r-server/src/server.rs) | Starts serving | tokio |
| [backend/crates/d2r-server/src/startup.rs](../../../../../../backend/crates/d2r-server/src/startup.rs) | [backend/crates/d2r-server/src/timer.rs](../../../../../../backend/crates/d2r-server/src/timer.rs) | Starts the timers | tokio |
| [backend/crates/d2r-server/src/startup.rs](../../../../../../backend/crates/d2r-server/src/startup.rs) | [backend/crates/d2r-server/src/tray.rs](../../../../../../backend/crates/d2r-server/src/tray.rs) | Shows the icon | winit |
| [backend/crates/d2r-server/src/startup.rs](../../../../../../backend/crates/d2r-server/src/startup.rs) | [backend/crates/d2r-server/src/logging.rs](../../../../../../backend/crates/d2r-server/src/logging.rs) | Installs the logs | tracing |
| [backend/crates/d2r-server/src/startup.rs](../../../../../../backend/crates/d2r-server/src/startup.rs) | [backend/crates/d2r-server/src/game_follower.rs](../../../../../../backend/crates/d2r-server/src/game_follower.rs) | Starts the game follower | Rust |
