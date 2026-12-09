# D2R Save Manager

> Local save manager for **Diablo II: Resurrected**. It comprises a Java 27 / Spring Boot backend and a Vue 3 / TypeScript front end. The backend reads the `.d2s` saves and the `.d2i` shared stashes, describes items as the game does (en or fr), indexes them for search and archives characters in folders invisible to the game.

This file is the index of the technical documentation, to be read first by an LLM. Each link leads to a document in the [doc/](doc/) folder, devoted to a single subject and filed in a subfolder by nature: functional, technical, development, installation, migration, versions.

## Documentation

### Functional ([doc/functional/](doc/functional/))

What the application does and what it will do.

- [Functional specification](doc/functional/functional-specification.md): what the application does from the user's point of view, as numbered requirements (`EF-…`, `RG-…`, `ENF-…`): scan, characters, mules, stashes, items, search, archiving, backups and git, settings, languages, database, limits.
- [Business rules](doc/functional/business-rules.md): lossless archiving, folders, hidden potions, mules, saves backup, two languages, settings priority, known limits.
- [Improvement ideas](doc/functional/roadmap.md): planned features, interface and quality work (roadmap, checkboxes).

### Technical ([doc/technical/](doc/technical/))

How the application is built.

- [Overview](doc/technical/overview.md): technologies, ports, formats read, general flow.
- [Architecture](doc/technical/architecture.md): backend and front-end tree, role of each package, scan cycle (cache, snapshot, revision), saves backup.
- [Data model](doc/technical/data-model.md): JSON DTOs (`DescribedItem`, `ItemRecord`, `CharacterDetail`, `ItemPage`…), values of `location`, meaning of `x`/`y`, equipment slots.
- [REST API](doc/technical/api.md): `/api/*` routes (including saves backup `/api/backup`), parameters, search syntax.
- [OpenAPI contract](doc/technical/openapi.yaml): OpenAPI 3.1 contract of the API (routes, parameters, DTO schemas, error codes), validated against the API golden files; reference for the Rust backend.
- [Front end](doc/technical/frontend.md): Vue views and components, character sheet (layout, free space of mules), navigation, i18n.
- [Database](doc/technical/database.md): tables, writing of scans, H2 console, other JDBC database (Java backend; the Rust backend no longer has a database).
- [Configuration](doc/technical/configuration.md): environment variables, JVM property, `settings.json`.

### Development ([doc/development/](doc/development/))

Build, run and test.

- [Development](doc/development/development.md): build, run, test without touching the real saves; Rust on Windows through `cargo.exe` from WSL.
- [Test strategy](doc/development/testing.md): TDD, coverage gates (JaCoCo, Vitest, `cargo llvm-cov`) and mutation gates (PIT, parsers included; `cargo-mutants`), `cargo xtask verify`, debt ledgers, orchestrated agents (Opus developers, Haiku 5.5 runners).

### Installation ([doc/installation/](doc/installation/))

Windows delivery (the Linux delivery has been removed, see the migration plan).

- [Windows setup and service](doc/installation/windows-service.md): Inno Setup setup, WinSW service, embedded Java (jlink), setup parameters, silent installation, build.

### Migration ([doc/migration/](doc/migration/))

Evolution of the platform.

- [Migration plan](doc/migration/migration-plan.md): Rust backend (hexagonal architecture: domain, use cases and ports, inbound HTTP / Tauri adapters and outbound files / histories / git adapters; no database; `d2r-save` saves library, writing designed), steps 0 to 9 with golden files and contract tests (0 to 3 done, 4 in progress), front end unchanged then Tauri thick client, data, decisions.
- [Requirements → tests mapping](doc/migration/requirements-tests-mapping.md): for each `EF-` / `RG-` / `ENF-` requirement of the specification, the Java and front-end tests that verify it, the golden files that freeze it and the Rust step where it will be carried over; requirements without tests and summary.

### Versions ([doc/versions/](doc/versions/))

What changed from one version to the next.

- [Version history](doc/versions/version-history.md): all the tagged versions, from the most recent to the oldest, with a summary of their commits (the README keeps only the last three).

## Other documents

- [README.md](README.md): presentation and user guide for humans, last three versions.
- [CLAUDE.md](CLAUDE.md): working instructions for Claude Code (mandatory rules, conventions, pitfalls).
