# D2R Save Manager

> Local save manager for **Diablo II: Resurrected**, on Windows. It comprises a Rust backend (`backend/`) and a Vue 3 / TypeScript front end (`frontend/`). The backend reads the `.d2s` saves and the `.d2i` shared stashes, describes items as the game does (en or fr), indexes them for search, archives characters in folders invisible to the game and backs up the saves. The Java backend (then in `backend/`): removed on 2026-12-10, after the exhaustive comparison gave identical answers; still available on the `legacy` branch.

This file is the index of the technical documentation, to be read first by an LLM. Each link leads to a document in the [doc/](doc/) folder, devoted to a single subject and filed in a subfolder by nature: functional, technical, development, installation, procedures, versions.

## Documentation

### Functional ([doc/functional/](doc/functional/))

What the application does and what it will do.

- [Functional specification](doc/functional/functional-specification.md): what the application does from the user's point of view, as numbered requirements (`EF-…`, `RG-…`, `ENF-…`): scan, characters and their statistics, mules, stashes, items and their requirements, search, archiving, backups and git, settings, languages, scan history, inventory export, item move, limits.
- [User guide](doc/functional/user-guide.md): with screenshots (`doc/functional/images/user-guide/`): the interface at a glance, what the application does, installation, getting started, usage (search syntax, export, item move, archiving, backups and git, scans), settings, data folder and variables, troubleshooting, known limitations; summarised by the README.
- [Restore from a backup, archived working file](doc/functional/roadmap/archive/restore-backup.md): Backups tab in two sub-tabs (Settings first, Restore), dated backups and their characters, read-only sheet, restore of a character with the current one set aside in `backup/YYYYMMDD/<Name>-HHMMSS`, `backup` folder hidden and excluded from the copies and git, routes `/api/backup/copies`; merged into `main` (96ef00b).
- [Mercenary tab laid out like the Character tab, archived working file](doc/functional/roadmap/archive/mercenary-stats-layout.md): Statistics next to the doll, Resistances and Others on a second row, Auras below, stacked `StatsPanel` mode removed; merged into `main` (a1c7d2b).
- [Auras of the mercenary's items, archived working file](doc/functional/roadmap/archive/mercenary-auras.md): Auras panel of the Mercenary tab (auras of its items, levels of a same aura added up, item links, aura detail in the right column), `MercenaryInfo.auras`; merged into `main` (42c64bd).
- [Skill trees, archived working file](doc/functional/roadmap/archive/skill-trees.md): Skills tab of a character (three trees as in the game, levels raised by items in blue, composition by source, summary and detail in the right column, clickable item sources, grey arrows towards inactive skills, skills from items outside the class), skills section of the save, open in-game checks; merged into `main` (fd20140).
- [Quests and waypoints, archived working file](doc/functional/roadmap/archive/quests.md): Quests and Waypoints tab of a character (state, rewards to collect, waypoints, quest icons, summary and legend), save format of the quests and waypoints, open in-game checks; merged into `main` (419daf9).
- [Folder icon in the archive badges, archived working file](doc/functional/roadmap/archive/archive-folder-icon.md): a folder pictogram before the name of an archive folder in its badges; merged into `main` (921057a).
- [Unusable items, archived working file](doc/functional/roadmap/archive/unusable-items.md): an equipped item the wearer cannot use (level, class, strength, dexterity) gives no stats and is drawn on a red background, as in the game; in-game checks of Eikar and Ilda.
- [Checkboxes shown on hover, archived working file](doc/functional/roadmap/archive/checkboxes-on-hover.md): checkboxes of the character cards and item rows hidden at rest, shown on hover or focus or while something is ticked, Ctrl+click; merged into `main` (8625f15).
- [Character sheet in tabs, archived working file](doc/functional/roadmap/archive/character-sheet-tabs.md): Overview, Character, Mercenary and Items tabs on the character sheet, the item card column unchanged, experience of the character; merged into `main` (135f8aa).
- [Mercenary information, archived working file](doc/functional/roadmap/archive/mercenary-info.md): name, type, alive or dead, experience of the mercenary, sheet grouped by wearer (delivered on 2026-12-14).
- [Update of the Windows installer, archived working file](doc/functional/roadmap/archive/update-installer.md): installation folder page always shown, MinGit no longer embedded, information page on Git, uninstallation of a previous installation in another folder; merged into `main` (cb10652).
- [User guide, archived working file](doc/functional/roadmap/archive/user-guide.md): the complete user guide with screenshots, its PDF and the "?" button of the header; merged into `main` (8dc15ac).
- [Business rules](doc/functional/business-rules.md): lossless archiving, folders, hidden potions, mules, saves backup and git, two languages, settings priority, known limits, item move (invariants, refusals and their API codes), required level, strength, dexterity and class, statistics of a wearer; game rules about items with their source (game tables and columns, save format, outside sources).
- [Improvement ideas](doc/functional/roadmap.md): planned features, interface and quality work, long-term ideas (Tauri desktop client) (roadmap, checkboxes).
- [About, archived working file](doc/functional/roadmap/archive/about.md): version of the application in the status, ⓘ button of the header and About window; merged into `main` (557f763).
- [Moving items between save files, archived working file](doc/functional/roadmap/archive/item-move.md): graft of the bytes of an item, increments, the user's decisions (2026-12-11 to 2026-12-13); merged into `main` (896d339).
- [Potion images, archived working file](doc/functional/roadmap/archive/potion-images.md): potions of the inventory, personal stash and cube drawn with their image, selectable and movable; missing potion images mapped to existing ones; merged into `main` (439e786).
- [Dead code pass, archived working file](doc/functional/roadmap/archive/dead-code.md): candidates, the user's decisions (2026-12-12), rule of approval before any removal; merged into `main`.
- [Interface fixes, archived working file](doc/functional/roadmap/archive/ui-fixes.md): fixes found by the design guide (sticky card, stash sheet, narrow window, dead code), U5 (short window) left for later, then covered by S18 of the character statistics; merged into `main`.
- [Character statistics and item requirements, archived working file](doc/functional/roadmap/archive/character-stats.md): statistics of the character and its mercenary (base, with items, detail by source), strength, dexterity and class requirements of an item, scroll of every screen in a small window (S18, which covers U5 of the interface fixes); merged into `main` with the item move (896d339).
- [Inventory export, archived working file](doc/functional/roadmap/archive/inventory-export.md): `doc/functional/roadmap/archive/` holds the working files of the delivered features, no longer maintained.

### Technical ([doc/technical/](doc/technical/))

How the application is built.

- [Overview](doc/technical/overview.md): technologies, ports, storage, formats read, general flow.
- [Architecture](doc/technical/architecture.md): hexagonal architecture (diagram, table of the crates and their dependencies, architecture rules, translation files of the backend texts), crates and modules of `backend/`, front-end tree, scan cycle (cache, snapshot, revision, triggers), saves backup, HTTP.
- [Data model](doc/technical/data-model.md): JSON DTOs (`DescribedItem`, `ItemRecord`, `CharacterDetail`, `ItemPage`…), values of `location`, meaning of `x`/`y`, equipment slots.
- [REST API](doc/technical/api.md): `/api/*` routes (including saves backup `/api/backup`), parameters, error formats, search syntax.
- [OpenAPI contract](doc/technical/openapi.yaml): OpenAPI 3.1 contract of the API (routes, parameters, DTO schemas, error codes), checked against the API golden files; copied into `backend/testdata/openapi.yaml`, identical.
- [Front end](doc/technical/frontend.md): Vue views and components, character sheet (layout, free space of mules), navigation, i18n.
- [Interface design](doc/technical/ui-design.md): visual and interaction design of the web interface: palette and meaning of each colour, typography, outlines and marks of the items, buttons, badges, screen layout, images, dialogs and messages, interaction patterns, accessibility.
- [Storage](doc/technical/storage.md): no database; data folder, history files `history/scans.json` and `history/backups.json`, logs, what is not stored.
- [Configuration](doc/technical/configuration.md): properties (arguments, environment variables, defaults), `settings.json`, logs, single instance, notification-area icon.
- [Refactoring backlog](doc/technical/refactoring-backlog.md): refactorings of the Rust code identified after step 9, kept out of the roadmap. The architecture batches are done since 2026-12-11 (`Shared<T>` removed, uniform locks, application facade and inbound ports in `d2r-app`, histories without a channel); what is left (duplicated game tables, raw item model, typed strings, error types, minor points) is in its implementation plan, with the order, the decisions of the user and the progress table.

### Development ([doc/development/](doc/development/))

Build, run and test.

- [Development](doc/development/development.md): Rust on Windows through `cargo.exe` from WSL, commands, running on a copy of the saves, screenshots of the user guide, `cargo xtask measure` / `compare`, CI and release.
- [Test strategy](doc/development/testing.md): TDD, coverage gates (`cargo llvm-cov`, Vitest) and mutation gates (`cargo-mutants`), `cargo xtask verify`, gap ledgers (empty), test conventions, orchestrated agents (Opus developers, Haiku 5.5 runners).
- [Release procedure](doc/development/release.md): versions and tags, the `release.sh` script (mechanical steps), documentation, version bump, full check by the runners, commit / tag / push, following `release.yml`, what to do if it fails, after the release.

### Installation ([doc/installation/](doc/installation/))

Windows delivery (the Linux delivery has been removed).

- [Windows delivery](doc/installation/windows-installer.md): the two executables, launch at logon, single instance and clean stop, notification-area icon, git under the user's account, installer of the Rust binary (published since 1.0).

### Procedures ([doc/procedures/](doc/procedures/))

Manual procedures, one file each, followed by hand (user decision, 2026-12-15).

- [Updating the game data after a D2R patch](doc/procedures/game-data-update.md): sources of the embedded game tables and how to refresh them, what a new item, stat or save format does today (read error, base name, missing line), steps of the update.

### Versions ([doc/versions/](doc/versions/))

What changed from one version to the next.

- [Version history](doc/versions/version-history.md): all the tagged versions, from the most recent to the oldest, with a summary of their commits (the README keeps only the last three).
- [Release notes](doc/versions/release-notes/): one file per version, named after its tag (`X.Y.md`): the new features and the bug fixes, published as the note of the GitHub release.

## Other documents

- [README.md](README.md): summary of the project for humans, sources and licences, last three versions (their release notes).
- [CLAUDE.md](CLAUDE.md): working instructions for Claude Code (mandatory rules, conventions, pitfalls).
- [backend/testdata/golden/README.md](backend/testdata/golden/README.md): the reference outputs (golden files) read by the Rust tests, their format, normalisations and update mode (`D2R_GOLDEN_UPDATE=1`).
