---
type: C4 Container
title: Overlay program
status: stable
groma:
  id: d2r-overlay
  parent: d2rsavemanager
  technology: Rust, tao, wry (WebView2)
description: The windows of the overlay above the game, and its global shortcut
---

The executable `d2r-overlay.exe` (crate d2r-overlay). The backend starts and stops it. It opens borderless windows above the game, each showing the overlay page in a WebView2, and it registers the global shortcut. Its rules are computed without any window; the real windows only apply them.
