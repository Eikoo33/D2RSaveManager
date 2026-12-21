---
type: C4 Component
title: Data export and import
status: stable
groma:
  id: data-export-import
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/data/data_export.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/data.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/data/data_import.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/data/data_folder.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/data_commands.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/data/data_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/data/data_error_reports.rs
  technology: Rust, crate d2r-app
description: Exports the data folder as a zip and imports such a zip back
---

Builds a zip of the files of the data folder the user chose (settings, collections, favourite lists, histories), with a manifest, and reads such a zip back: each file is checked by the reader of its kind before anything is written, then the files replace those of the data folder and the application reloads them. The DataFolder port reaches the disk; its adapter lives in d2r-infra.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/data.rs](../../../../../../backend/crates/d2r-app/src/data.rs) | [backend/crates/d2r-infra/src/data_folder.rs](../../../../../../backend/crates/d2r-infra/src/data_folder.rs) | Reads and writes the files of the data folder | DataFolder port |
