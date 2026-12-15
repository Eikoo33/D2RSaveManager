---
type: C4 Component
title: Game process probe
status: stable
groma:
  id: game-probe
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-infra/src/game_probe.rs
  technology: Rust, crate d2r-infra, sysinfo
description: Detects the D2R process
---

Implements `GameProbe` by looking for the Diablo II: Resurrected process in the process list.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-infra/src/game_probe.rs](../../../../../../backend/crates/d2r-infra/src/game_probe.rs) | [Diablo II: Resurrected](../../../../../externals/diablo-ii-resurrected.md "diablo-ii-resurrected") | Detects the game process | sysinfo |
