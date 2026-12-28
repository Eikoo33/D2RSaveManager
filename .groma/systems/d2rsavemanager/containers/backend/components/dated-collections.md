---
type: C4 Component
title: Dated collections
status: stable
groma:
  id: dated-collections
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/dated_collection.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/dated_blocked_error_reports.rs
      symbol: to_error_report
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/dated_collections_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/dated_restore.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/dated_service.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/dated_store.rs
      symbol: keep_as_trophy
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/start_snapshot.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/trophy.rs
  technology: Rust
description: 'A collection started at a date: only the items found since then count, and it ends as a trophy'
---
