---
type: C4 Component
title: Data folder JSON stores
status: stable
groma:
  id: json-stores
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-infra/src/json_settings_store.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/json_history_store.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/json_move_buffer_store.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/versioned_json.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/json_favourites_store.rs
  technology: Rust, crate d2r-infra, serde_json
description: Settings, histories, move buffer and favourite lists as JSON files
---

Persist `settings.json` (one key per line, ASCII-escaped, CRLF, a format the installer also reads), the scan and backup histories, the move buffer and the favourite lists (folder `favourites/`, one `<list name>.json` file per list) in the data folder, with versioned JSON documents.
