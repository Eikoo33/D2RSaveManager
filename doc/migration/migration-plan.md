# Migration plan: Rust backend, then Tauri desktop client

[← Index](../../llm.md)

> Proposal of 2026-12-08, on the `migration-langage` branch. The framing decisions are made (§ 7); steps 0 to 3 are finished, step 4 is under way. This plan details the "Platform" track of the [roadmap](../functional/roadmap.md). What must be carried over is defined by the [functional specification](../functional/functional-specification.md): every `EF-` / `RG-` / `ENF-` requirement is carried over, or dropped by an explicit decision.

## 1. Goal and principles

The aim is to replace the Java / Spring Boot backend with a **Rust** backend, without changing the interface. Then, if it is decided, the application can be delivered as a **Tauri desktop client** (native window, system tray), with a single Windows delivery.

Principles:
- **Two separate steps, each deliverable**:
  1. the Rust backend serves the same REST API to the current, unchanged Vue front end;
  2. the Tauri desktop client, possibly, reuses the same front end and the same Rust core.
- **The contract first**: the current REST API (routes, JSON, `{ code, message }` error format) is frozen and verified by contract tests, before any rewrite.
- **Equivalence proved, not assumed**: each Rust layer is compared with the Java output on the reference saves ("golden" files). The description of an item must be identical to the character, in English and in French.
- **Same quality bar**: TDD, 100% line and branch coverage, mutation tests, ledgers without a threshold, developer agents and runners (see [testing.md](../development/testing.md)).
- **Java stays the reference** until the switch-over. It is removed only when the Rust passes the whole checklist.

## 2. Target architecture (hexagonal)

The Rust code strictly separates three zones:
- **the domain**, which holds the computations and does no input / output;
- **the application**, which holds the use cases and declares what it needs as traits (the **ports**);
- **the adapters**, which connect these ports to the outside world:
  - the **inbound** adapters receive requests from outside: HTTP, then the Tauri commands and the system tray;
  - the **outbound** adapters give access to data and to the system: files, database, git, game process, clock.

Dependencies always point inwards. The domain knows neither HTTP, nor the database, nor Tauri.

```
                 inbound adapters (interface to the outside)
        ┌──────────────────────┬──────────────────────┬─────────────────────┐
        │ d2r-http (axum)      │ d2r-desktop (Tauri)  │ schedulers          │
        │ /api routes, JSON,   │ commands, tray,      │ scan, live scan,    │
        │ {code,msg} errors    │ notifications        │ backups             │
        └──────────┬───────────┴──────────┬───────────┴──────────┬──────────┘
                   ▼                      ▼                      ▼
        ┌──────────────────────────────────────────────────────────────────┐
        │ d2r-app: use cases (scan, list, search, archive,                 │
        │ back up, configure) + ports (traits) + API DTOs                  │
        └──────────┬───────────────────────────────────────────┬───────────┘
                   ▼                                           ▼
        ┌──────────────────────────┐        ┌──────────────────────────────┐
        │ d2r-core: pure domain    │        │ d2r-infra: outbound adapters │
        │ game data,               │        │ (implement the ports): files,│
        │ description, search,     │        │ database, cache, git, D2R    │
        │ free space, rules        │        │ process, clock, settings     │
        └──────────┬───────────────┘        └──────────────────────────────┘
                   ▼
        ┌──────────────────────────┐
        │ d2r-save: format of the  │
        │ .d2s / .d2i saves        │
        │ (reading; writing        │
        │ designed, not implemented)│
        └──────────────────────────┘
```

### Split into crates (Cargo workspace)

| Crate | Role | Depends on | Current Java equivalent |
|---|---|---|---|
| `d2r-save` | library for the save format, without input / output (it reads and will produce bytes, not files): `BitReader`, Huffman, reading of the `.d2s` v97 to v105 and of the `.d2i` (materials tab included), coding tables needed for reading (stat widths, item codes). Writing is **designed but not implemented** (§ 2 bis) | nothing (apart from pure libraries) | `parser/`, `gamedata/CodecTables` |
| `d2r-core` | pure domain, without input / output: embedded game tables (`include_bytes!`), item description, search index and syntax, facets, grouping, free space, name rules (mules, Windows folders); `serde` serialisation of an item's sheet | `d2r-save` | `gamedata/`, `describe/`, part of `library/` (`SaveLibrary`: index, search) |
| `d2r-app` | use cases and **ports** (traits): `SaveStore` (list, read, move the files), `HistoryStore` (scan and backup histories, in a file, § 6), `GameProcess`, `Clock`, `GitClient`, `SettingsStore`, `BackupTarget`; API DTOs (`serde`); typed business errors | `d2r-core` | `library/` (scan, archiving, snapshot), `backup/` (logic), `config/AppSettings` (rules), `Models.java` |
| `d2r-infra` | outbound adapters: file system (atomic move, temporary file then rename), histories file, `git` process, `D2R.exe` detection (Windows API, no `tasklist`), system clock, `settings.json` | `d2r-app` | `ArchiveService` / `SaveFiles` (input / output), `persistence/`, `GitSync`, `GameProcess`, `ParseCache` |
| `d2r-http` | inbound HTTP adapter (axum): `/api/*` routes, parameters, serialisation, translation of errors into `{ code, message }`, static files of the front end | `d2r-app` | `web/ApiController`, `ApiExceptionHandler` |
| `d2r-server` | executable of step 1: reads the configuration, assembles the adapters (constructor injection), starts the schedulers and the server | all | `D2rSaveManagerApplication`, `GameDataConfig` |
| `d2r-desktop` | (step 9) Tauri application: window, system tray, notifications, single instance, launch at logon; same assembly as `d2r-server` | `d2r-app`, `d2r-infra` (and `d2r-http` depending on the option in § 5) | — |

### Architecture rules

- **No logic in the inbound adapters.** An HTTP route and a Tauri command call the same use case. Adding Tauri therefore requires no business rewrite.
- **The API DTOs live in `d2r-app`**, not in `d2r-http`. A Tauri command returns them as they are, and the front end keeps the same types.
- **The language is a parameter, not a global state.** In Java, `Language.current` is a static variable. In Rust, each use case receives the languages (`ui`, `items`) as an argument.
- **The snapshot is immutable**, and it is replaced as a whole (`arc-swap` or `RwLock<Arc<Snapshot>>`), like `SaveLibrary.Snapshot`. Reads never block a scan.
- **Errors are typed** in the domain and the application: `enum`s that carry their data, written by hand (no `thiserror`, decided on 2026-12-08: its macro pulls in `unicode-ident`, under the `Unicode-3.0` licence, which was refused at the time; `Unicode-3.0` has been allowed since 2026-12-09, and `thiserror` may be used for new errors). Only the inbound adapters translate them, into `{ code, message }` (HTTP) or into a command error (Tauri).
- **Input / output stays behind the ports.** The tests of the domain and of the use cases use only hand-written fake ports, like the current fakes in Java (no mocking library).
- **Asynchronous code (tokio) is only for the adapters**: HTTP, schedulers, processes. The domain stays synchronous, hence easy to test.
- **The save format is a separate library** (`d2r-save`, decided on 2026-12-08): it knows neither the application, nor the item description, nor the disk. It receives and returns bytes; reading and writing the files stay in `d2r-infra` (`SaveStore` port).
- We fix along the way what the Java mixes up. `SaveLibrary` does the scan, the index, the search and the labels all at once: in Rust, that is a scanner in `d2r-app`, then an index and a search in `d2r-core`.

## 2 bis. Writing saves: designed, not implemented

Decided on 2026-12-08: `d2r-save` is a library for **reading and writing** the `.d2s` and `.d2i`, but only reading is written during the migration. For writing, there is only this design, with no code (no function without a test, no `todo!()`): reading keeps, like the Java, what the application needs, and the model will be completed the day writing is done ("Copy items between characters" track of the [roadmap](../functional/roadmap.md)).

What the design imposes from now on:
- **Symmetric API**: `read_d2s(&[u8]) -> Result<Character, ReadError>` will be matched by `write_d2s(&Character) -> Result<Vec<u8>, WriteError>`, and likewise for the `.d2i`. The library never touches the disk: safe writing (temporary file, rename, safety copy, refusal if the game is running) is the job of `d2r-infra` and the use cases.
- **Symmetric bits**: `BitReader` will have a `BitWriter` with the same layout (width, bit order), and the Huffman table will be used in both directions. The coding tables (`CodecTables`) already describe the widths needed to write the stats.
- **Checksum and sizes**: the header of a `.d2s` (file size, checksum) and the header of each tab of a `.d2i` (size) will be recomputed on writing; reading does not use them to decide the content.
- **What the model will lack**: everything that reading skips or does not keep (non-interpreted sections of the `.d2s`: quests, waypoints, skills, character statistics; undecoded item bits; padding) will have to be kept, raw if need be, for an identical re-read. When the time comes, the first test will be the byte-for-byte round trip (`read` then `write` gives back the original file) on all the reference saves, then the mutation tests on the writer.
- **Types accordingly**: the reading types must not make writing impossible later (no field computed at read time that would replace the original data without keeping it, when that data is simple to keep).

## 3. Steps

Each step ends with a verification by the runners and a documentation update. It gives rise to a commit on `migration-langage`, never to a release until the switch-over (step 8) is done.

### Step 0: freeze the reference (in Java)
- **Removal of the Linux part** (decided and done on 2026-12-08), on `migration-langage`:
  - `installer/linux/` (Containerfile, `install.sh`, `uninstall.sh`, `build.sh`), `.containerignore`;
  - the building of the Linux archive in `release.yml`;
  - `doc/installation/linux-podman.md` and its mentions (README, CLAUDE.md, `llm.md`, configuration, specification);
  - the `MANAGED` key of `install.sh` in the format rule of `settings.json`;
  - the interface texts that talked about the container (`backup.dirContainer`, end of `scans.liveHint`).

  Launching from the sources under Linux / WSL (`start.sh`) remains available until the switch-over: it is the development environment of the Java. The Rust is developed under native Windows (decision 6).
- **Golden files** produced by the current Java on the reference saves of `backend/src/test/resources/saves/`, in [`golden/`](../../golden/README.md) at the root (shared by the Java and the Rust), by tests that compare them on every `mvn test` and rewrite them with `-Dgolden.update=true`:
  - raw reading of each save and full description of each item, in EN and in FR: done on 2026-12-08 (`GoldenFilesTest`, `golden/parse/` and `golden/describe/`). No reference save has a mercenary, corpse or golem item: these readings will be validated in Rust by unit tests;
  - JSON responses of each `GET` route (characters, detail, stashes, representative searches, sets, uniques), with the formatting and the order of the fields, and error responses: done on 2026-12-08 (`ApiGoldenFilesTest`, real Spring server, `golden/api/en` and `golden/api/fr`, 94 requests per language). Findings to reproduce or to settle in Rust:
    - two error formats: `{ code, message }` for the application, `{ timestamp, status, error, path }` for the errors handled by Spring (missing parameter, malformed JSON, unknown route, method not allowed);
    - the `code` / `message` order varied from one JVM to another (`Map.of`): fixed in Java on 2026-12-08, always `code` then `message`;
    - a wrongly typed parameter returns the untranslated Java message; `GET /api/stash` on an unknown stash returns `200 []`.
- **API contract** described in OpenAPI from [api.md](../technical/api.md) and [data-model.md](../technical/data-model.md). The front end and the Rust are validated against it. Done on 2026-12-08: [openapi.yaml](../technical/openapi.yaml), validated against all the API golden files by `OpenApiContractTest` (the front end will be validated against it later). Each operation of the contract is exercised by at least one golden file (`POST /api/rescan` and the refusal of `POST /api/backup/run` without a backup folder added on 2026-12-08). The contract is stricter than the Java on three points, to be applied in Rust:
  - `PUT /settings` accepts only `en`, `fr` or `null` (the Java reduces any other value to `en` or `fr`);
  - separate bodies for the creation (`{ name }`) and the renaming (`{ newName, force? }`) of a folder;
  - boolean parameters limited to `true` / `false`.
- **Mapping table** requirement → test (done on 2026-12-08, see [requirements-tests-mapping.md](requirements-tests-mapping.md)): we check that each requirement of the specification is covered by at least one Java or front-end test, which will be transposed into Rust. Out of 74 requirements, 64 are covered, 7 partially, 2 have no test (ENF-02, ENF-05) and 1 is dropped (EF-BD-02).
- **End of step 0** (2026-12-08), points retained by the user:
  - golden files `rescan` (`POST /api/rescan`, as the last request, `Status` with the `MANUAL` trigger) and `error-backup-run-without-dir` (`POST /api/backup/run` refused with `400 BAD_REQUEST` without a backup folder) added to `ApiGoldenFilesTest`; the `NOT_EXERCISED` list of `OpenApiContractTest` is gone;
  - EF-BD-02 (H2 console that can be disabled) is **dropped** for the Rust (user's decision); moot since the database was dropped (2026-12-09, § 6).

### Step 1: skeleton and gates
- Cargo workspace with the crates of § 2 (including `d2r-save`), empty, and `rust-toolchain.toml` (pinned version).
- Gates equivalent to the existing ones:

  | Role | Current Java | Rust |
  |---|---|---|
  | line and branch coverage | JaCoCo | `cargo llvm-cov --branch`, with a pinned nightly reserved for the measurement (decision 2 of § 7) |
  | mutations | PIT | `cargo-mutants` |
  | code quality | — | `clippy -D warnings`, `rustfmt` |
  | dependencies (licences, vulnerabilities) | — | `cargo deny` |

  The ledgers remain exact sets, and they start empty.
- The Rust CI job is added to the Java and front-end jobs, without replacing them.
- The `rust-developer` and `rust-test-runner` agents are created on the model of the current agents.
- **Done on 2026-12-08**:
  - tools installed under Windows: rustup, stable 1.100.1 (`rust/rust-toolchain.toml`), nightly-2026-12-01 reserved for the measurement (`rust/rust-toolchain-coverage.toml`), Visual Studio Build Tools 2022 (MSVC 14.44), Git for Windows, cargo-llvm-cov 0.9.4, cargo-mutants 27.1.0, cargo-deny 0.22.3;
  - Windows working clone `C:\dev\D2RSaveManager` (decision 6); the WSL clone is on the `legacy` branch, created from `main` and pushed to GitHub to keep the Java;
  - `rust/` workspace (version 0.17.0, edition 2024, `unsafe_code` forbidden): empty crates `d2r-save` (added on 2026-12-08, § 2 bis), `d2r-core`, `d2r-app`, `d2r-infra`, `d2r-http` and `d2r-server` binary, with the dependencies of § 2;
  - gates in the `xtask` crate, written in TDD (`cargo xtask verify`, see [testing.md](../development/testing.md)): empty ledgers `rust/quality/coverage-ledger.txt` and `mutants-survivors.txt`, mutation scope `rust/.cargo/mutants.toml`, `rust/deny.toml`; 63 tests, 100% of lines and branches, 0 missed mutants;
  - `rust` CI job on `windows-latest` in `ci.yml`, which is also triggered on pushes to `migration-langage`.

### Step 2: reading library (`d2r-save`), game tables (`d2r-core`)
`BitReader`, Huffman, `.d2s` v97 to v105, `.d2i` (including the materials tab) in `d2r-save`; game tables and strings in `d2r-core`. We validate against the raw-reading golden files, then run the mutation tests on the parsers. Writing is not written (§ 2 bis).
- **Decisions** (2026-12-08):
  - the game data is **copied into `rust/`**, byte for byte, and embedded by `include_str!`: `crates/d2r-save/donnees/codec/{97,99,105}/` (coding tables; `105` takes the five files `armor`, `itemstatcost`, `itemtypes`, `misc` and `weapons` from `gamedata/excel/`), then `crates/d2r-core/donnees/` (the rest of `excel/` and `strings/`), with the `LICENSE-*.txt`. `d2r-core` reads the five files shared with `d2r-save`, so that there is only one copy in `rust/`. Until the switch-over, a change to `backend/src/main/resources/gamedata/` is carried over into these copies. Their line endings (often CRLF) are kept (`-text` in `rust/.gitattributes`);
  - the 8 reference saves are **copied** into `rust/testdata/saves/`, and the golden files into `rust/testdata/golden/` (`parse/` at increment 9, `describe/` and `describe/stats/` at step 3), because cargo-mutants tests in a copy of `rust/` alone (user's decision, 2026-12-08). Until the switch-over, a change to `backend/src/test/resources/saves/` or to `golden/parse/` and `golden/describe/` is carried over into these copies;
  - mutation scope: `d2r-core` is added to it (`rust/.cargo/mutants.toml`), beyond PIT on the Java side, which excludes `gamedata` (user's decision, 2026-12-08);
  - dependencies: `serde_json` alone, without `derive` (in test in `d2r-save` for the golden files, in `d2r-core` for the strings); neither `thiserror` nor `serde` `derive` (`Unicode-3.0` licence of `unicode-ident`, pulled in by any procedural macro; refusal confirmed by the user on 2026-12-08, after the choice of Apache-2.0 for the project). **Revised on 2026-12-09**: `Unicode-3.0`, permissive and compatible with Apache-2.0, is allowed by the user; these crates are therefore permitted, and the code already written stays as it is. `serde` `derive` is in `d2r-app` (DTOs) and, since increment 2b of step 4 (decision of 2026-12-09), in `d2r-core` (`DescribedItem`, `Category`, `Tier`);
  - fidelity to the Java: `TxtTable` removes characters ≤ U+0020 like `String.trim` (Rust's `trim` would also remove the non-breaking space); invalid UTF-8 is replaced by U+FFFD (`String::from_utf8_lossy`); only the detection of a blank line follows Rust's `trim` (deviation with no effect on the game files).
- **Increments**: each follows red → green → refactoring, each stage confirmed by `rust-test-runner`; full `cargo xtask verify` at milestones. The commit is made at the user's request.

  | # | Increment | Crate | State |
  |---|---|---|---|
  | 1 | Copy of the game coding tables into `rust/`; `TxtTable` (reader of the tab-separated tables, port of the Java `TxtTable`) | `d2r-save` | done |
  | 2 | `BitReader` (port of the Java `BitReader`) and typed error `ReadError` | `d2r-save` | done |
  | 3 | Huffman decoding of item codes (table computed at compile time by a `const fn`, which a test recomputes at run time for coverage) | `d2r-save` | done |
  | 4 | Coding tables per version (`CodecTables::for_version`: ≤ 98 → 97, ≤ 103 → 99, otherwise 105), limited to reading (stat widths, nature of items), parsed on first use; descendants of the types in a fixed number of passes (an early exit gave an endless mutant). **Milestone** `cargo xtask verify` | `d2r-save` | done |
  | 5 | Compact item (runes, gems, potions, ears, gold, quest items, stack size depending on the version) and `Item` type with all the fields of `ParsedItem`; Java branches dead for v ≥ 97 not ported ("JM" marker per item, ASCII code, 10-bit format version, realm data of 2 or 3 words); wrapped error `UnreadableItem { code, bit, cause }`; full item refused by a provisional error until increment 6 | `d2r-save` | done |
  | 6a | Full item, header and body: item bought from the player, level, qualities and their affixes (normal quality: charm, body part, scroll or book), ear or custom name, defence, durability, gold, quantity depending on the version, sockets, simple stat list, stack size; end of the provisional error | `d2r-save` | done |
  | 6b | Full item, lists and socketed items: paired stats, set mask and bonus, runeword and its list, chronicle, nested socketed items (error of a socketed item wrapped only once, as in Java); set mask read by a loop bounded over its 5 bits (the Java form `m &= m - 1` left endless mutants) | `d2r-save` | done |
  | 7 | `.d2s` character v97 to v105: header, character section (two formats depending on the version), quests, waypoints, NPCs, statistics (gold), skills, items, corpses, mercenary, golem, item error | `d2r-save` | done |
  | 8 | `.d2i` shared stash: tabs, materials tab, chronicle tab without items, error per tab | `d2r-save` | done |
  | 9 | Comparison with the `golden/parse/` golden files (8 reference saves, to the character). **Milestone** `cargo xtask verify` (mutations of the parsers) | `d2r-save` | done |
  | 10 | Localised en / fr strings (port of `StringTable`); `serde_json` as a dependency | `d2r-core` | done |
  | 11a | Complete coding tables of version 105 (port of `CodecTables` on the description side): stats with their description fields and description groups, item bases with name, types, category (priority order of `GameData.CATEGORIES`), tier (normal / exceptional / elite), required level and inventory size. `d2r-core` re-reads the five files shared from `d2r-save` and its `TxtTable` | `d2r-core` | done |
  | 11b | Uniques, set items, set names and members of a set, runewords (by string identifier, falling back to the row index), magic, rare and low-quality affixes; copy of the rest of `excel/` into `crates/d2r-core/donnees/` | `d2r-core` | done |
  | 11c | Skills (name by `skilldesc`, class), classes (`charstats`) and item categories. **Final milestone** `cargo xtask verify` | `d2r-core` | done |

### Step 3: item description (`d2r-core`)
Port of `ItemDescriber` and `TextFormat`. The output must be **identical to the character** to the golden files, in EN and FR, stats 0 to 519 included: we reuse the method of the full dump of 2026-12-08.

- **Increments** (adjusted on 2026-12-08 at the start of the step, from `ItemDescriber` and `TextFormat`; same cycle and same verifications as in step 2). `describe` module of `d2r-core`, which describes a `d2r_save::Item` from the tables of step 2, the language passed as an argument; no new dependency (the regular expressions of `TextFormat` become a hand-written scan):

  | # | Increment | Crate | State |
  |---|---|---|---|
  | 1 | `TextFormat`: variants and genders (`[ms]…[fs]…`), leading agreement rule (`a0n1:`), `ÿc` colour codes, `%%`, `%0..%9`, `%+d` / `%d` / `%i` / `%u` / `%s`, `plain`, `format`, `formatName` | `d2r-core` | done |
  | 2 | Name of an item (`buildName`): base, runeword, unique, set, magic (prefix, suffix, both), rare / crafted / tempered, inferior, superior, normal-quality charm, ear; fall back to the base name | `d2r-core` | done |
  | 3a | Text of a stat without a parameter (`describe`): functions 5, 10, 11, 12, 17, 18, 19 (default), 29 and second text (`descStr2`), positive / negative text, "per level" stats (`perlevel`, `opParam`) | `d2r-core` | done |
  | 3b | Text of a stat with a parameter: functions 13, 14 (classes and skill tabs), 15, 16, 24, 27, 28 (skills, `#id` fallback), 22, 23 (monsters, `MONSTERS` table) | `d2r-core` | done |
  | 4 | List of properties (`describeStats`): merging of identical stats (item + runeword), enhanced damage, primary and secondary min / max damage, elemental damage, poison, description groups (`dgrp`), stable sort by descending priority | `d2r-core` | done |
  | 5 | Complete sheet (`DescribedItem`): category, quality and labels, tier, required level (base, unique, set), quantity (stack), defence, durability, sockets and socketed items in socket order, set bonus, set / unique, inventory size, image variant; `setName`, `setMembers` | `d2r-core` | done |
  | 6 | Comparison with the `golden/describe/en|fr/` golden files (copied into `rust/testdata/golden/describe/`), then full dump of stats 0 to 519: the dump of 2026-12-08 left no reference in the repository, so it becomes a golden file produced by the Java (user's decision, 2026-12-08), `golden/describe/stats/en|fr.json` written by `GoldenFilesTest` (each stat 0 to 519 alone: values 1, 7, 100 and -5, levels 1, 50 and 99 for the "per level" stats, representative layers of the stats with a parameter; combinations of damage, poison and groups; identifiers 368 to 519 are unknown to the game and give an empty list), copied into `rust/testdata/golden/describe/stats/` and compared by a Rust test (size, about 410 KB per language, accepted by the user on 2026-12-08). **Milestone** `cargo xtask verify` | `d2r-core` | done |

### Step 4: library and search (`d2r-core`, `d2r-app`)
- Scan and per-file cache, snapshot and revision.
- Normalised index, search syntax, facets, grouping of copies, sorting, pagination.
- Sets and uniques, free space (`hiddenCells`).

We compare against the golden files of the API responses.

- **Planned increments** (provisional, adjusted at the start of the step; same cycle and same verifications as in step 2):

  | # | Increment | Crate | State |
  |---|---|---|---|
  | 1a | Pure rules for the save files (the part of `SaveFiles` without input / output): base name and extension, extensions specific to a character, name that cannot be an archive folder, validation of a folder name (typed error; message translated by the inbound adapter). Started on 2026-12-08 in parallel with step 3, because it is independent of the description | `d2r-core` | done |
  | 1b | File-reading port (`SaveStore`, trait: listing of a folder, regular file, folder) and, through this port, listing of a character's files (`characterFiles`: name compared like `equalsIgnoreCase`, sorting of the Java `Path`s under Linux, that is by bytes), "archive folder" test (`isArchiveFolder`, without access to the port if the pure rule refuses) and resolution of a folder (`resolveFolder`, blank in the sense of Java's `isBlank`); tested with a hand-written fake (the `d2r-infra` adapter comes with increment 3). `d2r-app` enters the mutation scope. The DTOs of `Models.java`, without logic, are created by the increment that uses them (2: characters, stashes, items, hidden cells; 5: page, groups, facets; 6: sets, uniques, folders; step 6: status), without serialisation before step 6. Started on 2026-12-08 | `d2r-app` | done |
  | 2a | Pure scan labels (static part of `SaveLibrary`), `scan_labels` module: `Location` (equipped with the slot number, belt, cursor, inventory, cube, stash, other, runes / gems / materials tabs of the materials tab, mercenary, corpse, golem, tab N of a shared stash), with its API key and its en / fr label; `character_location` (`characterLocation`), `materials_location`, `game_version_label`, `stash_name`. The `socketed` location, written only by `ScanStore`, comes with the history in the database (step 5). Started on 2026-12-09 | `d2r-core` | done |
  | 2b | Scan of a character (`scanCharacter`): `.d2s` read (or its error), `CharacterInfo` (class name from the strings, game version, character files except `.fltr`), `ItemRecord` of each item (identifier `<owner>#<n>`, location from 2a, position or slot number if equipped, description at character level), items of the mercenary, the corpse and the golem, hidden potions (`hiddenCells`) then removed from the list. The `SaveStore` port gains the date and size of a file and the reading of its bytes. First DTOs (`CharacterInfo`, `ItemRecord`, `CharacterDetail`, `OccupiedCells`), with `serde` `derive` (licence allowed on 2026-12-09). Decisions of 2026-12-09: `serde` `derive` also in `d2r-core` (`DescribedItem`, `Category`, `Tier`…, exact JSON shape verified in 6b); `CharacterInfo.error` keeps the typed error (`ReadError` or port error), its text identical to the Java comes with the translation of errors (step 6, increment 2) or in 6b. Delivered: `character_scan::scan_character` (date and size passed by the traversal, like the Java; character files filtered in the order received, sorting in 2d), `models` (`CharacterInfo.error` serialised as the variant alone, `"store"` or `"format"`, pending the text), `Category` written by its game key, `Tier` in lowercase | `d2r-app` | done |
  | 2c | Scan of a shared stash (`scanStash`): numbered normal tabs, materials tab (one stack per type, quantity = stack size, empty stacks kept for the database but not listed), counters of the `StashInfo` (runes, gems, materials, uniques, sets, runewords; a stack counts its quantity), gold, tab error. Delivered: `stash_scan::scan_stash` → `ScannedStash { stash, items, empty_stacks }` (internal result, not serialised), `StashInfo` DTO; `scan` module shared by the two scans (`Languages`, `SaveError`, formerly `CharacterError`, still serialised `"store"` / `"format"`, `ItemRecord` constructor). `StashInfo` and items of the reference stash identical to the en / fr API golden files. **To settle at step 5**: the Java keeps for the database every unlisted item (empty stacks and potions); the Rust keeps the empty stacks (`empty_stacks`) but discards the potions, here as in 2b (lead: all the items with a "listed" flag, like `addSource`) | `d2r-app` | done |
  | 2d | Traversal and snapshot: root then archive folders (sorted by lowercase name), `.d2s` and `.d2i` only, `FolderInfo` (active characters / folder), immutable snapshot shared between threads (`Arc`), fingerprint (revision) and trigger of the last scan (STARTUP, SCHEDULED, MANUAL, CHANGE), invalidation; scan log (`tracing`, § 8). Delivered: `snapshot::scan_saves` → immutable `Snapshot` (without the index or the sources; folders sorted like `String.compareTo`, files like the Java paths, fingerprint with the same formula in overflowing `i64`, except the path hash which follows the bytes of the platform path, the revision being masked in the golden files), `library::SaveLibrary` (`Mutex` + `Arc<Snapshot>`, `ScanTrigger`, `ScanSettings` passed as arguments until the settings of step 5, `current` / `refresh` / `invalidate`; `invalidate` waits for a scan in progress, where the Java `volatile` could be overwritten), `Clock` port, `FolderInfo` DTO; `tracing` 0.1 without default features (no procedural macro), Java messages kept in French (§ 8). Postponed: per-file re-read logs and "taken from the cache" summary (3), `refreshIfChanged`, fast fingerprint, LIVE and listeners towards the database (step 5), `itemsByOwner` (6) | `d2r-app` | done |
  | 3a | Cache of parsed files (`ParseCache`), **in memory only** (decision of 2026-12-09, confirmed after the measurement of 3b: no disk cache and no `ParseCacheStore` port): entry reused as long as the date and size have not changed, found again by its name (same date, same size) after a move, files not seen during a scan forgotten at its end, parsing errors kept as a result; "cold" scan (cache empty at the start of the scan); per-file re-read logs (INFO for a modified or new save, DEBUG when cold, WARN if unreadable) and "N files re-read, M taken from the cache" summary of the scan log, like the Java. Delivered: `parse_cache` (generic `ParseCache<T>`, `SaveCache` = one cache of the characters, parsing error kept, and one of the stashes; cold if both are empty), `cached_read` (reading and parsing only on a cache miss, logs, durations through the `Clock` port); `scan_saves` receives the cache, which lives in `SaveLibrary` under the same `Mutex`; the scans of a character and of a stash receive the parsing instead of reading through the port; `Clone` on the kept errors. Deviations from the Java: key = path given by the traversal (not the normalised absolute path); two typed caches instead of one cache of `Object`; "unreadable" reason provisional (`Debug` of `ReadError`) until the text of the errors (step 6); log date in UTC, **to be changed to local time (3c)** | `d2r-app` | done |
  | 3b | File-system adapters in `d2r-infra`: `SaveStore` on the real files (listing, regular file, folder, date, size, bytes), system clock (`Clock`), tested in a temporary folder; then measurement, by the runner, of the duration of a cold and a warm Rust scan on a copy of the real saves, to decide on the disk cache with the user. Delivered: `FsSaveStore` (`std::fs`, links followed), `SystemClock` (milliseconds rounded by default like `FileTime.toMillis`), temporary test folder written by hand (no `tempfile`), `#[ignore]` test `tests/measure_scan.rs` (read-only, folder in `D2R_SAVES_DIR`). Measurement of 2026-12-09 on a copy of the real saves (89 characters, 2 stashes, 2,939 items, 91 files, `--release`): tables in 26 ms, cold scan in 40 ms, warm in 15 ms; the user keeps the in-memory-only cache | `d2r-infra` | done |
  | 3c | Date of the re-read log ("modified on …") in **local time**, like the Java (user's decision, 2026-12-09, instead of the UTC delivered in 3a): time-zone offset supplied by a port (the clock or a separate port), tested with a fake; adapter in `d2r-infra` through a crate that knows the machine's time zone (to be chosen, subject to `cargo deny`). Delivered: `utc_offset_seconds(millis)` method of the `Clock` port (offset at the instant of the file, so daylight saving time is respected; `FakeClock::in_zone`), `SystemClock::local()` / `in_zone` on `jiff` 1.1.1 (`Unlicense OR MIT`, without default features: `std`, `tz-system`, `tzdb-bundle-platform`, `tzdb-zoneinfo`; IANA database embedded under Windows, no procedural macro compiled), instant outside `jiff`'s range brought back to its bound; doc comments of `d2r-app` and `d2r-infra` without `ParseCacheStore` or database | `d2r-app`, `d2r-infra` | done |
  | 4a | Text search, without the description: normalisation (`normalize`: NFD decomposition, marks removed, lowercase, apostrophe and non-breaking space), reduction to words (`words`), query parsing (`parseQuery`: all words required, quoted phrases, `\|` alternatives, `-word` exclusion, start-of-word search) and matching (`matches`). `unicode-normalization` dependency (MIT / Apache-2.0) for the NFD of the Java `Normalizer`, accepted by the user on 2026-12-08. Started on 2026-12-08 in parallel with step 3; version pinned to 0.1.25 while the `Unicode-3.0` licence was refused, then 0.1.26 since it was allowed (2026-12-09) | `d2r-core` | done |
  | 4b | Search index: searched text of an item (`searchText`, `appendItem`: name, base, code, category, quality, ethereal, sockets, properties, set bonus, socketed items, owner, location, class, archive folder) and query filters (`ItemQuery`: scope, owner, ethereal, minimum sockets, text). Delivered: `search_index` (`search_text` in the order and with the separators of the Java, socketed items described recursively; `IndexedItem` kept in `Snapshot.items`, as in Java; `ItemQuery { q, scope, owner, ethereal, min_sockets }` and `matching`, query parsed once). Deviations: scope as `enum Scope { All, Active, Archived }` (the HTTP adapter reduces any other string to `All`, like the Java); "blank" in the sense of `str::trim`. Category, code, quality, sorting and pagination: increment 5 | `d2r-app` | done |
  | 5 | Facets (categories, qualities, owners, base types of a category, computed before the category / quality / code filters), grouping of copies (`unique:` / `set:` / `runeword:` / `item:`), sorting (name, owner, quality, level) and bounded pagination (1 to 1000, 100 by default). Fidelity: comparison of strings like Java's `String.compareTo` (UTF-16 units, not Rust's `str` order), stable sort. Delivered: `item_search::search_items` → `ItemPage` (category, quality and code filters after `matching`, codes split like `String.split(",")`; category facets in the order of `Category::PRIORITY`, qualities in the Java order, unknown ones last, owners by descending count, label `Name (folder)` if archived, base types of the chosen category; group in place of its first copy, active first then normalised name then location; `enum Sort`; negative page → 0, size ≤ 0 → 100, cap 1000), `ItemPage`, `ItemGroup`, `Facet` DTOs; `java_key` utility (order of `String.compareTo`) shared with the sorting of the folders. Deviations: `page * size` without overflow (empty page where the Java returns a 500 error), duplicated requested code accepted (the Java throws an exception), unknown sort reduced to `Name` by the HTTP adapter | `d2r-app` | done |
  | 6 | Read queries: characters (filter by folder), detail of a character (case-insensitive name), items of a stash, uniques and sets (owned copies, active first then by owner), folders and number of characters per folder; typed "not found" errors (message translated by the inbound adapter). The mules (`muleRegex`) are only a setting, read by the front end: they go to step 5 (settings). Delivered: `read_queries` (`characters`, `character` case-insensitive, `owner_items`, `unique_info`, `set_info` in the item language of the snapshot, `character_counts`; `folders` = `snapshot.folders`), `enum NotFound { Character, Unique, Set }`, `SetInfo`, `SetMember`, `UniqueInfo`, `SetOwner` DTOs. `itemsByOwner` not added: `owner_items` filters the items of the snapshot (same content and same order as the Java map) | `d2r-app` | done |
  | 6b | JSON serialisation of the read DTOs (`serde` `derive`, `camelCase`), identical to Jackson: order of the record components, explicit `null`s, numbers and booleans; unit test on one DTO of each type | `d2r-app` | done |
  | 7 | Comparison with the `golden/api/` golden files (copied into `rust/testdata/golden/api/`) of the successful responses of the read routes, without HTTP: characters, detail, stashes, items of a stash, item search (all the requests of the index), uniques, sets, folders; markers (`<TIMESTAMP>`, `<REVISION>`…) replaced as on the Java side. The errors, `/api/status` (settings, game running, scheduler) and the write routes come at steps 5 and 6. **Milestone** `cargo xtask verify` | `d2r-app` | done |

### Step 5: writes and system (`d2r-app`, `d2r-infra`)
- Lossless archiving (`RG-ARC-…`), archive folders.
- Backups of the saves (`RG-COP-…`) and git (`EF-GIT-…`).
- Detection of D2R, schedulers (scan, live scan, backups).
- Settings (`settings.json`, same format and same priorities `RG-REG-…`).
- Histories of the scans and of the backups, one JSON file each in `history/` (no more database, § 6).

The mutation tests cover everything that writes to the disk.

- **Database dropped** (user's decision, 2026-12-09): the verification of the licences of `sqlx` (2026-12-08 and 2026-12-09) is now moot, as are `sqlx`, `rusqlite` and migrations (see § 6).

- **Planned increments** (provisional, adjusted at the start of the step; same cycle and same verifications as in step 2):

  | # | Increment | Crate | State |
  |---|---|---|---|
  | 1 | Settings: `settings.json` (same format, one key per line, non-ASCII escaped), `RG-REG-…` priorities, Windows paths, languages, intervals, `muleRegex`. Fidelity to settle: the Java validates `muleRegex` with `java.util.regex`, and the front end uses it as a JavaScript expression; Rust's `regex` crate does not have the same syntax (no lookaround, for example). **User's decision (2026-12-09)**: validation by the `regex` crate (MIT or Apache-2.0, linear time); documented deviation: an expression with lookaround or a back-reference, accepted by the Java, is refused. Delivered: `settings::AppSettings` use case and `SettingsStore` port (`d2r-app`), `JsonSettingsStore` adapter (`d2r-infra`), `Language::parse`. Deviations from the Java: writing into `settings.json.tmp` then rename (the Java wrote directly); unknown keys not kept, like the Java; system line endings, like Jackson (`\r\n` under Windows); no global current language; text of `InvalidMuleRegex` taken from `regex::Error`; a `.` in the middle of a path is removed; a settings file without a parent folder is written into the current folder (the Java threw an NPE); a number outside the range of a double (`1e400`) makes the file unreadable, an integer beyond u64 saturates. Left for step 6.4 (`d2r-server`): syntax of the arguments (`--d2r.saves-dir=…`, `-Dd2r.settings-file=…` passed by the setup), `D2R_SETTINGS_FILE` variable, invalid values of the variables (Spring refused to start and accepted `yes` / `on` / `1`), default location and call to `detect_saves_dir`. For increment 4: `updateBackup`, `Backup.active()`, `gitActive()`, `daily()` | `d2r-app`, `d2r-infra` | done |
  | 2 | Detection of D2R through the Windows API (no `tasklist`, see § 2), scan scheduler and live scan. **User decisions (2026-12-09)**: detection through the `sysinfo` crate (no `unsafe` in our code, `unsafe_code` stays `forbid`); the Rust backend is **Windows only**: no fallback outside Windows, and the WSL / Linux branches already delivered are removed (`local_path` `F:\…` → `/mnt/f/…`, `/mnt/c/Users` search, `\n` line endings of `settings.json`); log messages in English everywhere (deviation from the Java, documented). Delivered: `d2r-app`: port `GameProbe` and `GameProcess` (3 s cache), `quick_fingerprint`, `SaveLibrary::refresh_if_changed`, `ScanTrigger::Live`, `ScanScheduler` (when to scan and with which trigger, separated from the real timer; next run one interval after the end, like `scheduleWithFixedDelay`), `update_settings` (port of `PUT /api/settings`: only what changed is rescheduled); `d2r-infra`: `ProcessProbe` (`sysinfo` 0.40, `system` feature only, image name compared case-insensitively; an error means "not running", like the Java). Deviations from the Java: startup scan synchronous in `start()`; rescheduling during a scan is safe (the Java could restore the old interval after `cancel(false)` or set `live` back after `rescheduleLive(0)`); no "scan failed" logs (nothing returns an error); intervals passed as arguments; `next_run` is an `Option` (`null` → 0 in `/api/status`, 6.2). Left for 6.4 (`d2r-server`): the real timer (two threads, wake-up after a reschedule, panic handling, `Send + Sync` bounds), wiring `ProcessProbe::d2r()` into `GameProcess` and `detect_saves_dir` with `USERPROFILE` and the home folder. `cargo deny` warns about a duplicate `syn` (2.x through `windows` 0.62, pulled by `sysinfo`): accepted, it is only a warning | `d2r-app`, `d2r-infra` | done |
  | 3 | Lossless archiving (`RG-ARC-…`): safe move, rollback, refusal if the game is running; archive folders. Delivered: `d2r-app` `archive` (`ArchiveService`: `move_characters`, `create_folder`, `rename_folder`, `delete_folder`; typed `ArchiveError`; `Invalidate` so the snapshot is read again after a change), write port `SaveWriter` (`move_entry` never overwrites, `create_folder`, `delete_folder` of an empty folder), `MoveResult` DTO; `d2r-infra` `FsSaveStore` implements it (`fs::rename` overwrites a file on Windows and accepts a case-only rename: the target is checked first). Deviations from the Java: saves folder passed as an argument; exclusivity by `&mut self` instead of `synchronized` (a `Mutex` in 6.4); fixed temporary name `.rename-<new name>` for a case-only rename (hidden, ignored by the scan; refused if it exists); `SameFolder` compares folders case-insensitively, like `WindowsPath.equals`; small race window between the target check and `fs::rename` (closing it needs the Windows API, so `unsafe`); English logs; no error text (codes and en / fr messages in step 6, like "No character selected"). Kept from the Java: the target folder is created before the checks and stays if a check fails; a case-only rename whose second move fails leaves the folder under its hidden temporary name | `d2r-app`, `d2r-infra` | done |
  | 4 | Backup of the saves (`RG-COP-…`) and its scheduler. Delivered: `d2r-app` `backup` (`BackupService`, ports `BackupTarget` and `CommitSaves`, `BackupTrigger`, `BackupRun` returned for the history of increment 6, `is_unchanged` RG-COP-01, temporary suffix `.d2rtmp`), `backup_scheduler` (`BackupScheduler`: decisions only, real timer in 6.4), `settings` (`Backup::active`, `git_active`, `daily`, `update_backup` with its six refusals, `is_inside` case-insensitive like `WindowsPath.startsWith`); `d2r-infra` `FsBackupTarget` (hidden folders and links skipped, copy to `.d2rtmp` then rename, temporary removed on failure, file date kept). Deviations from the Java: no non-atomic move fallback (`fs::rename` is the only move on Windows, same volume); failure reasons are the system messages, format `<file> : <reason>` kept; error texts follow the interface language read from the settings at backup time, logs in English, `BackupError` typed without text (step 6); startup backup synchronous in `start()`; after a daily backup the next one is computed from the current settings (the Java kept the old cron), daylight-saving edge hours may differ by one hour from Spring's `CronExpression`; error and git message cut at 1000 Unicode characters (UTF-16 units in Java) | `d2r-app`, `d2r-infra` | done |
  | 5 | git for the saves (`EF-GIT-…`), tested on a local bare repository. Delivered: `d2r-app` `git_sync` (port `GitClient`, `GitSync`: detection cached 30 s, `commit_and_push` of the saves folder only, push only if the branch tracks a remote, message template `{date}` / `{time}` / `{trigger}`, "D2R Save Manager" identity when the repository has none, SSH key through `GIT_SSH_COMMAND` with `known_hosts` in the data folder); `d2r-infra` `ProcessGit` (configurable executable for `D2R_GIT`, `-c safe.directory=* -c core.autocrlf=false -C <folder>` like the Java, closed input, 8000 bytes of output kept, `GIT_TERMINAL_PROMPT=0`, timeout kills git and its descendants through `sysinfo`). Tests run git only on repositories and a bare `origin` created in the `TempDir`, isolated from the machine configuration (`GIT_CONFIG_NOSYSTEM`, empty `GIT_CONFIG_GLOBAL`, `GIT_CEILING_DIRECTORIES`, `HOME`). Deviations from the Java: no "interrupted call" (no thread interruption in Rust); the trigger is an enum. Left for 6.4: real timer, wiring `ProcessGit::new(D2R_GIT)` and `GitSync` with `JsonSettingsStore::data_dir()`; for step 6: en / fr texts of `BackupError` and of the new `SettingsError` variants | `d2r-app`, `d2r-infra` | done |
  | 6 | Histories of the scans and of the backups (`HistoryStore` port, `history/scans.json` and `history/backups.json` of the data folder (§ 6), each written into a temporary file then renamed, bounded as in Java: RG-BD-02 for the scans, `HISTORY` of `BackupService` for the backups; unreadable → empty history and a warning), `/api/scans` routes and history / last backup. **Milestone** `cargo xtask verify` (mutations on everything that writes). Decisions of 2026-12-09: the reference of the next comparison (signature of each file, folder, languages, build `1-<CARGO_PKG_VERSION>` of the last scan that wrote) is kept in `scans.json`, a deleted or unreadable file giving a full REWRITTEN at the next scan; the ERROR lines keep the typed error, their text being produced at display time in the current language (via `error_messages`); RG-BD-02 applied to the letter (scans with changes kept forever, growth of the file left to the roadmap); `serde` added to `d2r-save` (with `derive`, `ReadError` and `Section`) and to `d2r-infra` (without). Delivered: `d2r-app` `history_store` (port `HistoryStore`, `RunPage`, `page_of`: page < 0 → 0, size bounded to 1–100, newest first), `scan_history` (`ScanHistory`, listener of the scans: `ScanRecord`, `FileChange` NEW / MODIFIED / REWRITTEN / REMOVED / ERROR, retention RG-BD-02), `backup_history` (`BackupHistory`, listener of the backups, last 500 kept, `last`), `Snapshot.signatures`, `ScanListener` / `SaveLibrary::with_listener`, `BackupListener` / `BackupService::with_listener`; `d2r-infra` `JsonHistoryStore` (`history/scans.json` and `history/backups.json`, `{"version":1,…}` first, camelCase, dates in milliseconds, temporary file then rename). Deviations: signature specific to Rust (date:size, files joined by `|`, instead of Java's `hashCode`); REMOVED lines sorted by identifier (Java: `HashMap` order); identifiers restart from the last one present after a purge or a deleted file (H2's sequence never went back); internal format nested (`durationMillis`, `{id, run}`, `git: {…}`), the flat API shape (`gitStatus`, ISO dates, `details` string cut at 3,900 characters) coming with the DTOs of step 6; no "Scan N recorded" log, warnings in English; a write failure keeps the record in memory. Still open: wiring in `d2r-server` (6.4), routes and DTOs `/api/scans`, `/api/backup/runs`, `lastRun` (step 6) | `d2r-app`, `d2r-infra` | done |

### Step 6: HTTP API (`d2r-http`, `d2r-server`)
- Identical axum routes and compiled front end served by the backend.
- The contract tests replay the golden files of step 0.
- The current Vue front end works without any change: `BACKEND_URL` points to the Rust server.

- **Planned increments** (provisional, adjusted at the start of the step; same cycle and same verifications as in step 2):

  | # | Increment | Crate | State |
  |---|---|---|---|
  | 1 | **Contract first** (split on 2026-12-09 to run in parallel with 5.6 and 2a): `openapi.yaml` copied into `rust/testdata/` (cargo-mutants only sees `rust/`) and validation of a JSON response against the schemas of the contract (validator written by hand for the subset of OpenAPI used, without code generation: no procedural macro), checked on the copies of the `golden/api/` responses. The test that compares the routes of the router with the operations of the contract comes with 2b, once the router exists. Delivered: `d2r-http` `contract` (parsing of the contract, operation of a method and path, check of an exchange: request parameters and body, HTTP status, Content-Type, response body; a path absent from the contract must answer like `UnknownRoute` 404, a method absent like `MethodNotAllowed` 405) and `contract::schema` (the JSON Schema 2020-12 subset of the contract, violations named by their JSON pointer, schema defects such as an unknown keyword or a dangling `$ref` reported apart); `tests/contract_golden.rs`: the 192 golden exchanges comply and each of the 21 operations is exercised. Decisions of 2026-12-09: `serde-saphyr` kept to read the YAML, the module and its dependencies (`regex`, `serde_json`, `serde-saphyr`) behind a test-only `contract` feature, enabled by a dev-dependency of `d2r-http` on itself, so that the delivered server compiles none of them; `crates/d2r-http/src/**` added to the mutation scope (no `features` key in `rust/.cargo/mutants.toml`: it broke every run outside `d2r-http`, the dev-dependency is enough). For 6.5, `d2r-server` will declare `d2r-http` with the `contract` feature in its dev-dependencies | `d2r-http` | done |
  | 2a | Error translation, without HTTP: each typed domain error (`ReadError`, `SaveStoreError`, `SettingsError`, `ArchiveError`, `BackupError`, git errors, `NotFound`…) becomes `{ code, message }` (`code` then `message` order) with the Java's codes and en / fr texts in the interface language, checked against the Java (`Messages`, controller and exception handler) and the error golden files; text of `CharacterInfo.error` identical to the Java. Delivered: `d2r-app` `error_messages` (`ErrorBody`, `ApiError { status, body }`, trait `ToApiError` for `NotFound`, `SettingsError`, `BackupError`, `ArchiveError` and the new `NoCharacterSelected`; `read_error_message` and `save_error_message` for `CharacterInfo.error` / `StashInfo.error`, the `ReadError` texts that the Java only had in French staying French in both languages). Statuses and codes: 404 `NOT_FOUND`, 400 `BAD_REQUEST`, 409 `GAME_RUNNING` / `SAME_FOLDER` / `FILE_EXISTS` (also for an active homonym) / `FOLDER_EXISTS` / `FOLDER_NOT_EMPTY`, 500 `IO_ERROR`. Deviations: I/O messages written `<path>: <system reason>` (the Java gave `e.toString()`, not reproducible), untranslated as in the Java; `InvalidMuleRegex` keeps the Java's wrapping sentence followed by the `regex` crate text (see 5.1); the status is fixed per error instead of chosen by Spring per route (same result). Git errors never reach HTTP (they go into `GitRepo.error` / `GitResult`, already translated in `git_sync`), and `SaveStoreError` alone only reaches it through `ArchiveError` / `SaveError`: neither has a `ToApiError`. Still open: `CharacterInfo.error` is serialised as `"store"` / `"format"` until `save_error_message` is wired with the interface language (2b or 6b) | `d2r-app` (`error_messages`) | done |
  | 2b | axum server, read routes and `/api/status` (`next_run` absent → 0), errors through 2a, Spring's `{ timestamp, status, error, path }` format reproduced for the errors that Spring handled itself (unknown route, method not allowed, malformed JSON, required parameter missing or wrongly typed), routes of the router compared with the operations of the contract (from 1) | `d2r-http` | to do |
  | 3 | Write routes (settings, archiving, folders, backups, rescan) | `d2r-http` | to do |
  | 4 | Compiled front end served by the backend, assembly and life cycle in `d2r-server` | `d2r-server` | to do |
  | 5 | Contract tests: replay of the `golden/api/` golden files (en / fr), each response also validated against `openapi.yaml`. **Milestone** `cargo xtask verify` | `d2r-server` | to do |

### Step 7: parallel running
- The Java and the Rust run on **copies** of the saves, with two ports.
- A script compares their responses on all the routes (including after an archiving or a backup on a test copy).
- We measure the start-up time, the duration of a scan and the memory.

- **Planned increments** (provisional, adjusted at the start of the step; same cycle and same verifications as in step 2):

  | # | Increment | Crate | State |
  |---|---|---|---|
  | 1 | Java / Rust comparison script on copies of the saves, two ports, all the routes | `outils` | to do |
  | 2 | Comparison after writes (archiving, backup) on test copies | `outils` | to do |
  | 3 | Measurements: start-up, duration of a scan, memory | `outils` | to do |

### Step 8: switch-over and Windows delivery
- Windows installer of the Rust binary (Inno Setup kept, or MSI), without an embedded Java.
- **Licences of the delivered dependencies** (recorded on 2026-12-09): the installer includes the licence texts and notices of the embedded crates (MIT, Apache-2.0, Unicode-3.0, Zlib, ISC, BSD-3-Clause, CDLA-Permissive-2.0), generated by a tool such as `cargo about`, and the Licence section of the README mentions them.
- Carrying over the settings of the existing installation (`settings.json`). The history starts again from zero (§ 6).
- **Launch at logon** (decided on 2026-12-08) instead of the Windows service. The installer registers the program to start with the user's session (`Run` key of `HKCU` or shortcut in the Startup folder) and removes the old WinSW service. The program then runs with the user's account: their SSH keys, their git configuration, their "Saved Games" folder and their network drives are accessible without any particular setting. It stops when the session closes, and only one instance runs at a time.
- **Keeping the service in mind**: nothing in the code must assume an interactive session (no window or dialog box outside the inbound adapters, data paths passed through the configuration and not deduced from the profile). The life cycle (start-up, clean shutdown, stop signal) is isolated in `d2r-server`, so that a "Windows service" adapter (`windows-service` crate) can wrap it later without touching the rest. The data folder remains configurable (`C:\ProgramData\…` for a service, the user's profile for the session).
- Major version (for example 1.0) and removal of the Java backend. The Linux part already disappeared at step 0.
- **Global documentation pass** (user's request, 2026-12-08), at the end of the migration: `README.md`, all of `doc/`, `llm.md`, `CLAUDE.md` and `.claude/agents/` are re-read in full to describe the Rust backend alone. The Java must be removed (Maven commands, JaCoCo, PIT, Spring, ledgers of `backend/`, `backend-*` agents), the architecture rewritten (crates, ports and adapters in place of the Java packages), and the installation, configuration, database (SQLite), tests and gates (`cargo xtask verify` alone), CI and release updated. The copies that have become useless and their synchronisation instructions (`gamedata/` and `rust/testdata/` against `backend/`) must also be removed, and the references to the `EF-` / `RG-` / `ENF-` requirements re-read. The migration plan itself then becomes history.
- **`DETTE` keyword in English** (user's request, 2026-12-08): once the Java is removed, the keyword refused in the ledgers becomes English (for example `DEBT`) in `rust/xtask` (`ledger.rs`, its tests and its messages), in the front-end ledger (header of `frontend/coverage-ledger.txt`; `frontend/scripts/coverage-gate.mjs` does not check the keyword today) and in the headers of `rust/quality/*.txt`, then in `CLAUDE.md` and `doc/development/testing.md`. Until then, it remains `DETTE` everywhere, a rule common to the Java, the front end and the Rust.

### Step 9 (optional): Tauri desktop client
- **Prerequisite**: ergonomics review of the Vue front end ("Interface" track of the [roadmap](../functional/roadmap.md)).
- `d2r-desktop`: native WebView2 window with the Vue front end, system tray (open, back up now, rescan, status, quit), Windows notifications, single instance, launch at logon instead of the service.
- On the front-end side, a single change: the transport of `api.ts` (§ 5).
- Automatic update (decision 8): `tauri-plugin-updater`, signed by a free key pair of the project. `release.yml` publishes the installer and the update manifest (`latest.json`) in the GitHub release, and the application offers the update at start-up or from the system tray.

## 4. The front end during the migration

- **Steps 1 to 8**: no change. The API contract is the same. The whole front end goes through `frontend/src/api.ts` (a single `fetch` client), which eases step 9.
- **Preparation of step 9**, possible right now in TDD on the front-end side: isolate a transport interface in `api.ts`, with `httpTransport` (`fetch`, current) and later `tauriTransport` (`invoke`). The views do not change.

## 5. Tauri: two integration options

| Option | Principle | Advantages | Drawbacks |
|---|---|---|---|
| A. Embedded local HTTP | the Tauri application launches `d2r-http` on `127.0.0.1` (free port), and the window loads the front end from this server | no change to the front end; the API remains available for a browser or scripts | a port open on the machine; two paths (window and browser) to keep consistent |
| B. Tauri commands (`invoke`) | each route becomes a Tauri command that calls the same `d2r-app` use case | no network port, Tauri security (capabilities); faster | `tauriTransport` transport to write on the front-end side; the REST API disappears, unless option A is kept too |

Recommendation: **A first**, which is immediate and changes nothing in the front end. We move to **B** if we want to remove the port. The architecture of § 2 allows both without touching the business logic.

## 6. Data and compatibility

- **`settings.json`**: it is re-read as it is. Same keys, same format: one key per line, non-ASCII escaped. The installers re-read it line by line.
- **`parse-cache.bin`**: it is not carried over. The Rust cache stays in memory and is rebuilt at every start-up (measurement of increment 3b of step 4: 40 ms for 91 files).
- **Database: dropped** (user's decision, 2026-12-09, which replaces that of 2026-12-08: SQLite by default and external database possible). In Java, the H2 database is re-read only for the history of the scans (`/api/scans`) and that of the backups (including the last backup); the full copy of each scan (characters, stashes, items, properties) is re-read nowhere, the application working on the in-memory snapshot. The Rust:
  - no longer copies the scans (EF-BD-01 and RG-BD-01 dropped for the Rust);
  - keeps the two histories, bounded as today (RG-BD-02), through the `HistoryStore` port of `d2r-app`, **one file per use**, arranged by nature in the data folder (user's request, 2026-12-09):
    ```
    <data folder>/               ~/.d2r-save-manager, or C:\ProgramData\D2RSaveManager for the service
      settings.json              settings (unchanged: format and location re-read by the installers)
      known_hosts                fingerprint of the git servers (unchanged)
      history/
        scans.json               history of the scans
        backups.json             history of the backups
    ```
    each file is written into a temporary file in the same folder then renamed; it is independent of the others (an unreadable file gives an empty history and a warning, without touching the others) and can be deleted without risk; a version field at the top lets its format evolve;
  - no longer has `D2R_DB_URL`, a driver or migrations, and the Windows setup loses the choice of the database;
  - the question of the unlisted items kept for the database (potions, empty stacks, `socketed` location, increments 2a and 2c of step 4) disappears with it.
- **History: we start again from zero** (decided on 2026-12-08). The histories of the scans and of the backups of the H2 database are not carried over, and the histories file starts empty. The content of the saves is re-read at the first scan, and the backup folders dated `AAAAMMJJ` stay on the disk. The old H2 database is not deleted by the installer.
- **REST API**: the contract is frozen until step 8. Any change goes first through the specification and the contract.

## 7. Decisions (all taken with the user on 2026-12-08)

1. ~~**Language**~~: decided on 2026-12-08, **Rust**. Tauri is in Rust, and the same core serves the server and the desktop client. The binary is native, without a runtime environment, and the Vue front end is kept. Points of attention: learning curve (ownership, lifetimes, asynchronous code), branch coverage in nightly (decision 2). C# / .NET would have eased the Windows service and the registry, but would have forced us to keep a WebView2 or to redo the interface.
2. ~~**Branch coverage in Rust**~~: decided on 2026-12-08, **the current rule is kept** (100% of lines and branches). A **pinned** nightly toolchain (fixed date, in a `rust-toolchain` dedicated to the measurement) is used only for `cargo llvm-cov --branch`. The build, the ordinary tests, `cargo-mutants` and the delivery use the stable toolchain of `rust-toolchain.toml`. The nightly is updated deliberately, by a commit, when branch measurement reaches stable or when a tool requires it.
3. ~~**Database**~~: decided on 2026-12-08 (SQLite by default, external database possible, SQL Server dropped), then **replaced on 2026-12-09: no more database**, histories of the scans and of the backups in `history/scans.json` and `history/backups.json` (§ 6).
4. ~~**History**~~: decided on 2026-12-08, we start again from zero (§ 6).
5. ~~**Linux**~~: decided on 2026-12-08, direct removal, at the start of the migration (step 0).
6. ~~**Development environment**~~: decided on 2026-12-08, **native Windows** for the Rust (`x86_64-pc-windows-msvc` toolchain, Visual Studio Build Tools). The detection of `D2R.exe`, the Windows paths, the system tray and WebView2 can then be tested for real. Consequences:
   - the Rust repository is built from a Windows folder (for example `C:\dev\D2RSaveManager`): building on `\\wsl$` is slow and unreliable;
   - Claude Code and its agents run in WSL and call `cargo.exe` through interoperability (like `jlink.exe` today), with `wslpath -w` paths (settled on 2026-12-08, at the launch of step 1). They work in the Windows clone `C:\dev\D2RSaveManager` (`/mnt/c/dev/D2RSaveManager`);
   - the CI adds a `windows-latest` job for the Rust;
   - the Java remains developed as today, under WSL, until the switch-over.
7. ~~**Windows service or launch at logon**~~: decided on 2026-12-08, **launch at logon**, from step 8. Returning to a service remains possible (see step 8).
8. ~~**Signing and automatic update**~~: decided on 2026-12-08, **no Authenticode signing** (paid certificate). The executable and the installer are not signed, as today: Windows SmartScreen shows a warning at first launch, and the README explains it. **Automatic update with Tauri, at step 9** (not before): `tauri-plugin-updater` verifies each update with a free key pair generated by the project, without a paid certificate, and the updates are published in the GitHub releases. The private key stays outside the repository: it is provided to `release.yml` by a GitHub secret.

## 8. Other proposed items

- **Tooling** (2026-12-09): CI mutations spread over 4 runners (`cargo xtask verify --without-mutants`, `cargo xtask mutants --shard k/n`, `mutants-check`), delivered; next, reading of the `xtask` arguments by `clap` (`derive`, permitted since `Unicode-3.0` was allowed).
- **Logging**: `tracing`, with the same messages as today, **translated into English** (user decision, 2026-12-09: e.g. the character reread line and the scan summary), and a rolling file in the data folder.
- **Configuration**: a single entry point (settings, then `D2R_*` variables, then defaults), with the same priorities. The configuration is tested without starting the server.
- **Game data**: embedded in the binary (`include_bytes!`) and parsed on first use. Their licences (`LICENSE-*.txt`) remain delivered.
- **Performance**: objectives measured at step 7. Start-up in under a second, full scan and live scan at least as fast as the Java, reduced memory, since there is no JVM any more.
- **Security**: listening on `127.0.0.1` only. With Tauri: strict CSP, capabilities limited to the application's commands, no remote resource.
- **Robustness of writes**: temporary file then rename, and rollback for archiving. These rules will also serve the future binary writer of the item copy (roadmap), designed in § 2 bis in `d2r-save`. The `SaveStore` port is designed from now on to host it.
- **Documentation**: at the switch-over, a Rust "technical" section replaces the Java section ([architecture.md](../technical/architecture.md), [development.md](../development/development.md), [testing.md](../development/testing.md)). The functional specification stays unchanged: it is the contract.
- **Rollback**: until step 8, the `main` branch (Java) remains deliverable. The first Rust version keeps the same data folder, without deleting anything, so that the Java version can be reinstalled if needed.
- **Follow-up**: one checkbox per step, added to the [roadmap](../functional/roadmap.md) once the plan is validated.
