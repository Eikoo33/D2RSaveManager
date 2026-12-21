---
type: C4 Component
title: Save files and folders
status: stable
groma:
  id: save-files
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/save_files.rs
  technology: Rust, crate d2r-app
description: Finds the files of a character and the archive folders
---

Functions over the `SaveStore` port: the files that belong to one character, whether a folder is an archive folder, and the resolution of a folder name typed by the player inside the saves folder. The scan, the archiving, the item move and the backup use them.
