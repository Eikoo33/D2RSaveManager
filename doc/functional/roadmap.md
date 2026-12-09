# Improvement ideas

List of planned changes (drawn up on 2026-12-08). Tick a box when the idea is delivered, and remove it at the next release (it then moves to the version history of the [README](../../README.md)).

## Features

- [ ] **Restore from a backup**: browse a dated backup (`YYYYMMDD`), see its characters and items, restore a character with the safe move of archiving (nothing overwritten, rollback on error).
- [ ] **History of an item or a character** from the database (one record per scan): where this item was yesterday, when an item was gained or lost, evolution of gold over the scans.
- [ ] **Configurable cleanup of the histories** (user's idea, 2026-12-09): purge of the scan and backup histories (`history/scans.json`, `history/backups.json` of the Rust backend, see the [migration plan](../migration/migration-plan.md), § 6) according to settings editable in the interface, for example a retention period or a number of entries per history, instead of today's fixed limits (RG-BD-02 for the scans, `HISTORY` for the backups). Exact settings and default values to be decided with the user.
- [ ] **Compare two states** (two backups or two scans): items that appeared, disappeared or moved (check an exchange between mules).
- [ ] **Bonuses of socketed gems and runes** added to the properties of the parent item (current limit, see [business-rules.md](business-rules.md)).
- [ ] **Required level** taking magic and rare affixes into account (current limit).
- [ ] **Collection tracking** ("Holy Grail"): uniques and sets owned / missing, percentage.
- [ ] **Copying items between characters** (and shared stashes). One or more items are copied from one character to another, in two ways:
  - **directly**, when the source and the destination are both displayed;
  - **through an internal buffer** of the application, optional: it keeps the items while switching character (or copying several in a row), then they are dropped.

  Interface to design (proposal to validate before any development):
  - **dual view**: two characters side by side (source on the left, destination on the right), with their grids (inventory, personal stash, cube, shared stash tabs). An item is dragged and dropped from one grid to the other, as archiving drags a character;
  - **selection**: click on an item, Ctrl / Shift + click for several. **Copy to…** actions (choice of the character and the location) and **Put in the buffer**; also from the Items tab (search result);
  - **buffer**: a collapsible panel, visible on all views, with the number of items and their icons. They are dropped by drag and drop or with **Drop all** into a chosen grid, and emptied one by one or all at once;
  - **drop**: the destination grid shows the free cells and the planned location live (green: there is room, red: there is no room). Automatic placement is offered in the first free spot;
  - **preview before writing**: the list of items, the destination and the files rewritten; one confirms, then a toast gives the result. The action is refused if D2R is running (same rule as archiving, with the same option to force).

  Technical points to plan:
  - **faithful copy**: the raw bytes of each item, with its sockets, its properties and its socketed items. **The copied item is never modified**, unique identifier included: no byte is regenerated or rewritten, only the position (slot, column, row) changes. It must be checked on a test copy (never on the real saves) that the game loads two items with the same identifier. If it refuses them, the user is consulted before touching anything;
  - **free space**: checked on the backend side (inventory size of `DescribedItem`, occupied cells, potions included);
  - **writing**: the modified `.d2s` / `.d2i` is written through a temporary file then renamed, after a safety copy, with rollback on error;
  - **buffer**: it survives a restart (in the database or in a file next to `settings.json`);
  - **first binary writer**: this is the first feature that would modify the content of the saves, whereas archiving only moves files. A writer tested both ways (read, write, identical re-read) is needed, and PIT on this code. With the migration to Rust, this writer will go into the `d2r-save` library, whose writing is already designed (see the [migration plan](../migration/migration-plan.md), § 2 bis).
- [ ] **CSV / JSON export** of the result of an item search.
- [ ] **Languages taken from the game**: as an option, follow D2R's language settings instead of choosing them in the application. The game's text language gives the item language (`itemLanguage`), and the dialogue (voice) language gives the interface language (`language`) ([EF-LANG-01](functional-specification.md#411-languages)). A game language that the application does not offer (today en / fr) gives English (user's decision, 2026-12-08). It remains to find where the game stores these settings.

## Interface

- [ ] **Ergonomics review of the Vue front end**, before the possible step 9 of the migration (Tauri thick client): journeys, readability, consistency of the views, with the `frontend-design` skill (user's idea, 2026-12-08). The findings become ideas to validate one by one before any development.
- [ ] **Horadric Cube in the character layout**: show the content of the cube (3 × 4 grid, each item at its real size and place) in the in-game layout of a character's sheet, next to the inventory and the personal stash (user's idea, 2026-12-09). The cube items are already read and listed (`location: 'cube'`, `x/y` in the 3 × 4 grid); only the layout is missing.
- [ ] Sheet of a played character: the item list drops to ~0 px high in a 900 px window; give it a minimum height.
- [ ] Header: the "D2R Save Manager" title wraps onto two lines when the window is narrow (~1000 px).
- [ ] Icon: simplified variant for 16 / 32 px (browser tab); `.ico` for the Windows setup and the service.

## Quality and technical

- [x] Finish the coverage debt (current state: [testing.md](../development/testing.md)): backend (`D2rSaveManagerApplication`, through the Spring startup test below).
- [ ] Extend PIT mutations to `persistence/`, `SaveLibrary` and `ItemDescriber` (open decision, see [testing.md](../development/testing.md)); add Stryker (mutations) to the front end.
- [x] Spring startup test (beans, Hibernate) to detect breakages when upgrading Java / Spring / Hibernate (departure from the "no Spring in tests" rule, accepted on 2026-12-08: `D2rSaveManagerApplicationTest`).
- [ ] Test `start.cmd` on native Windows (never tested according to the README).

## Documentation

- [x] **Documentation in English**, replacing French (user's decision, 2026-12-09): `README.md`, `CLAUDE.md`, `llm.md`, `doc/` (folders and files renamed, `openapi.yaml` included) and `golden/README.md`.

## Project

- [x] **Project licence**: **Apache-2.0** (user's decision, 2026-12-08). Done:
  - a `LICENSE` file at the root;
  - the licence field in `pom.xml`, `frontend/package.json` and the `Cargo.toml` of the `rust/` workspace;
  - a mention in the README and in the installers;
  - a check of compatibility with the licences already shipped: game data under MIT (`LICENSE-D2ItemToolkit.txt`, `LICENSE-d2s-rs.txt`, kept with the data), dependencies under permissive licences (`cargo deny`: MIT and Apache-2.0, then Unicode-3.0, Zlib and BSD-3-Clause, allowed on 2026-12-09), MinGit (GPLv2) shipped separately in `{app}\git` with its licence.

## Platform (committed)

- [ ] **Native Windows application, a single delivery.** The aim is to rewrite the backend in a language closer to Windows than Java, to ship only a Windows version and to remove the Linux part: `installer/linux/`, the Podman image, Quadlet and `doc/installation/linux-podman.md`. Decision taken on 2026-12-08: **Rust**, then a Tauri thick client as an option (§ 7 of the plan). Detailed plan: [migration-plan.md](../migration/migration-plan.md). The Linux part is already removed on the `migration-langage` branch (2026-12-08).
  Progress of the migration to Rust (`migration-langage` branch):
  - [x] step 0: reference frozen in Java (golden files, OpenAPI contract, requirements → tests mapping);
  - [x] step 1: Cargo skeleton and gates (`cargo xtask verify`), Windows CI;
  - [x] step 2: `d2r-save` reading library, game tables;
  - [x] step 3: item description;
  - [x] step 4: library and search;
  - [x] step 5: writes and system;
  - [x] step 6: HTTP API;
  - [x] step 7: running in parallel;
    - [ ] `cargo xtask compare`: normalise the next scan time (`nextScanAt`, which depends on each server's start) and the backup folder (`dir`, `targetDir`, one per server), so that only real differences remain in its report;
  - [ ] step 8: switch-over and Windows delivery;
  - [ ] step 9 (optional): Tauri thick client.
  - **Chosen language**: **Rust + Tauri** (a single lightweight executable, without embedded Java; the Vue front end is kept in a native WebView2 window). C# / .NET was ruled out (Vue interface to redo or kept in a WebView2).
  - **Thick client and notification area**, interface to design (the notification-area icon and its menu come earlier, at step 8 of the migration, without Tauri: user decision, 2026-12-09):
    - a native window instead of the browser;
    - a notification-area icon with a menu: open the application, back up now, rescan, status (game running, last backup), quit;
    - Windows notifications (backup done or failed, game detected);
    - a launch at session start instead of the Windows service (the user's account has its SSH keys and its "Saved Games" folder, which avoids the limits of the system account);
    - a single active instance.
  - **Points evaluated before the decision**, all settled in the plan (§ 6 and § 7):
    - functional coverage: the [functional specification](functional-specification.md) serves as a checklist, each `EF-` / `RG-` / `ENF-` requirement having to be carried over or explicitly dropped;
    - the cost of the rewrite: `.d2s` / `.d2i` parsers and Huffman, item description, game data, database, backup and git;
    - the reuse of tests and gates: 100% coverage and mutations (for example `cargo-mutants` for Rust, Stryker.NET for C#);
    - the migration of the settings (`settings.json`), the H2 database and the cache;
    - the fate of the REST API, kept or replaced by internal calls;
    - the signing of the executable;
    - the end of use under WSL / Linux.
