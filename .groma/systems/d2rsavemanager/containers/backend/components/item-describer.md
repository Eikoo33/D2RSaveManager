---
type: C4 Component
title: Item describer
status: stable
groma:
  id: item-describer
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/item_describer.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/mod.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/name.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/stat.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/stats.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/text_format.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/described_item.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/required_level.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/required_attributes.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/badges.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/span.rs
  technology: Rust, crate d2r-core
description: Turns a parsed item into the text the game shows
---

Builds a `DescribedItem` from an item of the save reader and the game tables, in a given language: name (magic, rare, set, unique, runeword), properties formatted as in the game, required level, strength, dexterity and class, set and unique membership, inventory size and image variant. The scan, the item move, the buffer and the export all describe items through it.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-core/src/describe/item_describer.rs](../../../../../../backend/crates/d2r-core/src/describe/item_describer.rs) | [backend/crates/d2r-core/src/codec_tables.rs](../../../../../../backend/crates/d2r-core/src/codec_tables.rs) | Reads game data | Rust |
| [backend/crates/d2r-core/src/describe/described_item.rs](../../../../../../backend/crates/d2r-core/src/describe/described_item.rs) | [backend/crates/d2r-core/src/describe/rolls.rs](../../../../../../backend/crates/d2r-core/src/describe/rolls.rs) | Lists the rolls | Rust |
