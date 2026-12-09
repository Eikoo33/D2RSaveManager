# Overview

[← Index](../../llm.md)

The detail of what the application does, from the user's point of view, is in the [functional specification](../functional/functional-specification.md).

> Local save manager for **Diablo II: Resurrected**. A Java backend reads the game files, `.d2s` (characters) and `.d2i` (shared stashes), describes each item as the game does, in English or French, and indexes it for search. It also puts characters away in archive folders, invisible to the game. A Vue web application shows the characters, their items and their layout, the shared stashes, and lets you search for items.

| Element | Value |
|---|---|
| Backend | Java 27, Spring Boot 4.1 (Web MVC, Jackson 3, Data JPA), H2 2.4 file; Maven + `mvnw` wrapper |
| Front | Vue 3.5 (Composition API, `<script setup>`), TypeScript, Vite 8; a single runtime dependency: `vue` |
| Listening | backend on `127.0.0.1:8080` only; front on `:5173`, with `/api` and `/h2-console` relayed by the Vite proxy |
| Game data | D2R `.txt` tables and `.json` strings in `backend/src/main/resources/gamedata/` |
| Formats read | `.d2s` v97 to v105 (D2R 1.0 to Reign of the Warlock), `.d2i` (shared stash, normal tabs and the modern materials tab) |
| Language of the code | identifiers in English; comments in French in `backend/` and `frontend/`, in English elsewhere (the Rust in `rust/` is entirely in English); documentation in English, interface in English and French (en / fr) |
| Application languages | two independent settings: `language` (interface, `fr` by default) and `itemLanguage` (item text, `en` by default) |
| Launch | `./start.sh` (Linux/WSL) or `start.cmd` (Windows) |

Flow:

```
Browser ──/api──▶ Vite proxy ──▶ ApiController ──▶ SaveLibrary (in-memory snapshot)
                                                   ├─▶ ArchiveService (file moves)
                                                   └─▶ AppSettings (settings.json)
ScanScheduler ─▶ SaveLibrary.scan ─▶ D2sParser / D2iParser ─▶ ItemParser ─▶ ItemDescriber ─▶ index
                                   └─▶ ScanStore ─▶ JDBC database (history + last scan)
BackupScheduler ─▶ BackupService ─▶ <backup folder>/YYYYMMDD (new or modified files) ─▶ backup_run
```
