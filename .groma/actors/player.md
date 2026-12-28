---
type: C4 Actor
title: Player
status: stable
groma:
  id: player
---

A Diablo II: Resurrected player on Windows who keeps many characters and mules. They want to see what every character, mule and shared stash holds, find an item across all saves, move items between saves without opening the game, archive characters they no longer play, and keep backups of their saves.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [Player](player.md "player") | [frontend/src/App.vue](../../frontend/src/App.vue) | Browses and manages saves | Web browser |
| [Player](player.md "player") | [backend/crates/d2r-server/src/tray.rs](../../backend/crates/d2r-server/src/tray.rs) | Opens, rescans, backs up | Windows notification area |
| [Player](player.md "player") | [Diablo II: Resurrected](../externals/diablo-ii-resurrected.md "diablo-ii-resurrected") | Plays characters | Game |
| [Player](player.md "player") | [backend/crates/d2r-overlay/src/shortcut.rs](../../backend/crates/d2r-overlay/src/shortcut.rs) | Opens the overlay | Global shortcut |
