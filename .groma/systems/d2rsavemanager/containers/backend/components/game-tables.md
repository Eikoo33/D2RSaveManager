---
type: C4 Component
title: Game tables
status: stable
groma:
  id: game-tables
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/lib.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/game_mode.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/affixes.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/chronicle_sources.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/codec_tables.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/properties/columns.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/properties/effects.rs
      symbol: effect
    - scanner: rust
      file: backend/crates/d2r-game-data/src/experience.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/gems.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/language.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/lib.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/mercenaries.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/per_kind.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/properties.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/quest_names.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/properties/ranges.rs
      symbol: roll
    - scanner: rust
      file: backend/crates/d2r-game-data/src/runewords.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/elements.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/game_kind.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/string_table.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/txt_table.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/uniques_and_sets.rs
  technology: Rust, crate d2r-game-data, embedded JSON / TXT tables
description: 'Embedded game data: items, affixes, sets, uniques, runewords, mercenaries, texts'
---

Loads the game tables embedded in the binary (donnees/ of the crate d2r-game-data): item bases and types, magic affixes, runewords, uniques and sets, gems and runes, properties, experience levels, mercenary rows, and the English / French string tables of the game. It also holds the languages and the kinds of game, and names what dropped a find of the Chronicle (a monster or an object) from its identifier. The raw texts of the files stay private to the crate: the other parts only get the tables read from them. Every other domain part reads its game facts here. A D2R patch that adds an item or a stat needs these tables updated by hand (procedure in doc/procedures/game-data-update.md).
