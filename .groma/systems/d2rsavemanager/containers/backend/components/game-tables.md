---
type: C4 Component
title: Game tables
status: stable
groma:
  id: game-tables
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/codec_tables.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/lib.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/string_table.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/affixes.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/runewords.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/uniques_and_sets.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/skills_and_classes.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/gems.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/properties.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/experience.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/mercenaries.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/language.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/chronicle_sources.rs
      symbol: source_name
    - scanner: rust
      file: backend/crates/d2r-core/src/per_kind.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/game_mode.rs
  technology: Rust, crate d2r-core, embedded JSON / TXT tables
description: 'Embedded game data: items, affixes, sets, uniques, runewords, skills, mercenaries'
---

Loads the game tables embedded in the binary (donnees/): item bases and types, magic affixes, runewords, uniques and sets, gems and runes, properties, experience levels, mercenary rows, skills and classes, and the English / French string tables of the game. It also names what dropped a find of the Chronicle (a monster or an object) from its identifier. Every other domain part reads its game facts here. A D2R patch that adds an item or a stat needs these tables updated by hand (procedure in doc/procedures/game-data-update.md).
