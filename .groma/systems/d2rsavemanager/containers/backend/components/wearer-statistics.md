---
type: C4 Component
title: Wearer statistics
status: stable
groma:
  id: wearer-statistics
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/damage.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/defense.rs
      symbol: mercenary_defense
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/advanced.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/attack.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/auras.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/passives.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/two_weapons.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/with_skills.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/passive_lines.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/shares.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/passive_chances.rs
  technology: Rust, crate d2r-core
description: Statistics of a character and its mercenary, base and with items
---

Computes attributes, life, mana, resistances by difficulty, speeds, find and reductions of a character, and of its mercenary its defense and damage, both from the save alone and with the active items, set bonuses and socketed items; every value comes with its detail by source (base, quest, item, set bonus, cap), whose whole points add up exactly to it.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-core/src/statistics.rs](../../../../../../backend/crates/d2r-core/src/statistics.rs) | [backend/crates/d2r-core/src/codec_tables.rs](../../../../../../backend/crates/d2r-core/src/codec_tables.rs) | Reads stat rules | Rust |
