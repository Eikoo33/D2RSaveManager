---
type: C4 Component
title: Save scan
status: stable
groma:
  id: save-scan
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/library.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/cached_read.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/character_scan.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/stash_scan.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/parse_cache.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/snapshot.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/scan_scheduler.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/recorded_scans.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/mode_entries.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/scan_error_reports.rs
      symbol: to_error_report
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/scan_history.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/homonyms.rs
      symbol: mark_homonyms
  technology: Rust, crate d2r-app
description: Reads the saves folder into an immutable snapshot
---

`SaveLibrary` walks the saves folder and its archive folders, reads each `.d2s` / `.d2i` through an in-memory parse cache (unchanged files are not parsed again), describes every item of the game mode shown and builds an immutable `Snapshot` with a fingerprint used as the API revision. For each game mode that is not shown, `ModeEntries` (`scan/mode_entries.rs`) keeps, from the saves already read and without describing them, the collection catalogue keys seen and the Chronicles of the shared stashes, so that the collection of every mode is updated after a scan. Reads share a valid snapshot without waiting; one scan runs at a time. Triggers: start-up, schedule, manual, settings change, and a quick fingerprint check while the game runs. Each scan is recorded in the scan history before its call returns.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/scan/cached_read.rs](../../../../../../backend/crates/d2r-app/src/scan/cached_read.rs) | [backend/crates/d2r-save/src/character.rs](../../../../../../backend/crates/d2r-save/src/character.rs) | Parses the saves | Rust |
| [backend/crates/d2r-app/src/scan/character_scan.rs](../../../../../../backend/crates/d2r-app/src/scan/character_scan.rs) | [backend/crates/d2r-core/src/describe/item_describer.rs](../../../../../../backend/crates/d2r-core/src/describe/item_describer.rs) | Describes items | Rust |
| [backend/crates/d2r-app/src/scan/character_scan.rs](../../../../../../backend/crates/d2r-app/src/scan/character_scan.rs) | [backend/crates/d2r-core/src/statistics.rs](../../../../../../backend/crates/d2r-core/src/statistics.rs) | Computes statistics | Rust |
| [backend/crates/d2r-app/src/scan/snapshot.rs](../../../../../../backend/crates/d2r-app/src/scan/snapshot.rs) | [backend/crates/d2r-app/src/save_store.rs](../../../../../../backend/crates/d2r-app/src/save_store.rs) | Reads save files | SaveStore port |
| [backend/crates/d2r-app/src/scan/recorded_scans.rs](../../../../../../backend/crates/d2r-app/src/scan/recorded_scans.rs) | [backend/crates/d2r-app/src/history/scan_history.rs](../../../../../../backend/crates/d2r-app/src/history/scan_history.rs) | Records each scan | Rust |
| [backend/crates/d2r-app/src/scan/recorded_scans.rs](../../../../../../backend/crates/d2r-app/src/scan/recorded_scans.rs) | [backend/crates/d2r-app/src/favourites/favourites_service.rs](../../../../../../backend/crates/d2r-app/src/favourites/favourites_service.rs) | Refreshes the lists | after_each_scan callback |
| [backend/crates/d2r-app/src/scan/recorded_scans.rs](../../../../../../backend/crates/d2r-app/src/scan/recorded_scans.rs) | [backend/crates/d2r-app/src/scan/scan_history.rs](../../../../../../backend/crates/d2r-app/src/scan/scan_history.rs) | Records each scan | Rust |
| [backend/crates/d2r-app/src/scan/scan_history.rs](../../../../../../backend/crates/d2r-app/src/scan/scan_history.rs) | [backend/crates/d2r-app/src/history/history_store.rs](../../../../../../backend/crates/d2r-app/src/history/history_store.rs) | Records each scan | Rust |
