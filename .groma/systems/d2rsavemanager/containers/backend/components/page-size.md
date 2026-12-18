---
type: C4 Component
title: Page size
status: stable
groma:
  id: page-size
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/page_size.rs
  technology: Rust, crate d2r-app
description: The number of rows of a page, always inside its range
---

A page size that can only hold a valid value: from 1 to a largest value, with a usual value by default. It is built at the HTTP boundary, where an out-of-range value is refused, so the histories and the item search never bound a size themselves. Two uses: the histories of the scans and backups (1 to 100, 20 by default) and the item search (1 to 1000, 100 by default).
