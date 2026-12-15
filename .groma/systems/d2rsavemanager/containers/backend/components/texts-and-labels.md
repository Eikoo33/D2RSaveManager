---
type: C4 Component
title: Backend texts and labels
status: stable
groma:
  id: texts-and-labels
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-core/src/translations.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/scan_labels.rs
    - scanner: rust
      file: backend/crates/d2r-core/src/text.rs
      symbol: utf16_len
    - scanner: rust
      file: backend/crates/d2r-core/src/save_files.rs
  technology: Rust, crate d2r-core, embedded JSON
description: Translated texts, location labels and name rules
---

Holds every text the backend writes for the user, one embedded JSON file per language (`translations/en.json`, `fr.json`), looked up by key; the labels of item locations and equipment slots; UTF-16 text lengths; and the name rules of saves and archive folders (Windows folder names).
