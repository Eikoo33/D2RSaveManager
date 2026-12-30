---
type: C4 Component
title: REST API router
status: stable
groma:
  id: rest-api
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-http/src/router.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/lib.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/archive.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/backup_writes.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/body.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/buffer.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/export.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/item_move.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/settings_update.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/params.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/ports.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/views.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/views/archive.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/views/history.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/views/of_snapshot.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/views/saves.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/views/state.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/api_error.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/json_time.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/restore.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/favourites.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/request_log.rs
      symbol: log_request
    - scanner: rust
      file: backend/crates/d2r-http/src/router/logs.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/collection.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/data.rs
    - scanner: rust
      file: backend/crates/d2r-http/src/router/character.rs
      symbol: sheet
  technology: Rust, crate d2r-http, axum
description: The /api/* routes, their parameters, views and errors
---

The axum router of the API: typed query parameters and strict JSON bodies, one handler per route calling an inbound port of the application facade, HTTP-specific views (status, settings, backup, histories), the HTTP status of each error code and the single error format `{ code, message, timestamp }`, also used for unknown routes, wrong methods and refused bodies. The contract is described in `doc/technical/openapi.yaml`.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-http/src/router.rs](../../../../../../backend/crates/d2r-http/src/router.rs) | [backend/crates/d2r-app/src/facade.rs](../../../../../../backend/crates/d2r-app/src/facade.rs) | Calls use cases | Application port |
| [backend/crates/d2r-http/src/router.rs](../../../../../../backend/crates/d2r-http/src/router.rs) | [backend/crates/d2r-app/src/error_messages.rs](../../../../../../backend/crates/d2r-app/src/error_messages.rs) | Reports errors | ToErrorReport |
| [backend/crates/d2r-http/src/router.rs](../../../../../../backend/crates/d2r-http/src/router.rs) | [backend/crates/d2r-app/src/models.rs](../../../../../../backend/crates/d2r-app/src/models.rs) | Serialises the DTOs | serde |
| [backend/crates/d2r-http/src/router/data.rs](../../../../../../backend/crates/d2r-http/src/router/data.rs) | [backend/crates/d2r-app/src/data.rs](../../../../../../backend/crates/d2r-app/src/data.rs) | Serves the zip and receives the import | Rust |
| [backend/crates/d2r-http/src/router.rs](../../../../../../backend/crates/d2r-http/src/router.rs) | [backend/crates/d2r-app/src/scan/saves_dto.rs](../../../../../../backend/crates/d2r-app/src/scan/saves_dto.rs) | Serialises the DTOs | serde |
