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
      file: backend/crates/d2r-core/src/rune_upgrades.rs
      symbol: cube_upgrade
    - scanner: rust
      file: backend/crates/d2r-core/src/collection_catalogue/kind_only_list.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/collection_catalogue/search.rs
  technology: Rust, crate d2r-core
description: Everything there is to find in a kind of game, and how the cube upgrades runes
---

Builds, from the game tables, the catalogue of a kind of game: its uniques (quest items left out), set items, runes and runewords, each with its key, its names and what the wall needs to sort it. Two lists kept by hand name what only exists in one kind of game: the catalogue of Reign of the Warlock leaves out the Expansion-only list (the six original sunder charms), the catalogue of the Expansion leaves out the list of what only exists in Reign of the Warlock (procedure in doc/procedures/collection-kind-only-lists.md). It also holds the rule of the rune upgrades of the Horadric Cube (how many runes of one rank make the next), which the collection uses to tell a rune made in the cube from a rune picked up.
