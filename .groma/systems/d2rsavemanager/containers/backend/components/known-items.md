---
type: C4 Component
title: Known items
status: stable
groma:
  id: known-items
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/known_items.rs
      symbol: knows
  technology: Rust, crate d2r-core
description: Tells if the tables of a kind of game know an item
---

Checks that the base of an item, and those of the items in its sockets, exist in the tables of the kind of game of its character. A save can hold an item its kind of game does not have: the scan then ignores it, and the rules of placement do not count it.
