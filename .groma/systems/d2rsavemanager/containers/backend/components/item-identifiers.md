---
type: C4 Component
title: Item identifiers
status: stable
groma:
  id: item-identifiers
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/item_key.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/item_id.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/numbered_items.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/item_keys.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/item_identity.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/scan/item_identities.rs
  technology: Rust
description: The key that names an item in the API, and the identity that tells an old item from a new one
---
