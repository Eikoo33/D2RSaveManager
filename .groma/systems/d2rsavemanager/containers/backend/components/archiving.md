---
type: C4 Component
title: Archiving
status: stable
groma:
  id: archiving
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/archive.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/archive/archive_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/archive/archive_error_reports.rs
      symbol: to_error_report
  technology: Rust, crate d2r-app
description: Moves character files between the saves folder and archive folders
---

Moves the files of a character into an archive subfolder of the saves folder, which the game no longer sees, or back to the root, refusing while the game runs; the snapshot is invalidated afterwards.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/archive.rs](../../../../../../backend/crates/d2r-app/src/archive.rs) | [backend/crates/d2r-app/src/saves_write_lock.rs](../../../../../../backend/crates/d2r-app/src/saves_write_lock.rs) | Serialises writes | Rust |
| [backend/crates/d2r-app/src/archive.rs](../../../../../../backend/crates/d2r-app/src/archive.rs) | [backend/crates/d2r-app/src/save_store.rs](../../../../../../backend/crates/d2r-app/src/save_store.rs) | Moves save files | SaveStore port |
