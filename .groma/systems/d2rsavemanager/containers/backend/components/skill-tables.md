---
type: C4 Component
title: Skill tables
status: stable
groma:
  id: skill-tables
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-game-data/src/skills_and_classes.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/skill_buttons.rs
      symbol: read
    - scanner: rust
      file: backend/crates/d2r-game-data/src/skill_description.rs
      symbol: description_lines
    - scanner: rust
      file: backend/crates/d2r-game-data/src/skill_effects.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/skill_formulas.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/skill_screen.rs
      symbol: read
    - scanner: rust
      file: backend/crates/d2r-game-data/src/skill_use.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/missiles.rs
    - scanner: rust
      file: backend/crates/d2r-game-data/src/states.rs
  technology: Rust, crate d2r-game-data, embedded TXT tables
description: 'Embedded data of the skills: names, effects, formulas, missiles, states'
---

Loads the tables of the skills and of the classes embedded in the binary: names and trees, effects, values shown on the skill screen, description lines, missiles, and the states a skill puts on a character. It also evaluates the formulas written in these tables for a given level. Skill levels and the statistics of the character sheet read their skill facts here.
