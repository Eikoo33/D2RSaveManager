---
type: C4 System
title: 'Diablo II: Resurrected'
status: stable
groma:
  id: diablo-ii-resurrected
  technology: Game (Windows process), .d2s / .d2i files
---

The game. It owns the saves folder (`%USERPROFILE%\Saved Games\Diablo II Resurrected`): one `.d2s` file per character and the `.d2i` shared stashes, which the backend reads and, for the item move and the archiving, rewrites or moves while the game is not running. Its running process is detected to refuse writes, scan more often and trigger the game backups.
