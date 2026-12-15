---
type: C4 Component
title: Quest and waypoint rules
status: stable
groma:
  id: quest-rules
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/quest_status.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/quest_names.rs
  technology: Rust, crate d2r-core
description: State, pending reward and names of quests and waypoints
---

Reads the state of each of the 27 quests from its saved 16-bit word (done, started, not started) and the reward still to collect (Charsi's imbue, Larzuk's socket, Anya's personalisation, the resistance scroll), and names quests and waypoints in a language from the embedded strings.
