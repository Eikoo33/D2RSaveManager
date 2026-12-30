---
type: C4 Component
title: Mercenary identity
status: stable
groma:
  id: mercenary-identity
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/mercenary_identity.rs
  technology: Rust, crate d2r-core
description: Name, kind, variant and level of the mercenary of a character
---

Turns the numbers a save holds about a mercenary into what the game shows: its name, its kind, the act and the difficulty where it is hired, the skill that sets its variant apart, its level and its experience up to the next level. The scan of a character asks for it in the language of the interface.
