---
type: C4 Component
title: Error reporting
status: stable
groma:
  id: error-reporting
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/error_messages.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/error_messages/buffer.rs
      symbol: to_error_report
    - scanner: rust
      file: backend/crates/d2r-app/src/error_messages/item_move.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/error_chain.rs
      symbol: fmt
    - scanner: rust
      file: backend/crates/d2r-app/src/error_messages/restore.rs
      symbol: to_error_report
    - scanner: rust
      file: backend/crates/d2r-app/src/error_messages/favourites.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/error_messages/collection.rs
      symbol: to_error_report
    - scanner: rust
      file: backend/crates/d2r-app/src/error_messages/data.rs
  technology: Rust, crate d2r-app
description: Error codes and user texts of the typed errors
---

Gives each typed error of the application its stable code and its text in the interface language, so that every inbound adapter reports it the same way, and writes an error with its chain of causes for the logs.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/error_messages.rs](../../../../../../backend/crates/d2r-app/src/error_messages.rs) | [backend/crates/d2r-core/src/translations.rs](../../../../../../backend/crates/d2r-core/src/translations.rs) | Looks up texts | Rust |
