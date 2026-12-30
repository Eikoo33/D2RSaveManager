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
    - scanner: rust
      file: backend/crates/d2r-core/src/skill_effects.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/skill_formulas.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/skill_use.rs
      symbol: read
    - scanner: rust
      file: backend/crates/d2r-core/src/skill_screen.rs
      symbol: read
    - scanner: rust
      file: backend/crates/d2r-core/src/missiles.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/skill_buttons.rs
      symbol: read
    - scanner: rust
      file: backend/crates/d2r-core/src/skill_description.rs
      symbol: description_lines
  technology: Rust, crate d2r-core
description: Level of each skill of a character, and what the game tables say about a skill
---

Computes, for each weapon set, the level of every skill: the points invested, then the item bonuses (all skills, class, skill tab, damage element, named skill, out-of-class skill), the set bonuses by number of worn pieces and the auras items give when equipped (highest level kept, mercenary items excluded). A skill without points has a level only when an item names it. Each level comes with its composition by source. It reads the skills, classes and elements of the game tables.

It also reads what the tables of the game say about a skill: the weapons and the shape it asks for, its own damage by level, its missiles, the buttons that accept it, and the lines the character screen shows for it.
