---
type: C4 Component
title: Reads and item search
status: stable
groma:
  id: reads-and-search
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/read_queries.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/search_index.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/item_search.rs
  technology: Rust, crate d2r-app
description: 'Queries over the snapshot: lists, details, status, search'
---

Answers the read requests from the current snapshot: characters, character and stash details, status counts and revision, and the item search with its filters, facets, grouping of copies, sorting and pages.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/scan/read_queries.rs](../../../../../../backend/crates/d2r-app/src/scan/read_queries.rs) | [backend/crates/d2r-core/src/search.rs](../../../../../../backend/crates/d2r-core/src/search.rs) | Matches queries | Rust |
