---
type: C4 Component
title: Save store ports
status: stable
groma:
  id: save-store-ports
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/save_store.rs
      symbol: reason
  technology: Rust, crate d2r-app
description: Ports through which use cases read and write save files
---

`SaveStore`, `SaveWriter` and `SaveRewriter`: listing, reading, moving, copying, writing and replacing files of the saves folder. The scan, the archiving and the item move use them; the file-system adapters implement them.
