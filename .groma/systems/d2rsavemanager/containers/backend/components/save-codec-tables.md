---
type: C4 Component
title: Save codec tables
status: stable
groma:
  id: save-codec-tables
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-game-data/src/save_codec.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/codec_sources.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/item_stat.rs
  technology: Rust, crate d2r-game-data, embedded TXT tables
description: Widths and flags needed to read the items of a save
---

Loads, for each version of the save format, how many bits each statistic takes and what each item base carries (armour, durability, quantity). The save reader needs them to walk through the bits of an item. It also embeds the codec files that the description of the items reads.
