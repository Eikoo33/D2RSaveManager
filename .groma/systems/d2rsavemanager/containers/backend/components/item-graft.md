---
type: C4 Component
title: Item byte graft
status: stable
groma:
  id: item-graft
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-save/src/graft.rs
    - scanner: rust
      file: backend/crates/d2r-save/src/stash_graft.rs
    - scanner: rust
      file: backend/crates/d2r-save/src/item_position.rs
  technology: Rust, crate d2r-save
description: Moves the bytes of an item between item lists of save files
---

The writing side of the save format: it rewrites the position bits of an item, removes or inserts its bytes in an item list of a `.d2s` or in a normal tab of a `.d2i`, then rewrites the counts, sizes and the checksum. A full re-encoding writer is designed but not implemented; the item move only grafts bytes.
