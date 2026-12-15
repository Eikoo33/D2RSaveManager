---
type: C4 Component
title: Logging
status: stable
groma:
  id: logging
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-server/src/logging.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/rolling_file.rs
  technology: Rust, tracing
description: Application log on the console and in a rolling file
---

Configures the logs (English, local time) on the console of `d2r-server.exe` and in `logs/d2r-save-manager.log` of the data folder, rolled by size.
