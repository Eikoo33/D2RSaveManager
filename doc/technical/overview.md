# Overview

[← Index](../../llm.md)

The detail of what the application does, from the user's point of view, is in the [functional specification](../functional/functional-specification.md).

> Local save manager for **Diablo II: Resurrected**, on Windows. A Rust backend reads the game files, `.d2s` (characters) and `.d2i` (shared stashes), describes each item as the game does, in English or French, and indexes it for search. It also puts characters away in archive folders, invisible to the game, moves items between saves (grafting their bytes unchanged) and backs up the saves. A Vue web application, served by the backend, shows the characters, their statistics, their items and their layout, the shared stashes, lets you search for items and move them.

| Element | Value |
|---|---|
| Backend | Rust (stable toolchain pinned in `backend/rust-toolchain.toml`, edition 2024, `unsafe_code` forbidden), Cargo workspace `backend/`, hexagonal architecture (see [architecture.md](architecture.md)); HTTP with axum and tokio; Windows only (target `x86_64-pc-windows-msvc`) |
| Front | Vue 3.5 (Composition API, `<script setup>`), TypeScript, Vite 8; a single runtime dependency: `vue` |
| Listening | backend on `127.0.0.1:8080` only, serving the API and, when configured, the compiled front end; in development, the Vite server on `:5173` relays `/api` to the backend |
| Storage | no database: settings in `settings.json`, scan and backup histories in `history/*.json`, logs in `logs/` of the data folder (see [storage.md](storage.md)); parsed saves cached in memory only |
| Game data | D2R `.txt` tables and `.json` strings in `backend/crates/d2r-save/donnees/` and `backend/crates/d2r-core/donnees/`, embedded in the executable |
| Formats read | `.d2s` v97 to v105 (D2R 1.0 to Reign of the Warlock), `.d2i` (shared stash, normal tabs and the modern materials tab) |
| Language of the code | English in `backend/` (identifiers, comments, rustdoc, log messages); the front end (`frontend/`) keeps French comments for now; documentation in English, interface in English and French (en / fr) |
| Application languages | two independent settings: `language` (interface, `en` by default) and `itemLanguage` (item text, `en` by default) |
| Executables | `d2r-server.exe` (console) and `d2r-save-manager.exe` (no console, launch at logon); see [windows-installer.md](../installation/windows-installer.md) |

Flow:

```
Browser ──/api──▶ d2r-server (axum) ──▶ d2r-http router ──▶ Application facade (d2r-app AppFacade)      
                                                              ├─▶ SaveLibrary: in-memory snapshot, search (d2r-app)
                                                              ├─▶ ArchiveService: file moves (d2r-app → FsSaveStore)
                                                              └─▶ AppSettings: settings.json (d2r-app → JsonSettingsStore)
timers ─▶ ScanScheduler ─▶ RecordedScans ─▶ SaveLibrary.refresh ─▶ d2r-save (read_d2s / read_d2i) ─▶ d2r-core (describe) ─▶ snapshot + index
                                         └─▶ ScanHistory ─▶ history/scans.json (before the call returns)
timers ─▶ BackupScheduler ─▶ RecordedBackups ─▶ BackupService ─▶ <backup folder>/YYYYMMDD (new or modified files) ─▶ GitSync ─▶ history/backups.json
notification-area icon ─▶ the same facade (open, back up, rescan, status, quit)
```
