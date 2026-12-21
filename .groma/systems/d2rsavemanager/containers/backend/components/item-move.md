---
type: C4 Component
title: Item move
status: stable
groma:
  id: item-move
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/move_service.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/move_service/series.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/move_request.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/reference_key.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/save_items.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/save_rewrite.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/move_log.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/move_answer.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/item_move/move_error_reports.rs
  technology: Rust, crate d2r-app
description: Previews and executes moving items between saves
---

Reads the source and destination saves again, checks the move against the placement rules (cells, equipment, cube, hidden items, limited charms), returns a preview with its warnings, then executes it: the item bytes are grafted, the rewritten files read back as a control, and all files replaced together (original kept as `.bak`, new content written then renamed). Refused while the game runs; the snapshot is invalidated afterwards.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/item_move/move_service.rs](../../../../../../backend/crates/d2r-app/src/item_move/move_service.rs) | [backend/crates/d2r-core/src/placement.rs](../../../../../../backend/crates/d2r-core/src/placement.rs) | Checks the destination | Rust |
| [backend/crates/d2r-app/src/item_move/move_service.rs](../../../../../../backend/crates/d2r-app/src/item_move/move_service.rs) | [backend/crates/d2r-save/src/graft.rs](../../../../../../backend/crates/d2r-save/src/graft.rs) | Grafts item bytes | Rust |
| [backend/crates/d2r-app/src/item_move/move_service.rs](../../../../../../backend/crates/d2r-app/src/item_move/move_service.rs) | [backend/crates/d2r-app/src/save_store.rs](../../../../../../backend/crates/d2r-app/src/save_store.rs) | Rewrites save files | SaveRewriter port |
