# CLAUDE.md

Instructions for Claude Code in this repository. Detailed documentation for humans is in [README.md](README.md). Technical documentation is in [doc/](doc/), one file per topic, sorted by nature into `functional/`, `technical/`, `development/`, `installation/`, `migration/` or `versions/`, and indexed by [llm.md](llm.md). Keeping them up to date is a mandatory rule (see below).

## Project

D2R Save Manager is a local save manager for Diablo II: Resurrected.
- **Backend**: Java 27 and Spring Boot 4.1 (Jackson 3, JPA, H2). It reads `.d2s` and `.d2i` files in binary, describes items as the game does, indexes them in memory, archives characters and exposes a REST API on `127.0.0.1:8080`.
- **Front end**: Vue 3.5, TypeScript and Vite 8, on port 5173. The `/api` proxy forwards to the backend.
- **Migration** (branch `migration-langage`, [plan](doc/migration/migration-plan.md)): Rust backend in progress in `rust/` (Cargo workspace, hexagonal architecture; `d2r-save` is the save-format library, writing designed but not implemented). Java remains the reference until the switch-over. The Java of `main` is also kept on the `legacy` branch.
- **Clones**: migration work happens in the Windows clone `C:\dev\D2RSaveManager` (`/mnt/c/dev/D2RSaveManager` from WSL), where Rust is built with `cargo.exe`. It is the only clone: the old WSL clone was deleted on 2026-12-09, the Java of `main` stays on the `legacy` branch of GitHub.
- **Languages**:
  - **code is written in English**: identifiers, file and test names, comments and rustdoc (user decision, 2026-12-08). The Rust in `rust/` is entirely in English, and any new code project follows this rule. Outside `backend/` and `frontend/`, every comment that is **added or modified** (`.github/` workflows, scripts, installers, configuration files) is written in English, even in a file still in French. The Java (`backend/`) and the front end (`frontend/`), due to be replaced or taken over by the migration, stay in French for consistency;
  - **the documentation is in English** (user decision, 2026-12-09): `README.md`, `CLAUDE.md`, `llm.md`, `doc/` (folder and file names included: `functional/`, `technical/`, `development/`…, `openapi.yaml` included) and `golden/README.md`. French text quoted as data stays as is (fr UI strings, French messages produced by the application, the default git message, game texts);
  - remain in **French**: the user interface (i18n en / fr), commit messages, data folders (`donnees/`) and the `DETTE` keyword of the ledgers (until the switch-over: see step 8 of the migration plan). Messages printed by `xtask` are in English (`GATES OK`). **Answer the user in French.**

## Commands

```bash
./start.sh                                   # backend + front end (builds if needed), http://localhost:5173
cd backend && mvn -q -B package -DskipTests  # jar: backend/target/d2r-save-manager.jar (or ./mvnw)
cd backend && mvn -q -B test                 # unit tests (results: target/surefire-reports/)
cd backend && mvn -B clean verify            # + JaCoCo, PIT and quality/ gates: the authoritative check (doc/development/testing.md)
cd frontend && npm run test:coverage         # Vitest + coverage gate (coverage-ledger.txt)
cd frontend && npm run build                 # vue-tsc --noEmit + vite build (this is the type check)
installer/windows/build.sh                   # Windows setup: installer/dist/D2RSaveManager-setup-<version>.exe (Inno Setup 6 required)
cd rust && cargo.exe test --workspace        # Rust (PATH with /mnt/c/Users/Alexandre/.cargo/bin)
cd rust && cargo.exe xtask verify            # Rust: fmt, clippy, tests, coverage, mutations, cargo deny: the authoritative check
cd rust && cargo.exe xtask measure --port <p> -- <server command>  # step 7: start-up, scans, memory of a server on a copy (never 8080)
cd rust && cargo.exe xtask compare --java <url> --rust <url> [--writes]  # step 7: Java / Rust responses compared (--writes: disposable copies only)
```

GitHub Actions: `.github/workflows/ci.yml` (verify + test:coverage + build on every push to `main` or `migration-langage` / PR, and, on `windows-latest`, `cargo xtask verify --without-mutants`; the full Rust mutation run, in four shards `cargo xtask mutants --shard k/4` gathered by `cargo xtask mutants-check`, only runs for a release, when `release.yml` calls `ci.yml` with `mutations: true`) and `release.yml` (on a tag push: the tag must match the pom version, `0.15` ↔ `0.15.0`; builds the Windows setup and publishes the release; Linux delivery was removed on the `migration-langage` branch). Pushing a tag therefore publishes a release: bump every `pom`/`package.json` first. The repository uses SHA-256: `actions/checkout` does not work with it, so jobs do their own `git fetch` (see `doc/development/development.md`). `gh` is in `~/.local/opt/gh/bin` (logged in to the repository's account) to read runs.

`start.sh` prefers tools installed in `~/.local/opt` (`jdk-<java.version of the pom>.*`, apache-maven-*, node-v*). JDK 21 is still there, but the project builds with Java 27 (`jdk-27.0.1.1+4`). If `npm` or `java` cannot be found in the shell, add these folders to the PATH.

## Mandatory rules

- **Strict TDD and delegation** (details: [doc/development/testing.md](doc/development/testing.md)):
  - all development follows red → green → refactor, in small increments. The floor is 100% line and branch coverage, and the gates of `mvn verify` / `npm run test:coverage` / `cargo xtask verify` must pass. Code that no test brings into existence has no reason to exist;
  - the main session is the **orchestrator**: it does not write feature code. It splits work into increments and delegates the code to `backend-developer` / `frontend-developer` / `rust-developer` (Opus, `.claude/agents/`), one increment at a time per agent; by default a single `rust-developer` at a time; several in parallel only when the user explicitly asks, for that request only (independent increments, each in its own worktree created after a commit; user decision, 2026-12-09). Red, green and post-refactor checks are entrusted to `backend-test-runner` / `frontend-test-runner` / `rust-test-runner` (Haiku 5.5, `claude-haiku-5-5`, read-only): only their report allows moving on to the next increment. Every test run goes through them, including the full check before a release;
  - ask the user a question as soon as a decision is covered neither by `doc/` nor by the request;
  - ledgers (`backend/src/test/resources/quality/*.txt`, `frontend/coverage-ledger.txt`, `rust/quality/*.txt`): exact sets, no thresholds. Never add a `DETTE` line to them. A new line requires a defensible justification and the user's approval. Remove a line as soon as it is resolved (the gate requires it).
- **Never modify the real saves** (`/mnt/c/Users/*/Saved Games/Diablo II Resurrected`). For testing, use a copy of the saves, a temporary H2 database and a temporary `settings.json` (and, for save backups, a temporary `D2R_BACKUP_DIR` outside the copy):
  ```bash
  D2R_SAVES_DIR=<copy> PORT=18191 D2R_DB_URL=jdbc:h2:file:<tmp>/d2r \
    java -Dd2r.settings-file=<tmp>/settings.json -jar <copy-of-the-jar>
  BACKEND_URL=http://127.0.0.1:18191 node node_modules/vite/bin/vite.js --port 5193 --strictPort
  ```
  Run a **copy** of the jar, so that a rebuild does not disturb the process.
- **Only kill processes you started.** Note their PIDs; the user may have the application open on 8080/5173.
- **Update the documentation at the end of every task, without waiting to be asked**, as soon as the change makes it incomplete or wrong. Reread the relevant passages and fix them in the same task:
  - `README.md`: user guide (visible features, installation, getting started, usage, settings and variables, limitations), status of the Rust migration, links to `doc/`; the last three versions of the history, updated at each release. File structure, architecture, database and API belong in `doc/`, not in the README (rewrite of 2026-12-09, old version in `README.md.back`);
  - `doc/`: the file of the topic touched, according to the [llm.md](llm.md) index (a new document goes into the subfolder of its nature, and relative links start from that subfolder):
    - `api.md` and `openapi.yaml` for a route, a parameter or an error code (the contract is validated against `golden/api/`: a new route or field requires up-to-date golden files and contract);
    - `data-model.md` and `openapi.yaml` for a DTO or a field;
    - `database.md` for a table or a column;
    - `business-rules.md` for a business rule;
    - `frontend.md` for a view, a component or i18n;
    - `configuration.md` for a variable or a setting;
    - `architecture.md` for a class, a file or the scan cycle;
    - `development.md` for building or testing;
    - `testing.md` for every task that creates, modifies or deletes tests, once the task is finished and validated by the runner (never an "in progress" state): "Current state" table (tests, files / classes removed from the ledgers, simplifications), resolution order, testing conventions;
    - `functional-specification.md` for user-visible behaviour that is added, modified or removed (`EF-` / `RG-` / `ENF-` requirement to create or fix, without renumbering the others). Other documents cite these identifiers in parentheses (`RG-ARC-02`) next to the passage that details them: keep these references correct;
    - `migration/migration-plan.md`: steps and decisions of the migration (branch `migration-langage`);
    - `migration/requirements-tests-mapping.md`: the row of a requirement that is added, modified or removed, and the tests that verify it;
    - `roadmap.md`: tick a delivered item, add those the user keeps;
  - `llm.md` when a file of `doc/` is added, renamed or changes topic;
  - `CLAUDE.md` when a convention, a pitfall or a command changes.

  If nothing needs updating, check it anyway. In the report, list the documents modified.
- **Commit messages** (in French): type header followed by ":" (`feat:`, `fix:`, `update:`, `add:`, `docs:`, `ci:`, `test:`, `refactor:`, `release:`) then the description; in the body, one bullet per element of the commit (interface, fixes, CI / installers, tests, documents modified).
- **Release** (request "release X.Y"), in this order:
  1. check and update `README.md`, `doc/`, `llm.md` and `CLAUDE.md`:
     - README title at the new version;
     - version history entry, summarizing every commit since the previous tag: added at the top of `doc/versions/version-history.md` (full history) and of the README, which only keeps the last three versions;
     - delivered items of `doc/functional/roadmap.md` ticked, then removed;
  2. only finished tasks (final green confirmed by the runner) go into the release. Work in progress stays out and is reported to the user;
  3. version bumped everywhere: `pom.xml`, `frontend/package.json` and `package-lock.json`, `info.version` of `doc/technical/openapi.yaml`, and any other version of the application (installers);
  4. full check entrusted to the runners (`mvn -B clean verify`, then `npm run test:coverage`, `vue-tsc` and `npm run build`). Their green report is mandatory: never run these tests yourself;
  5. commit `release: D2R Save Manager vX.Y`, tag `X.Y`, push of `main` and of the tag. Pushing a tag publishes the release: only do it on an explicit request;
  6. follow the `release.yml` workflow with `gh`, then report with the release link and the documents modified.
- **Commit without being asked, push only on request** (user decision, 2026-12-09): commit after each validated increment and after each task the user asks for; push only when the user explicitly says so, each time (a past push request does not cover later ones). A commit always starts by checking `README.md`, `doc/`, `llm.md` and `CLAUDE.md`, updating them if needed. It then contains only finished tasks (final green confirmed by the runner); work in progress stays out. Pushing goes through SSH: `git push git@github.com:Eikoo33/D2RSaveManager.git main <tag>`, because HTTPS has no credentials. Versions are tagged `0.1`, `0.2`, `0.3`… (the old `1.x` tags were renamed to `0.x`, `1.0` deleted) and the README title carries the version.

## Architecture (landmarks)

- `backend/.../parser/`: binary reading (`D2sParser` v97–v105, `D2iParser`, `ItemParser`, Huffman).
- `backend/.../describe/ItemDescriber`: a parsed item becomes a `DescribedItem` (name, properties, set, unique, inventory size…) in the current language.
- `backend/.../library/SaveLibrary`: scan (per-file cache), immutable `Snapshot`, search index, grouping of copies, set and unique info. `Models.java` holds all the API DTOs.
- `backend/.../persistence/ScanStore`: copies each scan into the database.
- `backend/.../web/ApiController`: `/api/*` routes. Application errors are returned as `{ code, message }` (those Spring handles itself keep its own format, see `doc/technical/api.md`).
- `frontend/src/`:
  - `api.ts`: types and REST client;
  - `store.ts`: status, revision, `openOwner` navigation, `isMule`;
  - `i18n.ts`: `t()` and the typed en / fr dictionaries;
  - `components/`: the views.

## Conventions and pitfalls

- **i18n**: every key must exist in `en` **and** in `fr` (typed dictionaries, otherwise vue-tsc fails). Use `t('key', { param })`.
- **Two languages**:
  - `language` (interface): site texts (`t()`, `lang`), locations, tabs, classes, errors (`Language.current`);
  - `itemLanguage` (items): everything `ItemDescriber` produces, the searched text (`itemLang` on the front end) and the labels of an item's card (`ItemTooltip`: `tItem()` instead of `t()`).
  In `SaveLibrary.scan`, `lang` labels and `itemLang` describes; do not mix them up.
- **Item positions** (`ItemRecord.x/y`):
  - for an equipped item (`location: 'equipped'`), `x` is the slot number: 1 head, 2 neck, 3 torso, 4 right hand, 5 left hand, 6 and 7 rings, 8 belt, 9 feet, 10 gloves, 11 and 12 secondary weapons;
  - elsewhere, `x/y` are the column and row in the grid: inventory 10×4, personal stash 10×10, cube 3×4.
- **Potions** (category `poti`, `HIDDEN_CATEGORIES`): they are never listed or counted. Their occupied cells are returned separately, in `CharacterDetail.hiddenCells`.
- **Mules**: a name matching `muleRegex` (setting, case-insensitive, `^(Mule|Toto)` by default). On the front end, use `isMule(name)` / `muleRegex()` from `store.ts`.
- **Result grouping keys**: `unique:<id>`, `set:<id>`, `runeword:<name>`, `item:<id>`.
- **Icons**:
  - status icons: one more rule in `itemBadges.ts`;
  - type icons: `itemTypeIcons.ts` (real images: `assets/items/<code>.png` for runes, gems and materials, `assets/bases/` + `index.json` for weapons, armour and misc items, `assets/charms/` and `assets/jewelry/` for charms, rings, amulets and jewels (variant `DescribedItem.graphic`, `VARIANTS` list of `itemIcons.ts`, own image of uniques by `uniqueId` in `index.json`), `assets/uniques/` for the own image of uniques and set items (`uniqueId` / `setItemId`, only those whose `invfile` is filled in the game); otherwise a pictogram per category).
- **`settings.json`**: written by Jackson, one key per line, non-ASCII escaped (`ESCAPE_NON_ASCII`). The installers read it back line by line to keep the keys they do not set (backup settings): do not change this format, and add a key set by an installer to its list (`IsSetupKey` of the `.iss`).
- **Full database rewrite**: only if the folder, a language or `FORMAT-version` changes (`ScanStore.buildStamp`). Do not base it on the date or content of the classes: VS Code also compiles into `target/classes`, and its classes differ from Maven's. If what is written to the database changes, increment `ScanStore.FORMAT`.
- **Entered paths**: go through `AppSettings.localPath()`, not `Path.of()`: under WSL, `F:\…` is not absolute for Java and must become `/mnt/f/…`.
- **Git of the saves** (`GitSync`): the test copy `saves-copy` contains the `.git` of the real saves, whose `origin` is the user's real GitHub repository. **Never run a commit / push on a copy that still has this remote**: clone it from a local bare repository (`git clone --bare <copy> <tmp>/remote.git && git clone <tmp>/remote.git <tmp>/saves`) and check `git remote -v`. `GitSyncTest` creates its own repository and bare repository.
- **Save backups** (`backup/`): the backup folder must never be inside the saves folder (the scan would see archive folders there); the backup deletes nothing; hidden folders (the real saves folder contains a `.git`) are ignored.
- **Tests**:
  - backend: JUnit 5 without Spring or Mockito (hand-written fakes; the only exceptions are the startup test `D2rSaveManagerApplicationTest` and the API golden files `golden/ApiGoldenFilesTest`, launched by `TestApplication` with `--` arguments pointing to a `@TempDir`, excluded from PIT), files in a `@TempDir`, data in `src/test/resources/testdata/`. Reset `Language.current` to `EN` in an `@AfterEach` (the `AppSettings` constructor changes it). `RealSavesTest` and `DescribeDumpTest` are excluded by default (`-Dtest=RealSavesTest` to run them);
  - golden files (`golden/`, Rust migration): only regenerate them (`-Dgolden.update=true`) after an intended change to the Java, and reread the diff; an unexpected difference is a bug (see `golden/README.md`);
  - reference saves in `backend/src/test/resources/saves/` (copies of real saves, versioned with the user's approval): do not modify them, alter an in-memory copy;
  - PIT runs mutated code in the current folder (`backend/`): a test must not let any mutant write outside its `@TempDir` (e.g. an empty target folder becomes the current folder; to test a refusal, make the next step impossible, such as a missing saves folder);
  - `-Dtest=…` is used with `mvn test`, not `verify`: it would also filter the `quality-gates` execution;
  - front end: Vitest (`happy-dom`), files `src/**/<module>.test.ts`, API mocked with `vi.spyOn(api, …)`. Test files are also checked by `vue-tsc`. Under Vitest, an absolute URL in a template (`<img src="/favicon.svg">`) becomes an import, inlined as `data:`: compare it to `import x from '/favicon.svg'`, not to the string.
- **Error text**: global class `.error-text` (`var(--error)`, in `style.css`), no local red; `--red` is for borders and the game's red.
- **Buttons**: a text button is framed (`button` style of `style.css`, `small` if compact); `ghost` is reserved for icon-only buttons (✎, 🗑, ✕, ⟳, ⚙, weapons I/II).
- **Vue templates**: whitespace condensing removes the space between two inline elements on separate lines. Put `{{ ' ' }}` where a space is needed.
- **Windows setup** (`installer/windows/`, see `doc/installation/windows-service.md`):
  - since Java 24 (JEP 493), Temurin JDKs no longer ship `jmods`: the Linux jlink can no longer produce the Windows runtime. `build.sh` therefore runs the `jlink.exe` of the Windows JDK (full, in `installer/.cache/jdk-win-<version>/`, of the exact version of the local JDK), through WSL, with `wslpath -w` paths;
  - when changing the Java version: `java.version` of the pom, JDK in `~/.local/opt` and Windows JDK in `installer/.cache/`, `java-version` of the `ci.yml` and `release.yml` workflows, and check that Spring / Hibernate start: `D2rSaveManagerApplicationTest` checks it on the build JVM, but not on the jlink runtime of the Windows setup;
  - a missing Java module only shows at runtime: after adding a dependency, test the runtime (`installer/build/stage/runtime/bin/java.exe`);
  - in the `.iss`, a `{ … }` comment ends at the first closing brace; use `//`;
  - do not run the setup on the user's machine without their consent: it creates a real service, on port 8080 by default;
  - from WSL, `curl` cannot reach Windows' `127.0.0.1`: use `/mnt/c/Windows/System32/curl.exe`.
- **Rust from WSL** (`cargo.exe`, see `doc/development/development.md`):
  - a WSL variable only reaches the Windows process through `WSLENV`; a path passed as an argument goes through `wslpath -w`;
  - a Windows tool installed after WSL started (Git for Windows, which `cargo deny` needs) is not in the forwarded PATH until WSL restarts: pass `env PATH="<only /mnt/c/… folders, Git included>" WSLENV="PATH/l:$WSLENV" cargo.exe …`; this PATH must also hold `Windows/System32/WindowsPowerShell/v1.0`, otherwise the `measure::system` tests of `xtask` fail (`powershell: cannot be launched`);
  - if `cargo deny` still cannot find `git` with this PATH, run `cargo.exe xtask verify` through `cmd.exe /c` with a Windows-only `set PATH=` (`.cargo\bin`, `Program Files\Git\cmd`, `System32`, `Windows`);
  - cargo-mutants outside `xtask verify`: `-f <file>` does not filter in this workspace (it keeps the whole crate): use `--re '<path>'` and check the count with `--list` first; never `--in-place`, and `--output` to a Windows temporary folder outside the repository (`%TEMP%`, e.g. `C:\Users\Alexandre\AppData\Local\Temp\…`): a WSL folder (`\\wsl.localhost\…`) blocks cargo-mutants on its `lock.json`; with `--in-diff`, the patch must be relative to `rust/` (`git diff --relative` from `rust/`, `git add -N` for a new file), otherwise cargo-mutants answers `No mutants to filter` and checks nothing: check the count with `--list`;
  - the Rust backend is **Windows only** (user decision, 2026-12-09): no `cfg(not(windows))` fallback and no WSL path handling; `unsafe_code` stays `forbid` (the D2R process detection goes through the `sysinfo` crate); log messages are in English;
  - `winit` allows only one event loop per process: a test that runs a real loop (`tray_loop`, the real icon of `tests/notification_area.rs`) is alone in its process or test file; tests that start the backend pass `D2R_TRAY=false` (or a fake `show`), so that no icon stays in the user's notification area;
  - a Rust `main` returns an `ExitCode` (`std::process::exit` loses coverage data under Windows);
  - `\n` line endings in `rust/` (`rustfmt.toml`, `rust/.gitattributes`), except game data (`crates/*/donnees/**`) and test files (`testdata/**`), as `-text`;
  - game data **copied** into `rust/crates/d2r-save/donnees/` and `rust/crates/d2r-core/donnees/` (byte for byte, see step 2 of the migration plan): until the switch-over, a change to `backend/src/main/resources/gamedata/` is carried over into these copies (check with `cmp`);
  - cargo-mutants tests in a copy of `rust/` alone: a Rust test never reads a file outside `rust/`. The reference saves are therefore **copied** into `rust/testdata/saves/` (and the golden files into `rust/testdata/golden/parse/`, `rust/testdata/golden/describe/`, stats included, and `rust/testdata/golden/api/`), as is the contract (`doc/technical/openapi.yaml` into `rust/testdata/openapi.yaml`): until the switch-over, a change to `backend/src/test/resources/saves/`, `golden/` or `openapi.yaml` is carried over into these copies (check with `cmp`);
  - dependencies: licences allowed by `rust/deny.toml`, all permissive and compatible with Apache-2.0 (and with AGPL-3.0): `MIT`, `Apache-2.0`, then `Unicode-3.0`, `Zlib` and `BSD-3-Clause` (allowed by the user on 2026-12-09; `ISC` and `CDLA-Permissive-2.0`, allowed for sqlx and TLS, were removed the same day once unused). A duplicate crate version that cannot be avoided goes into `skip` of `deny.toml`, with its reason (`syn@2`, through `sysinfo`). Any other licence is the user's decision; their texts will have to ship with the installer of the Rust backend (notice generated by `cargo about` from `rust/about.toml`, whose `accepted` list must stay identical to the `allow` list of `deny.toml`). Procedural-macro crates (`thiserror`, `serde` `derive`) are therefore allowed; errors already written by hand stay as they are.
- **Shell scripts**:
  - never write a script containing a heredoc inside a heredoc with the same delimiter: the first `EOF` closes the outer heredoc and bash runs the rest; go through a file written with Write;
- **Visual check**: a temporary page `frontend/public/zz-shot.html` shows the application in an iframe and clicks through the interface, then headless Edge takes the screenshot (`--headless=new --screenshot=… --virtual-time-budget=…`). Delete this page afterwards. CSS transitions stay frozen in headless mode. Pitfalls:
  - Vite refuses a second server on the project if the user has their own running (`Found another Vite dev process`): do not work around it, have the test backend serve the built front end (`SPRING_WEB_RESOURCES_STATIC_LOCATIONS=file:<copy of dist>/`, the `zz-shot.html` page included);
  - Edge (Windows) cannot reach a WSL backend bound to `127.0.0.1`: start it with `SERVER_ADDRESS=::1`; delete the old screenshot before taking a new one, otherwise an Edge failure goes unnoticed.
