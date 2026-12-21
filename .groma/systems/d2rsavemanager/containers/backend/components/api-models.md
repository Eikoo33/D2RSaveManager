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
      file: backend/crates/d2r-app/src/models/quests.rs
      symbol: all
  technology: Rust, crate d2r-app, serde
description: Data transfer objects served by the API
---

The serialisable structures the API returns: characters and their detail (layout, statistics, mercenary, quests, skills tab with its trees, out-of-class skills and item bonuses), shared stashes, item records, sets and uniques, archive results, export sheets, move previews, the buffer view, the favourite lists with their copies and the collection view (counts, wall, last finds, progress). They are built from the snapshot and the domain results in the requested languages.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/models/quests.rs](../../../../../../backend/crates/d2r-app/src/models/quests.rs) | [backend/crates/d2r-core/src/quest_status.rs](../../../../../../backend/crates/d2r-core/src/quest_status.rs) | Names quest states | Rust |
