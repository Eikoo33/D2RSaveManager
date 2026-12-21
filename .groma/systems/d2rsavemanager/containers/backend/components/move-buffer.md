---
type: C4 Component
title: Move buffer
status: stable
groma:
  id: move-buffer
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/buffer.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/buffer_store.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/buffer_view.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/buffer_error_reports.rs
      symbol: to_error_report
  technology: Rust, crate d2r-app
description: Items set aside to be moved later
---

Keeps references to items the player wants to move later (file, list, byte range, identifier, content hash), checks them again against their candidate files when listed, and stores them through a port in the data folder.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/item_move/buffer.rs](../../../../../../backend/crates/d2r-app/src/item_move/buffer.rs) | [backend/crates/d2r-core/src/placement.rs](../../../../../../backend/crates/d2r-core/src/placement.rs) | Resolves item references | Rust |
| [backend/crates/d2r-app/src/item_move/buffer.rs](../../../../../../backend/crates/d2r-app/src/item_move/buffer.rs) | [backend/crates/d2r-infra/src/json_move_buffer_store.rs](../../../../../../backend/crates/d2r-infra/src/json_move_buffer_store.rs) | Stores the buffer | MoveBufferStore port |
