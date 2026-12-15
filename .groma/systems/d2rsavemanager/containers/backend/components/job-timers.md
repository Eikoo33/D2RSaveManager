---
type: C4 Component
title: Job timers
status: stable
groma:
  id: job-timers
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-server/src/timer.rs
  technology: Rust, crate d2r-server, tokio
description: Runs the scheduled scans and backups
---

Tokio tasks that run the jobs of the facade (scheduled scan, live scan while the game runs, backups) when their schedulers decide, each on a blocking thread.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-server/src/timer.rs](../../../../../../backend/crates/d2r-server/src/timer.rs) | [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | Runs scheduled jobs | Jobs port |
