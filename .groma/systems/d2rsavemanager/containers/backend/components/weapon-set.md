---
type: C4 Component
title: Weapon tab in hand
status: stable
groma:
  id: weapon-set
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-save/src/weapon_set.rs
description: Reads which weapon tab of the game, I or II, was in hand at the last save, and gives the slot of each hand in the file.
---
