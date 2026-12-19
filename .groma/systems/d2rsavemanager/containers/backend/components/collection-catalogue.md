---
type: C4 Component
title: Collection catalogue
status: stable
groma:
  id: collection-catalogue
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/collection_catalogue.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/collection_catalogue/warlock_only.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/rune_upgrades.rs
      symbol: cube_upgrade
  technology: Rust, crate d2r-core
description: Everything there is to find in a kind of game, and how the cube upgrades runes
---

Builds, from the game tables, the catalogue of a kind of game: its uniques (quest items left out), set items, runes and runewords, each with its key, its names and what the wall needs to sort it. A list kept by hand names what only exists in Reign of the Warlock, so that the Expansion catalogue leaves it out (procedure in doc/procedures/collection-warlock-only-list.md). It also holds the rule of the rune upgrades of the Horadric Cube (how many runes of one rank make the next), which the collection uses to tell a rune made in the cube from a rune picked up.
