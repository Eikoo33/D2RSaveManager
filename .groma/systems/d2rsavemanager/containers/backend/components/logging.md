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
    - scanner: rust
      file: backend/crates/d2r-app/src/logs.rs
      symbol: logs_folder
    - scanner: rust
      file: backend/crates/d2r-app/src/logs/log_line.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/logs/recent_logs.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/logs/log_files.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/logs/folder_opener.rs
      symbol: open
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/log_commands.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/logs.rs
      symbol: label
  technology: Rust, tracing
description: 'Application log on the console and in a rolling file: format of a line, level, reading of the last events, opening of the logs folder'
---

Configures the logs (English, local time) on the console of `d2r-server.exe` and in `logs/d2r-save-manager.log` of the data folder, rolled by size.
