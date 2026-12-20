---
type: C4 Component
title: Collection copies
status: stable
groma:
  id: collection-copies
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/collection_copies.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/backup_copies.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/collection/copy_store.rs
  technology: Rust, crate d2r-app
description: Copies the collection into each dated backup and restores it from one
---

A backup copies the file of the collection of its game mode into its dated folder. The user lists these copies and restores one: the current collection is set aside first, then replaced. A restore is refused while a backup runs. The CopyStore port reaches the files; its adapter lives in d2r-infra.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/collection/backup_copies.rs](../../../../../../backend/crates/d2r-app/src/collection/backup_copies.rs) | [backend/crates/d2r-app/src/collection/collection_service.rs](../../../../../../backend/crates/d2r-app/src/collection/collection_service.rs) | Replaces the collection on a restore | Rust |
