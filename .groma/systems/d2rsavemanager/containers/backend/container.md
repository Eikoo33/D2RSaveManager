---
type: C4 Container
title: Backend server
status: stable
groma:
  id: backend
  parent: d2rsavemanager
  technology: Rust (edition 2024), axum, tokio
description: Rust process that reads the saves and serves the REST API and the interface
---

One Windows process, built from a Cargo workspace in hexagonal layers: the domain (save format, game rules) has no input / output, the application layer holds the use cases and the ports (traits) they use, and the adapters connect it to HTTP, timers, the notification-area icon (inbound) and to the disk, git, the game process and the clock (outbound). Two executables share it: `d2r-server.exe` (console) and `d2r-save-manager.exe` (no console, launched at logon, with a notification-area icon). It listens on `127.0.0.1:8080` by default, serves `/api/*` and the compiled front end, and keeps an immutable in-memory snapshot of the saves, refreshed by scans. Its data folder (`%USERPROFILE%\.d2r-save-manager`) holds `settings.json`, the scan and backup histories, the move buffer, the favourite lists, the log file and the single-instance lock.
