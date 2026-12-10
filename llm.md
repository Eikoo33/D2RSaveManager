# D2R Save Manager

> Local save manager for **Diablo II: Resurrected**, on Windows. It comprises a Rust backend (`backend/`) and a Vue 3 / TypeScript front end (`frontend/`). The backend reads the `.d2s` saves and the `.d2i` shared stashes, describes items as the game does (en or fr), indexes them for search, archives characters in folders invisible to the game and backs up the saves. The Java backend (then in `backend/`): removed on 2026-12-10, after the exhaustive comparison gave identical answers; still available on the `legacy` branch.

This file is the index of the technical documentation, to be read first by an LLM. Each link leads to a document in the [doc/](doc/) folder, devoted to a single subject and filed in a subfolder by nature: functional, technical, development, installation, migration, versions.

## Documentation

### Functional ([doc/functional/](doc/functional/))

What the application does and what it will do.

- [Functional specification](doc/functional/functional-specification.md): what the application does from the user's point of view, as numbered requirements (`EF-…`, `RG-…`, `ENF-…`): scan, characters, mules, stashes, items, search, archiving, backups and git, settings, languages, scan history, limits.
- [Business rules](doc/functional/business-rules.md): lossless archiving, folders, hidden potions, mules, saves backup and git, two languages, settings priority, known limits.
- [Improvement ideas](doc/functional/roadmap.md): planned features, interface and quality work, migration progress, long-term ideas (Tauri desktop client) (roadmap, checkboxes).

### Technical ([doc/technical/](doc/technical/))

How the application is built.

- [Overview](doc/technical/overview.md): technologies, ports, storage, formats read, general flow.
- [Architecture](doc/technical/architecture.md): hexagonal architecture (diagram, table of the crates and their dependencies, architecture rules, translation files of the backend texts), crates and modules of `backend/`, front-end tree, scan cycle (cache, snapshot, revision, triggers), saves backup, HTTP.
- [Data model](doc/technical/data-model.md): JSON DTOs (`DescribedItem`, `ItemRecord`, `CharacterDetail`, `ItemPage`…), values of `location`, meaning of `x`/`y`, equipment slots.
- [REST API](doc/technical/api.md): `/api/*` routes (including saves backup `/api/backup`), parameters, error formats, search syntax.
- [OpenAPI contract](doc/technical/openapi.yaml): OpenAPI 3.1 contract of the API (routes, parameters, DTO schemas, error codes), checked against the API golden files; copied into `backend/testdata/openapi.yaml`, identical.
- [Front end](doc/technical/frontend.md): Vue views and components, character sheet (layout, free space of mules), navigation, i18n.
- [Storage](doc/technical/storage.md): no database; data folder, history files `history/scans.json` and `history/backups.json`, logs, what is not stored.
- [Configuration](doc/technical/configuration.md): properties (arguments, environment variables, defaults), `settings.json`, logs, single instance, notification-area icon.
- [Refactoring backlog](doc/technical/refactoring-backlog.md): refactorings of the Rust code identified after step 9, not started and kept out of the roadmap (duplicated game tables, `Shared<T>`, history channel, raw item model, typed strings, locks, error types, minor points), and their implementation plan (8 batches, 34 increments, order, open decisions).

### Development ([doc/development/](doc/development/))

Build, run and test.

- [Development](doc/development/development.md): Rust on Windows through `cargo.exe` from WSL, commands, running on a copy of the saves, `cargo xtask measure` / `compare`, CI and release.
- [Test strategy](doc/development/testing.md): TDD, coverage gates (`cargo llvm-cov`, Vitest) and mutation gates (`cargo-mutants`), `cargo xtask verify`, gap ledgers (empty), test conventions, orchestrated agents (Opus developers, Haiku 5.5 runners).

### Installation ([doc/installation/](doc/installation/))

Windows delivery (the Linux delivery has been removed).

- [Windows delivery](doc/installation/windows-installer.md): the two executables, launch at logon, single instance and clean stop, notification-area icon, git under the user's account, installer of the Rust binary (delivered; first release after the merge into `main`).

### Migration ([doc/migration/](doc/migration/))

Evolution of the platform.

- [Migration plan](doc/migration/migration-plan.md): history and decisions of the migration from the former backend to Rust (hexagonal architecture, no database, `d2r-save` saves library with writing designed), steps 0 to 9 (golden files and contract tests, reading, description, search, writes, HTTP API, parallel running, switch-over and Windows delivery, then the Rust refactoring).
- [Requirements → tests mapping](doc/migration/requirements-tests-mapping.md): for each `EF-` / `RG-` / `ENF-` requirement of the specification, the Rust and front-end tests that verify it and the golden files that freeze it; requirements without tests and summary.

### Versions ([doc/versions/](doc/versions/))

What changed from one version to the next.

- [Version history](doc/versions/version-history.md): all the tagged versions, from the most recent to the oldest, with a summary of their commits (the README keeps only the last three).

## Other documents

- [README.md](README.md): presentation and user guide for humans, last three versions.
- [CLAUDE.md](CLAUDE.md): working instructions for Claude Code (mandatory rules, conventions, pitfalls).
- [backend/testdata/golden/README.md](backend/testdata/golden/README.md): the reference outputs (golden files) read by the Rust tests, their format, normalisations and update mode (`D2R_GOLDEN_UPDATE=1`).
