---
type: C4 Component
title: Gathering of the copies
status: stable
groma:
  id: spare-items
  parent: d2rsavemanager
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/spare/spare_items.rs
  technology: Rust
description: Groups the copies of each unique, set item and runeword of the saves, tells which ones are in use, then builds the rows of the two lists
---
