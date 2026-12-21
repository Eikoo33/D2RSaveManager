---
type: C4 Component
title: Log entries
status: stable
groma:
  id: logs-dto
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/logs/logs_dto.rs
      symbol: label
  technology: Rust, crate d2r-app, serde
description: Log entries served by the API
---

The structures behind `GET /api/logs`: one `LogEntry` per line of the log, and `RecentLogs`, the page of the latest entries.
