---
type: C4 Component
title: Game detection
status: stable
groma:
  id: game-detection
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/game_process.rs
  technology: Rust, crate d2r-app
description: 'Tells whether Diablo II: Resurrected is running'
---

Asks the `GameProbe` port whether the game process runs and reuses the answer for a few seconds. Writes (move, archive) are refused while it runs; the live scan and the game backups depend on it.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/backup/game_process.rs](../../../../../../backend/crates/d2r-app/src/backup/game_process.rs) | [backend/crates/d2r-infra/src/game_probe.rs](../../../../../../backend/crates/d2r-infra/src/game_probe.rs) | Probes the process | GameProbe port |
| [backend/crates/d2r-app/src/game_process.rs](../../../../../../backend/crates/d2r-app/src/game_process.rs) | [backend/crates/d2r-infra/src/game_probe.rs](../../../../../../backend/crates/d2r-infra/src/game_probe.rs) | Probes the process | GameProbe port |
