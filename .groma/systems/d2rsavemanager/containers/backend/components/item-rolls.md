---
type: C4 Component
title: Item rolls
status: stable
groma:
  id: item-rolls
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/rolls.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/properties/ranges.rs
      symbol: roll
  technology: Rust
description: The values the game picked when it made an item, with their ranges
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-core/src/describe/rolls.rs](../../../../../../backend/crates/d2r-core/src/describe/rolls.rs) | [backend/crates/d2r-core/src/properties.rs](../../../../../../backend/crates/d2r-core/src/properties.rs) | Reads the ranges | Rust |
