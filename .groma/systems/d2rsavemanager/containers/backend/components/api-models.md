---
type: C4 Component
title: Scan data model
status: stable
groma:
  id: api-models
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/items_dto.rs
      symbol: serialize
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/quests_dto.rs
      symbol: all
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/saves_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/sets_and_uniques_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/skills_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/statistics_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/auras_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/sheet_choice.rs
      symbol: timed_skills_of
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/skill_buttons_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/mercenary_skills_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/passive_skills_dto.rs
      symbol: new
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/passive_chances_dto.rs
      symbol: new
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/timed_skills_dto.rs
  technology: Rust, crate d2r-app, serde
description: Data transfer objects the scan fills
---

The serialisable structures the reads of the scan return: characters and their detail (layout, statistics, mercenary, quests, skills tab with its trees, out-of-class skills and item bonuses), shared stashes, item records, sets and uniques. They are built from the snapshot in the requested languages. The structures of the other domains (archive, export, move, buffer, favourites, collection, backups, data, logs) belong to the component of their domain.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/models/quests.rs](../../../../../../backend/crates/d2r-app/src/models/quests.rs) | [backend/crates/d2r-core/src/quest_status.rs](../../../../../../backend/crates/d2r-core/src/quest_status.rs) | Names quest states | Rust |
| [backend/crates/d2r-app/src/scan/quests_dto.rs](../../../../../../backend/crates/d2r-app/src/scan/quests_dto.rs) | [backend/crates/d2r-core/src/quest_status.rs](../../../../../../backend/crates/d2r-core/src/quest_status.rs) | Names quest states | Rust |
