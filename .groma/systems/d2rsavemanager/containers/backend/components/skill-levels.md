---
type: C4 Component
title: Skill levels
status: stable
groma:
  id: skill-levels
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/skills.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/skill_effects.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/skill_formulas.rs
  technology: Rust, crate d2r-core
description: Level of each skill of a character, from its points and its items
---

Computes, for each weapon set, the level of every skill: the points invested, then the item bonuses (all skills, class, skill tab, damage element, named skill, out-of-class skill), the set bonuses by number of worn pieces and the auras items give when equipped (highest level kept, mercenary items excluded). A skill without points has a level only when an item names it. Each level comes with its composition by source. It reads the skills, classes and elements of the game tables.
