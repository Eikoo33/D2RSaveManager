---
type: C4 Component
title: Active skills with a duration
status: stable
groma:
  id: timed-skills
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/statistics/timed_skills.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/states.rs
  technology: Rust, crate d2r-core
description: Skills with a duration that the user says are active, their levels, their exclusions and what they add to the statistics
---

The user ticks the skills that are active on a character. This component lists the skills that a character can make active, from its points and its items. It gives the level of each one, the skills that it excludes, the equipment that it asks for, and the statistics that it adds to the character and to its mercenary. The table of the states of the game tells which skills exclude each other.
