---
type: C4 System
title: D2R Save Manager
status: stable
groma:
  id: d2rsavemanager
description: 'Local save manager for Diablo II: Resurrected on Windows'
---

Reads the `.d2s` character saves and `.d2i` shared stashes of Diablo II: Resurrected in binary, describes every item as the game does, and lets the player browse characters, mules and stashes, search items across every save, move items between saves, archive characters into folders, export the inventory, and back the saves up (folder copy, optional git commit and push). It runs entirely on the player's machine: a Rust backend serving a REST API and the compiled Vue interface on `127.0.0.1:8080`, no database (settings and histories are JSON files in a data folder). The real saves are only written by the item move and the archiving.
