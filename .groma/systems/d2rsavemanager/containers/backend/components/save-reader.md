---
type: C4 Component
title: Save file reader
status: stable
groma:
  id: save-reader
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-save/src/character.rs
    - scanner: rust
      file: backend/crates/d2r-save/src/lib.rs
    - scanner: rust
      file: backend/crates/d2r-save/src/bit_reader.rs
    - scanner: rust
      file: backend/crates/d2r-save/src/huffman.rs
    - scanner: rust
      file: backend/crates/d2r-save/src/codec_tables.rs
    - scanner: rust
      file: backend/crates/d2r-save/src/txt_table.rs
    - scanner: rust
      file: backend/crates/d2r-save/src/item.rs
    - scanner: rust
      file: backend/crates/d2r-save/src/stash.rs
    - scanner: rust
      file: backend/crates/d2r-save/src/error.rs
      symbol: fmt
    - scanner: rust
      file: backend/crates/d2r-save/src/chronicle.rs
      symbol: read_chronicle
  technology: Rust, crate d2r-save
description: Parses .d2s characters and .d2i shared stashes into a model
---

Bytes in, model out, without any file access: a bit reader, the Huffman coding of item codes and the embedded coding tables read the character saves of versions 97 to 105 (header, statistics, quests and waypoints, items of the character, of its mercenary, corpse and golem) and the shared stashes (normal tabs, the Reign of the Warlock materials tab and its Chronicle, the record the game keeps of the uniques, set items and runewords found, with their date and what dropped them). Each item keeps the byte range it occupies and its identifier, which the item move relies on. A save it cannot read gives a typed ReadError, never wrong values.
