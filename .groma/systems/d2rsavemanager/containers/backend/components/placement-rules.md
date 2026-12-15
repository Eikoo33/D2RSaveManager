---
type: C4 Component
title: Item placement rules
status: stable
groma:
  id: placement-rules
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/placement.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/placement/attributes.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/placement/equipment.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/placement/limited_charms.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/placement/occupancy.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/placement/packing.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/move_buffer.rs
  technology: Rust, crate d2r-core
description: 'Where an item may go: grids, equipment slots, packing, carry limits'
---

The rules of the item move taken from the game: grid sizes and free cells (inventory 10×4, stash 10×10, cube 3×4), the packing of a series of items, equipment slots and their checks (body locations, hands, class, level, effective strength and dexterity with the items that remain usable), the uniques an inventory may hold only once, and the references of the move buffer (an item found again by its bytes in its candidate files).

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-core/src/placement.rs](../../../../../../backend/crates/d2r-core/src/placement.rs) | [backend/crates/d2r-core/src/codec_tables.rs](../../../../../../backend/crates/d2r-core/src/codec_tables.rs) | Reads item sizes and slots | Rust |
