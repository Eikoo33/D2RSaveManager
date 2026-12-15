---
type: C4 Component
title: Composition and configuration
status: stable
groma:
  id: composition-root
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-server/src/services.rs
      symbol: services
    - scanner: rust
      file: backend/crates/d2r-server/src/config.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/lib.rs
    - scanner: rust
      file: backend/crates/d2r-server/src/main.rs
      symbol: main
    - scanner: rust
      file: backend/crates/d2r-server/src/bin/d2r-save-manager.rs
      symbol: main
  technology: Rust, crate d2r-server
description: Reads the configuration and assembles the application
---

The two executables' entry points: reads the configuration (command line, settings file, defaults), chooses the real outbound adapters and builds the application facade, then starts the server, the timers and, for `d2r-save-manager.exe`, the notification-area icon. Holds no business logic.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-server/src/main.rs](../../../../../../backend/crates/d2r-server/src/main.rs) | [backend/crates/d2r-server/src/startup.rs](../../../../../../backend/crates/d2r-server/src/startup.rs) | Launches the backend | Rust |
| [backend/crates/d2r-server/src/services.rs](../../../../../../backend/crates/d2r-server/src/services.rs) | [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | Builds the facade | Constructor injection |
