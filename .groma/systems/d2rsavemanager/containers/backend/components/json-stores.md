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
  technology: Rust, crate d2r-infra, serde_json
description: Settings, histories and move buffer as JSON files
---

Persist `settings.json` (one key per line, ASCII-escaped, CRLF, a format the installer also reads), the scan and backup histories and the move buffer in the data folder, with versioned JSON documents.
