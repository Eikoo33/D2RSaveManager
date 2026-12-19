---
type: C4 Component
title: Backup folders in the Explorer
status: stable
groma:
  id: explorer
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/explorer.rs
      symbol: open_in_explorer
  technology: Rust, crate d2r-app
description: Opens the backup folder or a dated backup in Windows Explorer
---

Called by the application facade for the two opening routes of the API. It receives the folder already checked (the backup folder of the settings when it exists, or a dated backup listed for the game mode shown), hands it to the folder opener port and logs the opening; a refusal is logged and returned without opening nor creating anything.
