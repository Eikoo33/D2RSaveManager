---
type: C4 Component
title: Search query matching
status: stable
groma:
  id: search-matching
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/search.rs
  technology: Rust, crate d2r-core
description: Query syntax, normalisation and matching of the item search
---

Normalises text (accents, case) and parses the search syntax of the Items tab, then tells whether a described item matches a query. The application's search index applies it to the snapshot.
