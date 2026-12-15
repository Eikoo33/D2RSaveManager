---
type: C4 Component
title: Time
status: stable
groma:
  id: time
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/time.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/time/clock.rs
      symbol: local_date_time
    - scanner: rust
      file: backend/crates/d2r-app/src/time/local_time.rs
      symbol: of
    - scanner: rust
      file: backend/crates/d2r-app/src/time/millis.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/time/timestamp.rs
  technology: Rust, crate d2r-app
description: Clock port, instants and local time
---

The `Clock` port and the time types of the application (instants in milliseconds, durations, local date and time), so that every schedule and history is testable with a fake clock.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/time/clock.rs](../../../../../../backend/crates/d2r-app/src/time/clock.rs) | [backend/crates/d2r-infra/src/system_clock.rs](../../../../../../backend/crates/d2r-infra/src/system_clock.rs) | Reads the time | Clock port |
