---
type: C4 Component
title: Inventory export
status: stable
groma:
  id: inventory-export
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/export.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/export/format.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/export/grouping.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/export/inventory.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/export/rows.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/export/sheet.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/export/table.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/export/export_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/export/export_error_reports.rs
      symbol: to_error_report
  technology: Rust, crate d2r-app
description: 'Exports the items into sheets: CSV zip, Excel or JSON'
---

Sorts the indexed items into the export sheets, builds their headers and rows in the interface language and hands them to a `TableWriter` port (one adapter per file format), or returns the JSON sheets.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/export/inventory.rs](../../../../../../backend/crates/d2r-app/src/export/inventory.rs) | [backend/crates/d2r-infra/src/xlsx_writer.rs](../../../../../../backend/crates/d2r-infra/src/xlsx_writer.rs) | Writes the files | TableWriter port |
