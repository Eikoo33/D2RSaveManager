---
type: C4 Component
title: Selected skills
status: stable
groma:
  id: selected-skills
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/selected_skill.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/attacker.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/button_choice.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/lasting_damage.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/mercenary_skills.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/shapes.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/shield_and_boots.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/spell_damage.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/usable_skills.rs
      symbol: usable_skills
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/skill_bonuses.rs
  technology: Rust, crate d2r-core
description: Attack rating and damage of the skills a character or its mercenary uses
---

Computes the values of the two skills on the buttons of a character, for each weapon set, and of the skills of its mercenary. The skills come from the save or from the choice of the user. The active aura, the shape of a druid and Holy Shield are inputs.

A skill is a hit with a weapon, a kick, a blow of the shield, a spell, a spell whose damage lasts, or an aura with a damage. Each kind has its own computation. Each value comes with its detail by source, synergies included. A skill whose formula is not known has no value.

It relies on the skill tables and levels of Skill levels, and on the weapons and bonuses of Wearer statistics.
