---
type: C4 Component
title: Test type tag
status: stable
groma:
  id: test-type-tag
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-test-tag/src/lib.rs
      symbol: tag
  technology: Rust procedural macro
description: Attribute that gives each Rust test its type. Used by the tests only, never by the application.
---

The attribute `tag` goes above each Rust test: `#[tag(unit)]`. It adds the type at the end of the compiled name of the test (`<name>__unit`), so that `cargo test __unit` runs the tests of one type. It accepts any word: the `tags` step of `cargo xtask verify` checks that each test has exactly one known type.
