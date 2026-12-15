---
type: C4 Component
title: Export file writers
status: stable
groma:
  id: export-writers
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-infra/src/csv_zip_writer.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/xlsx_writer.rs
  technology: Rust, crate d2r-infra, zip, rust_xlsxwriter
description: Builds the CSV zip and Excel files of the export
---

The two `TableWriter` adapters of the inventory export: a zip of CSV files and an `.xlsx` workbook dated by the clock, built in memory.
