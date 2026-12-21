---
type: C4 Component
title: Favourite lists
status: stable
groma:
  id: favourites
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/favourites.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/favourites/favourite_items.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/favourites/favourite_list.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/favourites/favourites_service.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/favourites/favourites_store.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/favourites/favourites_view.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/favourites/favourites_error_reports.rs
  technology: Rust, crate d2r-app
description: Named lists of items the player wants to find again
---

Keeps named lists of favourite items through the FavouritesStore port, one list per file of the data folder. Its use cases list, create, rename and delete a list (names follow the Windows file-name rules and are unique regardless of case) and add or remove an item; changes are made one at a time under a lock. An entry holds the game identifier of the item, so a compact item or one hidden by the settings is refused, and a snapshot of its description with the last place it was seen. Each list is read through the current snapshot (every copy of an entry found by its identifier); after each scan the lists whose entries moved or changed are rewritten from their first copy, and an entry found nowhere keeps its last known place. A list can be put in the move buffer: the first copy of each entry is handed to the buffer by a callback the facade supplies. The lists write no save, so they stay available while the game runs.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/favourites/favourites_service.rs](../../../../../../backend/crates/d2r-app/src/favourites/favourites_service.rs) | [backend/crates/d2r-infra/src/json_favourites_store.rs](../../../../../../backend/crates/d2r-infra/src/json_favourites_store.rs) | Stores the lists | FavouritesStore port |
