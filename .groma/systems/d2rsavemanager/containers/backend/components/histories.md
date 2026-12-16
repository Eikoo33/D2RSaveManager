---
type: C4 Component
title: Histories
status: stable
groma:
  id: histories
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/history.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/history/history_store.rs
      symbol: page_of
    - scanner: rust
      file: backend/crates/d2r-app/src/history/scan_history.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/history/backup_history.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/history/guarded.rs
  technology: Rust, crate d2r-app
description: Scan and backup run histories
---

Records each scan (with the saves that changed since the previous one) and each backup run, keeps a bounded number of entries, and serves them to the Scans and Backups tabs, through a `HistoryStore` port.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/history/history_store.rs](../../../../../../backend/crates/d2r-app/src/history/history_store.rs) | [backend/crates/d2r-infra/src/json_history_store.rs](../../../../../../backend/crates/d2r-infra/src/json_history_store.rs) | Writes the histories | HistoryStore port |
