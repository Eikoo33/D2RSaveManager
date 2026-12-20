---
type: C4 Component
title: API data model
status: stable
groma:
  id: api-models
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/models.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/archive.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/buffer.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/export.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/item_move.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/items.rs
      symbol: serialize
    - scanner: rust
      file: backend/crates/d2r-app/src/models/quests.rs
      symbol: all
    - scanner: rust
      file: backend/crates/d2r-app/src/models/saves.rs
      symbol: new
    - scanner: rust
      file: backend/crates/d2r-app/src/models/sets_and_uniques.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/statistics.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/skills.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/restore.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/favourites.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/collection.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/models/data.rs
  technology: Rust, crate d2r-app, serde
description: Data transfer objects served by the API
---

The serialisable structures the API returns: characters and their detail (layout, statistics, mercenary, quests, skills tab with its trees, out-of-class skills and item bonuses), shared stashes, item records, sets and uniques, archive results, export sheets, move previews, the buffer view, the favourite lists with their copies and the collection view (counts, wall, last finds, progress). They are built from the snapshot and the domain results in the requested languages.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/models/quests.rs](../../../../../../backend/crates/d2r-app/src/models/quests.rs) | [backend/crates/d2r-core/src/quest_status.rs](../../../../../../backend/crates/d2r-core/src/quest_status.rs) | Names quest states | Rust |
