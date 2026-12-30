---
type: C4 Component
title: Collection tracking
status: stable
groma:
  id: collection
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/collection.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/collection_service.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/collection_store.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/collection_view.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/mode_collection.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/rune_counts.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/collection_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/collection_error_reports.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/catalogue_dto.rs
      symbol: of
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/catalogue_search.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/reference_item.rs
      symbol: reference_item
  technology: Rust, crate d2r-app
description: What the player has found among the uniques, set items, runes and runewords
---

Keeps one collection per game mode through the CollectionStore port: when it was started and every entry of the catalogue found, with its date and origin. A collection is started by the player, empty or by taking over the game's Chronicle and what the saves hold. After each scan it records what the game mode shown holds for the first time, the Chronicle first in Reign of the Warlock; a find is never removed. It keeps how many of each rune the saves held at the last scan, so that a rune made in the Horadric Cube is not taken as a find. It builds the view served to the Collection tab: the wall by category, family, type and tier, the state of each entry (missing, owned, no longer owned), the last finds, the progress over time and the new finds, cleared once the tab is consulted. It never writes a save.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/collection/collection_service.rs](../../../../../../backend/crates/d2r-app/src/collection/collection_service.rs) | [backend/crates/d2r-infra/src/json_collection_store.rs](../../../../../../backend/crates/d2r-infra/src/json_collection_store.rs) | Stores the collections | CollectionStore port |
| [backend/crates/d2r-app/src/collection/collection_service.rs](../../../../../../backend/crates/d2r-app/src/collection/collection_service.rs) | [backend/crates/d2r-core/src/collection_catalogue.rs](../../../../../../backend/crates/d2r-core/src/collection_catalogue.rs) | Reads the catalogue | Rust |
| [backend/crates/d2r-app/src/collection/collection_service.rs](../../../../../../backend/crates/d2r-app/src/collection/collection_service.rs) | [backend/crates/d2r-save/src/chronicle.rs](../../../../../../backend/crates/d2r-save/src/chronicle.rs) | Takes the Chronicle finds | Rust |
| [backend/crates/d2r-app/src/collection/collection_view.rs](../../../../../../backend/crates/d2r-app/src/collection/collection_view.rs) | [backend/crates/d2r-core/src/chronicle_sources.rs](../../../../../../backend/crates/d2r-core/src/chronicle_sources.rs) | Names what dropped a find | Rust |
| [backend/crates/d2r-app/src/collection/collection_view.rs](../../../../../../backend/crates/d2r-app/src/collection/collection_view.rs) | [backend/crates/d2r-core/src/codec_tables.rs](../../../../../../backend/crates/d2r-core/src/codec_tables.rs) | Sorts entries by type | Rust |
| [backend/crates/d2r-app/src/collection/reference_item.rs](../../../../../../backend/crates/d2r-app/src/collection/reference_item.rs) | [backend/crates/d2r-core/src/describe/reference.rs](../../../../../../backend/crates/d2r-core/src/describe/reference.rs) | Describes an unowned item | Rust |
