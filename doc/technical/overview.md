# Overview

[← Index](../../llm.md)

The [functional specification](../functional/functional-specification.md) details what the application does, from the user's point of view.

> Local save manager for **Diablo II: Resurrected**, on Windows.
>
> - A Rust backend reads the game files, `.d2s` (characters) and `.d2i` (shared stashes).
> - It describes each item as the game does, in English or French, and indexes it for search.
> - It also puts characters away in archive folders, invisible to the game.
> - It moves items between saves, grafting their bytes unchanged.
> - It backs up the saves.
> - The backend serves a Vue web application. It shows the characters, their statistics, their items and their layout, and the shared stashes. It lets you search for items and move them.

| Element | Value |
|---|---|
| Backend | Rust, Cargo workspace `backend/`, hexagonal architecture (see [architecture.md](architecture.md)) |
| Rust toolchain | stable toolchain pinned in `backend/rust-toolchain.toml`, edition 2024, `unsafe_code` forbidden except in one module of `d2r-overlay` |
| HTTP | axum and tokio |
| Platform | Windows only (target `x86_64-pc-windows-msvc`) |
| Front | Vue 3.5 (Composition API, `<script setup>`), TypeScript, Vite 8. A single runtime dependency: `vue` |
| Listening | backend on `127.0.0.1:8080` only. It serves the API and, when configured, the compiled front end. In development, the Vite server on `:5173` relays `/api` to the backend |
| Storage | no database (see [storage.md](storage.md)). Settings in `settings.json`, scan and backup histories in `history/*.json`, logs in `logs/` of the data folder. Parsed saves are cached in memory only |
| Game data | D2R `.txt` tables and `.json` strings in `backend/crates/d2r-save/donnees/` and `backend/crates/d2r-core/donnees/`, embedded in the executable |
| Formats read | `.d2s` v97 to v105 (D2R 1.0 to Reign of the Warlock), `.d2i` (shared stash, normal tabs, the modern materials tab and the Chronicle tab) |
| Language of the code | English in `backend/` and `frontend/` (identifiers, comments, test names, rustdoc, log messages) |
| Language of the documentation | English |
| Interface languages | English and French (en / fr) |
| Application languages | two independent settings: [`language`](configuration.md#language) (interface, `en` by default) and `itemLanguage` (item text, `en` by default) |
| Executables | `d2r-server.exe` (console), `d2r-save-manager.exe` (no console, launch at logon) and `d2r-overlay.exe` (the overlay above the game, started by the application); see [windows-installer.md](../installation/windows-installer.md) |

Flow:

```
Browser ──/api──▶ d2r-server (axum) ──▶ d2r-http router ──▶ Application facade (d2r-app AppFacade)      
                                                              ├─▶ SaveLibrary: in-memory snapshot, search (d2r-app)
                                                              ├─▶ ArchiveService: file moves (d2r-app → FsSaveStore)
                                                              └─▶ AppSettings: settings.json (d2r-app → JsonSettingsStore)
timers ─▶ ScanScheduler ─▶ RecordedScans ─▶ SaveLibrary.refresh ─▶ d2r-save (read_d2s / read_d2i) ─▶ d2r-core (describe) ─▶ snapshot + index
                                         └─▶ ScanHistory ─▶ history/scans.json (before the call returns)
timers ─▶ BackupScheduler ─▶ RecordedBackups ─▶ BackupService ─▶ <backup folder>/YYYYMMDD-<mode> (new or modified files) ─▶ GitSync ─▶ history/backups.json
notification-area icon ─▶ the same facade (open, back up, rescan, status, quit), and the overlay (start, stop, settings)
```

| Component of the flow | What it does |
|---|---|
| `d2r-server` | the executable: HTTP server (axum), timers, notification-area icon |
| `d2r-http` router | the `/api` routes |
| `AppFacade` | the application facade of `d2r-app`: every request goes through it |
| `SaveLibrary` | the in-memory snapshot of the last scan, and the search |
| `ArchiveService` | the archiving of characters: file moves, through `FsSaveStore` |
| `AppSettings` | the settings, stored in `settings.json` through `JsonSettingsStore` |
| `ScanScheduler`, `BackupScheduler` | decide when a scan or a backup runs |
| `RecordedScans`, `RecordedBackups` | run a scan or a backup, then record it in its history before the call returns |
| `BackupService` | copies the new or modified files of each game mode into `<backup folder>/YYYYMMDD-<mode>` |
| `GitSync` | with the git option, commits and pushes the saves folder after a backup, when it is in a git repository |
| `ScanHistory` | writes `history/scans.json` |

The detail of each: [architecture.md](architecture.md).
