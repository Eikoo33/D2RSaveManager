---
type: C4 Component
title: Application facade and inbound ports
status: stable
groma:
  id: application-facade
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/facade.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/lib.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound.rs
      symbol: settings
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/archive_commands.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/backup_commands.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/buffer_commands.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/jobs.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/move_commands.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/settings_commands.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/tray.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/restore_commands.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/favourites_commands.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/inbound/collection_commands.rs
  technology: Rust, crate d2r-app
description: Entry point of every use case for HTTP, timers and the icon
---

AppFacade builds the use cases from the outbound adapters it is given and implements the inbound ports: Application and its command traits (archive, backup, buffer, collection, favourites, move, restore, settings) for HTTP, Jobs for the timers, TrayFacade for the notification-area icon. It sequences use cases (a scan, then its history, then the refresh of the favourite lists, then the record of what the collection of the game mode shown sees for the first time) so that the inbound adapters hold no logic, and reads the languages and the miscellaneous-items setting from the current settings for each call.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/scan/library.rs](../../../../../../backend/crates/d2r-app/src/scan/library.rs) | Scans the saves | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/scan/read_queries.rs](../../../../../../backend/crates/d2r-app/src/scan/read_queries.rs) | Answers reads | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/item_move/move_service.rs](../../../../../../backend/crates/d2r-app/src/item_move/move_service.rs) | Moves items | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/item_move/buffer.rs](../../../../../../backend/crates/d2r-app/src/item_move/buffer.rs) | Manages the buffer | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/archive.rs](../../../../../../backend/crates/d2r-app/src/archive.rs) | Archives characters | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/backup.rs](../../../../../../backend/crates/d2r-app/src/backup.rs) | Backs up the saves | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/export.rs](../../../../../../backend/crates/d2r-app/src/export.rs) | Exports the inventory | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/settings.rs](../../../../../../backend/crates/d2r-app/src/settings.rs) | Reads and updates settings | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/backup/game_process.rs](../../../../../../backend/crates/d2r-app/src/backup/game_process.rs) | Checks the game | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/saves_write_lock.rs](../../../../../../backend/crates/d2r-app/src/saves_write_lock.rs) | Serialises item moves | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/favourites/favourites_service.rs](../../../../../../backend/crates/d2r-app/src/favourites/favourites_service.rs) | Manages favourite lists | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/collection/collection_service.rs](../../../../../../backend/crates/d2r-app/src/collection/collection_service.rs) | Manages the collection | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/data.rs](../../../../../../backend/crates/d2r-app/src/data.rs) | Exports and imports the data | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/collection/backup_copies.rs](../../../../../../backend/crates/d2r-app/src/collection/backup_copies.rs) | Lists and restores the copies of a collection | Rust |
| [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | [backend/crates/d2r-app/src/game_process.rs](../../../../../../backend/crates/d2r-app/src/game_process.rs) | Checks the game | Rust |
