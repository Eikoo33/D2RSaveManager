---
type: C4 Component
title: Folder opener port
status: stable
groma:
  id: folder-opener
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/folder_opener.rs
      symbol: open
  technology: Rust, crate d2r-app
description: Port that opens a folder in the file explorer
---

The trait behind the opening of the log folder and of the backup folders. Its adapter, in the assembly of the server, starts Windows Explorer without waiting; the tests use a hand-written fake that records the folders asked.
