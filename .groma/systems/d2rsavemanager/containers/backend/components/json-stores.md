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
    - scanner: rust
      file: backend/crates/d2r-infra/src/json_collection_store.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/data_folder.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/json_file.rs
    - scanner: rust
      file: backend/crates/d2r-infra/src/json_collection_store/dated.rs
  technology: Rust, crate d2r-infra, serde_json
description: Settings, histories, move buffer, favourite lists and collections as JSON files
---

Persist settings.json (one key per line, ASCII-escaped, CRLF, a format the installer also reads), the scan and backup histories, the move buffer, the favourite lists (folder favourites/, one <list name>.json file per list) and the collections (folder collection/, one file per game mode) in the data folder, with versioned JSON documents.
