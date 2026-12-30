---
type: C4 Component
title: Skill levels and skill tables
status: stable
groma:
  id: skill-levels
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/skills.rs
  technology: Rust, crate d2r-core
description: Level of each skill of a character, by weapon set and by source
---

Computes, for each weapon set, the level of every skill: the points invested, then the item bonuses (all skills, class, skill tab, damage element, named skill, out-of-class skill), the set bonuses by number of worn pieces and the auras items give when equipped (highest level kept, mercenary items excluded). A skill without points has a level only when an item names it. Each level comes with its composition by source. It reads the skills, classes and elements in the skill tables.
