---
type: Groma Project
title: D2R Save Manager
groma:
  profile: architecture
description: 'Local save manager for Diablo II: Resurrected'
---

Architecture of D2R Save Manager: a Rust backend (hexagonal crates: save format, game rules, use cases, adapters) and a Vue interface it serves, used locally by a Diablo II: Resurrected player to browse, search, move, archive and back up their saves. Tests and development tooling (xtask, d2r-replay, test fakes, Vitest tests, build scripts) are excluded from the map; see doc/technical/architecture.md for the detailed module tree.
