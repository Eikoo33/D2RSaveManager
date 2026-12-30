---
type: C4 Component
title: Reference description
status: stable
groma:
  id: reference-description
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/reference.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/reference_base.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/table_rows.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/describe/random_skills.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/properties/columns.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/properties/effects.rs
      symbol: effect
  technology: Rust
description: The card of a unique or set item that nobody has to own, from the game tables alone
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-core/src/describe/reference.rs](../../../../../../backend/crates/d2r-core/src/describe/reference.rs) | [backend/crates/d2r-core/src/uniques_and_sets.rs](../../../../../../backend/crates/d2r-core/src/uniques_and_sets.rs) | Reads the game tables | Rust |
| [backend/crates/d2r-core/src/describe/reference.rs](../../../../../../backend/crates/d2r-core/src/describe/reference.rs) | [backend/crates/d2r-core/src/describe/item_describer.rs](../../../../../../backend/crates/d2r-core/src/describe/item_describer.rs) | Writes the property lines | Rust |
