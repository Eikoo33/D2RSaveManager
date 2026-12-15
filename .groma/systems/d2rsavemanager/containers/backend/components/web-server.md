---
type: C4 Component
title: Web server
status: stable
groma:
  id: web-server
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-server/src/server.rs
  technology: Rust, crate d2r-server, axum, tower-http
description: Serves the API and the compiled interface
---

Listens on the configured address and port, runs the API router on blocking threads and serves the compiled front-end files with cache headers that keep the entry page fresh after an update.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-server/src/server.rs](../../../../../../backend/crates/d2r-server/src/server.rs) | [backend/crates/d2r-http/src/router.rs](../../../../../../backend/crates/d2r-http/src/router.rs) | Routes API requests | axum |
