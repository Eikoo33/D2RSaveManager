# Architecture

[← Index](../../llm.md)

How the code is organised, what each crate and module is responsible for, and the scan and backup cycles. The refactorings identified but not started are Backlog tasks of type `refactor` (`backlog task list --type refactor --plain`).

## Hexagonal architecture

The Rust backend (`backend/`, Cargo workspace) separates four zones. Dependencies always point inwards.

| Zone | Crates | What it holds |
|---|---|---|
| the domain | `d2r-game-data`, `d2r-save`, `d2r-core` | computations, no input / output |
| the application | `d2r-app` | the use cases, and the **ports** (traits) through which they reach the outside world |
| inbound adapters | `d2r-http`, and in `d2r-server` the timers and the notification-area icon | the requests from outside |
| outbound adapters | `d2r-infra` | the implementations of the ports |

The adapters are assembled in `d2r-server` by constructor injection.

The crate `d2r-overlay` is outside these zones. It is another process, the overlay above the game. Its pages talk to the backend over HTTP. The overlay itself asks the backend for the settings. The answer holds its shortcut. It also shows that the backend still answers. `d2r-server` starts the overlay. This overlay ends with `d2r-server`. `d2r-server` also sends orders to the overlay, through the pipe of the overlay. The crate reuses the configuration, the logs and the module `overlay_link` of `d2r-server`. No crate depends on it.

**Inbound ports.** There is one trait per inbound adapter:

| Inbound adapter | Inbound port it calls |
|---|---|
| HTTP | `Application` and its command traits |
| timers | `Jobs` |
| notification-area icon, and the overlay that follows the game | `TrayFacade` |

- These ports are defined by the application, in `d2r_app::inbound`.
- They are implemented by its facade, `d2r_app::facade::AppFacade`, which composes the use cases.
- The assembly only chooses the outbound adapters and builds the facade.

The domain knows neither HTTP, nor the files, nor the system.

```
                       inbound adapters (requests from outside)
        ┌───────────────────────┬──────────────────────┬───────────────────────┐
        │ d2r-http (axum)       │ d2r-server: timers   │ d2r-server: icon of   │
        │ /api routes, JSON,    │ scan, live scan,     │ the notification area │
        │ { code, message, … }  │ backups, overlay     │ (open, rescan, back   │
        │ errors                │ with the game        │ up, overlay, quit)    │
        └───────────┬───────────┴──────────┬───────────┴───────────┬───────────┘
                    ▼                      ▼                       ▼
        ┌──────────────────────────────────────────────────────────────────────┐
        │ d2r-app: use cases (scan, list, search, archive, back up, configure, │
        │ histories, item move, favourite lists, export of the data),          │
        │ collection of a game mode + ports (traits) + API DTOs + typed errors │
        └───────────┬──────────────────────────────────────────────┬───────────┘
                    ▼                                              ▼
        ┌──────────────────────────┐            ┌──────────────────────────────┐
        │ d2r-core: pure domain    │            │ d2r-infra: outbound adapters │
        │ statistics, item         │            │ (implement the ports): files,│
        │ description, search,     │            │ settings, histories, move    │
        │ labels, name rules       │            │ buffer and favourite lists   │
        └───────────┬──────────────┘            │ JSON, zip of the data, git   │
                    ▼                           │ process, D2R process, clock, │
                                                │ log file                     │
                                                └──────────────────────────────┘
        ┌──────────────────────────┐
        │ d2r-save: format of the  │     d2r-server assembles everything: configuration,
        │ .d2s / .d2i saves        │     single instance, clean stop, --quit / --open,
        │ (reading; writing        │     two executables (d2r-server.exe, d2r-save-manager.exe)
        │ designed, not written)   │
        └───────────┬──────────────┘     d2r-overlay: a separate process (d2r-overlay.exe), above the game
                    ▼                    tooling: d2r-replay (golden files), xtask (gates, measure, compare)
        ┌──────────────────────────┐
        │ d2r-game-data: tables    │
        │ and texts of the game    │
        │ (also used by d2r-core,  │
        │ d2r-app, d2r-infra and   │
        │ d2r-http)                │
        └──────────────────────────┘
```

Dependencies between the crates of the workspace (the "Depends on" column of the table below):

```mermaid
graph TD
  server["d2r-server"] --> http["d2r-http"]
  server --> infra["d2r-infra"]
  server --> app["d2r-app"]
  server --> core["d2r-core"]
  http --> app
  http --> core
  http --> data["d2r-game-data"]
  infra --> app
  infra --> core
  infra --> data
  app --> core
  app --> save["d2r-save"]
  app --> data
  core --> save
  core --> data
  save --> data
  replay["d2r-replay"] --> http
  xtask["xtask"] --> replay
  overlay["d2r-overlay"] --> server
  overlay --> infra
  overlay --> app
```

The diagram leaves out the dependencies that only the tests use. So `d2r-test-tag` is not in it. Every other crate uses it for its tests. `d2r-server` and `d2r-replay` also use `d2r-game-data` in their tests.

### Crates

| Crate | Zone | Role | Depends on (workspace) | Main external crates |
|---|---|---|---|---|
| `d2r-game-data` | domain | tables and en / fr strings of the game, embedded in the binary. There are the tables that the reading of a save needs. There are also those of the bases, affixes, experience, states, skills, missiles, properties, gems, uniques and sets, runewords and mercenaries. The crate also holds the languages and the kinds of game. Modules: [d2r-game-data modules](#d2r-game-data-modules) | — | `serde`, `serde_json` |
| `d2r-save` | domain | save format without input / output (bytes in, model out): reading of the `.d2s` v97 to v105 and of the `.d2i` (materials and Chronicle tabs included), graft of the bytes of an item for the item move; writing of a whole file designed, not implemented. Modules and fields read: [d2r-save modules](#d2r-save-modules) | `d2r-game-data` | `serde`, `thiserror` |
| `d2r-core` | domain | item description (`DescribedItem`), search (normalisation, query syntax, matching), scan labels, name rules (mules, Windows folder names), placement rules of the item move (free space, equipment), comparison of the copies of an item. Modules: [d2r-core modules](#d2r-core-modules) | `d2r-game-data`, `d2r-save` | `thiserror`, `serde`, `serde_json`, `unicode-normalization` |
| `d2r-app` | application | use cases and their ports, API DTOs, typed errors, fakes for the tests: see [Content of d2r-app](#content-of-d2r-app) below | `d2r-core`, `d2r-game-data`, `d2r-save` | `regex`, `thiserror`, `serde`, `tracing` |
| `d2r-infra` | outbound adapters | file system (`FsSaveStore`, `FsBackupTarget`: temporary file then rename), the Windows Recycle Bin (`RecycleBin`), `settings.json`, histories, move buffer and favourite lists in JSON, git process, D2R process detection, system clock, rolling log file, writers of the inventory export (zip of CSV files, `.xlsx`), the data folder as a whole and the zip of its export (`FsDataFolder`) | `d2r-app`, `d2r-core`, `d2r-game-data` | `jiff`, `process-wrap`, `serde`, `serde_json`, `sysinfo`, `trash`, `zip`, `rust_xlsxwriter` |
| `d2r-http` | inbound adapter | axum router of `/api/*`: parameters, strict JSON bodies, views, HTTP status of each error code, `{ code, message, timestamp }` errors, those of the HTTP layer included (unknown route, method not allowed, refused body, missing parameter); OpenAPI validator (test-only feature) | `d2r-app`, `d2r-core`, `d2r-game-data` | `axum`, `serde`, `serde_json`, `regex`, `serde-saphyr` |
| `d2r-server` | assembly, inbound adapters | configuration, choice of the real outbound adapters and construction of the application facade (`services`), timers of the schedulers, HTTP server and front-end files, single instance, clean stop, `--quit` (named pipe) and `--open`, notification-area icon, start and stop of the overlay, logs; the two executables | `d2r-app`, `d2r-core`, `d2r-http`, `d2r-infra` | `tokio`, `axum`, `tower-http`, `tracing-subscriber`, `tray-icon`, `winit`, `process-wrap` |
| `d2r-overlay` | overlay above the game, a separate process | the executable `d2r-overlay.exe`: logic of the overlay (events, commands, messages of the page, places, addresses), its windows behind a trait, its shortcut, the orders of the icon, the watch of the backend. Modules: [d2r-overlay modules](#d2r-overlay-modules) | `d2r-server`, `d2r-infra`, `d2r-app` (the type of the shortcut) | `tao`, `wry`, `global-hotkey`, `windows`, `serde`, `serde_json`, `thiserror`, `tokio`, `tracing`, `tracing-subscriber` |
| `d2r-replay` | tooling | test bench of the API golden files: replay against a router, normalisations, update mode (`Replay::update`, `D2R_GOLDEN_UPDATE=1`) that rewrites them; also used by `cargo xtask compare` | `d2r-http` | `axum`, `tower` |
| `d2r-test-tag` | tooling | attribute `#[tag(<type>)]`: gives a test its type. Every other crate, `xtask` included, has it as a dev-dependency | — | — |
| `xtask` | tooling | development tasks: `verify` (gates), `test-types`, `mutants` / `mutants-check` (CI shards), `measure`, `compare` | `d2r-replay` | `clap`, `serde_json` |

#### Content of d2r-app

- **Use cases**: scan and `SaveLibrary`, reads and search index, inventory export, archive, backup and git, settings, histories, item move and move buffer, favourite lists, spare copies (`spare`), export of the data of the data folder (`data`).
- **Domain of its own**: the collection of a game mode (`collection`).
- **Their ports**: [Ports of d2r-app](#ports-of-d2r-app).
- **API DTOs**: in the folder of their domain, in files named `<topic>_dto`. The DTOs of the item move and the buffer are in `move_answer` and `buffer_view` of `item_move`. Those of the favourite lists are in `favourites_view` of `favourites`.
- **Typed errors** and their en / fr texts.
- **Module `testing`**, for the tests of the other crates: hand-written fakes, `log_capture` and `bounded_wait`, behind the `testing` feature.

### Architecture rules

- **No logic in the inbound adapters.**
  - A route, a timer or a menu item of the icon calls a use case of `d2r-app` through its inbound port (`d2r_app::inbound`).
  - Any other inbound adapter would call the same use cases.
  - There is one exception, the overlay. `d2r-server` itself decides when to start it and stop it (modules `overlay_control` and `game_follower`). The overlay is another process. No use case knows it. Only its setting and the state of the game come from `d2r-app`.
  - The assembly holds no logic either. The facade of `d2r-app` sequences the use cases (a scan, then its history). Its tests use the fakes of the ports.
- **The API DTOs live in `d2r-app`**, each in the folder of its domain.
  - `d2r-http` only adds the views specific to HTTP and the HTTP status of the errors.
  - These views are:
    - status: `read_queries::snapshot_status` builds its counts and its revision;
    - settings, backup, histories;
    - the character and stash views, whose error becomes a text in the interface language.
  - Every body is a typed `Serialize` struct, no hand-built `serde_json::Value`.
- **The language is a parameter, not a global state.** Each use case receives the languages (`Languages { ui, items }`) as an argument.
- **The [`showMiscItems`](configuration.md#showmiscitems) setting is a parameter too.** This setting lists or hides the miscellaneous items. It is passed as `MiscItems::Hidden` / `Listed` (`d2r_app::scan`).
  - It is an input of the scan, like the languages: `ScanSettings`, and `ScanView { languages, misc_items }` for the scan of one character or shared stash.
  - It is an input of the item move: `MoveService::preview` / `preview_series` / `execute` take it after the saves folder.
  - It is an input of the buffer: `BufferService.misc_items`.
  - The facade reads it from the current settings (`MiscItems::of`).
- **The texts written for the user live in one file per language.** See [Texts of the backend](#texts-of-the-backend) below.
- **The snapshot is immutable.** It is replaced as a whole: `SaveLibrary` holds an `Arc<Snapshot>`. Reads never block a scan. Concurrent accesses share a single scan.
- **Errors are typed** in the domain and the application (`enum`s carrying their data).
  - Their own `Display` is an English text for the logs. It does not repeat the cause that `source()` gives.
  - A log writes an error through `d2r_app::error_chain::ErrorChain`, which follows the chain of sources.
  - `d2r-app` gives each one its error code and its text in the interface language. The trait is `ToErrorReport`. Its implementation is in a file `<topic>_error_reports.rs` of the domain of the error. So every inbound adapter reports it the same way.
  - The inbound adapters only choose the transport form: for HTTP, the HTTP status and `{ code, message, timestamp }`.
  - The only errors an inbound adapter defines are those of its own transport. For HTTP, a wrongly typed query parameter (`d2r-http` `params`).
  - No error of `d2r-app` or `d2r-core` names an HTTP parameter.
- **Input / output stays behind the ports.** The tests of the domain and of the use cases use only hand-written fakes of the ports (no mocking library).
- **Asynchronous code (tokio) is only for the adapters** (HTTP, timers, processes). The domain and the use cases stay synchronous, and the server runs them on blocking threads.
- **The save format is a separate library** (`d2r-save`). It knows neither the application, nor the item description, nor the disk. It receives bytes. It takes the widths of the fields from the codec tables of `d2r-game-data`. Reading or moving files stays in `d2r-infra`.
- **No `unsafe`, except in one module.** System access goes through crates (`sysinfo`, `process-wrap`, `tray-icon`, `winit`, `tokio`) or the standard library.
  - The workspace sets `unsafe_code = forbid`. Every crate inherits it, except `d2r-overlay`.
  - `d2r-overlay` sets `unsafe_code = deny`. Only its module `win32` allows `unsafe`, for the Win32 calls of the windows. A test checks that no other file of the crate holds `unsafe` code.

#### Texts of the backend

- **Files.** One file per language, `d2r-core/translations/<language>.json`, embedded with `include_str!`.
- **Format.** A flat JSON object from a dotted camelCase key (`location.stashTab`) to a whole sentence. Named parameters are written `{number}`. Keys are sorted.
- **Lookup.** The code looks a text up with `d2r_core::translations::text(language, key)` or `text_with(language, key, &[("number", &n)])`. The key is written as a literal. The substitution is single-pass: a value is never read again for parameters.
- **Counted texts.** A text that agrees with a count has two keys. The plural is under `<key>`, the singular under `<key>One`.
  - `text_counted(language, key, count, values)` chooses between them, then substitutes like `text_with`.
  - It reads `<key>One` when `Language::is_singular(count)` is true. That is the case for 1 in English, and for 0 and 1 in French. This is the rule of `tCount` on the front end.
  - It does not insert the count. A text that shows the count takes it as a parameter.
  - The caller writes only the plural key as a literal.
- **No fallback.** A missing key or parameter value panics. Such a panic is a bug, caught by the tests and by the 100% coverage. The tests check that every language has the keys and the parameters of English, and that `crates/*/src` uses every key. The code reaches a singular key `<key>One` only by passing its plural key to `text_counted`. The tests check that the singular key exists in every language, with the parameters of the plural.
- **Adding a language.** The matches are exhaustive, so the compiler asks for each of these:
  1. a `Language` variant listed in `Language::ALL` (with its `key` and its arm of `is_singular`);
  2. its file registered in `translations::file`;
  3. a column of the game string tables read by `string_table::Entry` / `Entry::text`.

  The golden tests loop over `Language::ALL`. The whole procedure, backend and front end: [new-language.md](../procedures/new-language.md).
- **Not in these files**: the game's own texts (`string_table` and the tables), the logs, and the startup errors of `config.rs` (English, in the code).
- **Every text of the backend is there**:

  | Module | Texts |
  |---|---|
  | `scan_labels` | scan labels, the categories |
  | `describe` | the qualities and monster name |
  | `tray` | the notification-area menu |
  | `snapshot` | the root folder label |
  | `backup` | the backup triggers and errors |
  | `git_sync`, `settings::default_git_message` | the git messages and the default commit message |
  | `error_messages` | the save reading errors |
  | `<topic>_error_reports` of each domain | the typed errors of that domain |

- **Spacing of composed messages.** The English spacing (`{file}: {reason}`) is in `en.json`, the French one (`{file} : {reason}`) in `fr.json`.
- **Texts without words stay in the code**: `{path}: {reason}` of a store failure, `HC` / `SC`, `?`.

## Tree

The tree gives the layout of the folders. The modules of each crate, and what each does, are in the tables of the sub-sections that follow it.

```
backend/
  Cargo.toml                workspace: version, edition 2024, licence, unsafe_code = forbid (d2r-overlay apart),
                            profile `mutants`
  rust-toolchain.toml       stable toolchain; rust-toolchain-coverage.toml: pinned nightly for the coverage only
  deny.toml, about.toml, about.hbs   allowed licences (cargo deny), licence notice of the installer (cargo about)
  quality/                  ledgers of the gates (coverage-ledger.txt, mutants-survivors.txt, app-layers-ledger.txt) and
                            layers of the modules of d2r-app (app-layers.txt), see testing.md
  .cargo/config.toml        alias `cargo xtask` (run --package xtask)
  .cargo/mutants.toml       mutation scope of cargo-mutants
  testdata/                 reference saves, golden files (golden/README.md: format, update mode) and copy of the OpenAPI contract read by the tests
  crates/
    d2r-game-data/ tables and texts of the game, languages, kinds of game          → d2r-game-data modules
      donnees/codec/          embedded tables: <97|99|105>/ read the saves (105/ is Reign of the Warlock),
                              105-expansion/ the same five tables of the Expansion
      donnees/excel/          embedded tables, one folder per kind of game: reign-of-the-warlock/, expansion/
      donnees/strings/        embedded texts of the game
    d2r-save/     save format, without I/O (bytes in, model out)                  → d2r-save modules
    d2r-core/     pure domain: item description, search, labels,
                  name rules, placement, statistics                                → d2r-core modules
      src/describe/           description of an item
      src/placement/          free space, equipment and attributes of the item move
      src/statistics/         statistics of a wearer (skills, passives, passive_lines, passive_chances, auras, timed_skills, skill_bonuses, with_skills, two_weapons, usable_skills,
                              button_choice, mercenary_skills, selected_skill, attacker, shapes, shares, shield_and_boots, spell_damage, lasting_damage, defense, attack, damage, advanced)
      donnees/collection/     lists kept by hand of what only exists in one kind of game
      translations/           en.json and fr.json, texts of the backend
    d2r-app/      use cases and ports, one folder per domain (a parent file such as scan.rs
                  holds the use case and declares the submodules of its folder)   → d2r-app modules
      src/ (root)             facade, inbound ports, save files, save store, folder opener and game process ports,
                              write lock, errors, exclusive works, storage layout, testing
      src/facade/             the facade, one file per inbound port it implements, and its tests
      src/scan/               scan, snapshot, library, reads and search, history of the scans, item ids and numbering, and their API DTOs
      src/archive/            archive of the characters: its API DTO and the texts of its errors
      src/backup/             backup, restore, git, history of the backups, and their API DTOs
      src/history/            what the histories share: their port, their page
      src/item_move/          item move and move buffer, and their API DTOs
      src/export/             inventory export and its API DTO
      src/spare/              copies that you do not need, copies better than the worn ones, and their API DTOs
      src/favourites/         favourite lists and their API DTOs
      src/collection/         collection of the items found, per game mode, the port of its backups and their restore, the dated collection, its trophies and their port, and their API DTOs
      src/data/               export and import of the data of the data folder, and the API DTOs of the import
      src/settings/           settings
      src/logs/               format of the log lines, reading of the logs and its API DTOs
      src/time/               clock, instants and durations
    d2r-infra/    outbound adapters                                                → d2r-infra modules
    d2r-http/     inbound HTTP adapter (axum Router)                               → d2r-http modules
    d2r-server/   assembly and life cycle                                          → d2r-server modules
      icons/                  d2r-save-manager.ico, tray-32.rgba (written by installer/windows/make_icon.py)
    d2r-overlay/  overlay above the game: logic, windows, executable               → d2r-overlay modules
    d2r-replay/   test bench of the API golden files                               → d2r-replay and xtask
    d2r-test-tag/ attribute that gives a test its type                             → d2r-replay and xtask
  xtask/          development tasks                                                → d2r-replay and xtask

frontend/src/
  main.ts           entry point: mounts App.vue (tabs, banners, header) and imports style.css then textures.css.
                    It also starts followLastInput()
                    (global styles, see ui-design.md)
  overlay.ts        entry point of the page of the overlay (overlay.html). It mounts OverlayApp and imports the same two
                    style sheets (see frontend.md, Page of the overlay)
  overlayViews.ts   viewOf(): reads the view of a window of the overlay in the hash of its address. CardId: names a card
                    by the key of a row, and by a copy when there is one. The CardId of d2r-overlay is a number.
                    referenceId(), isReference(), catalogueKeyOf(): the key of the card of an item without a
                    copy to show.
                    copiesId(), copiesOf(): the name of a list of copies, which holds the key of the row and the text
                    of the search
  overlayShell.ts   bridge between a page of the overlay and its window. sendToShell() posts a message.
                    followShell() opens window.overlayShell.receive(), the entry point of the shell
  overlayOrders.ts  receiveOrder(): does what an order of the shell asks. The order opacity calls
                    applyOverlayOpacity(). panelOpen: whether the panel is open.
                    openCopiesList: the open list of copies. copyKey: the last key of the panel for this list. Used by
                    overlayShell.ts, overlayFakeShell.ts, OverlayBand, OverlayCard, OverlayReferenceCard,
                    OverlayCardActions, OverlayCopyCount, OverlayCopiesList, OverlaySearch and overlayCards.ts
  overlayCards.ts   openCard(), closeOpenedCard(): send the messages that open and close a card. closeCopiesList(): sends
                    the one that closes the list of the copies. isOpened(): whether a row has opened this card. Used by
                    OverlaySearch and OverlayListRow
  overlayPanelView.ts  what the panel of the overlay shows: the open tab, the part of the view Mules, the size looked for on
                    the mules, the part of the view Lists, the chosen favourite list. showRoom() opens the free room.
                    showSpare() opens the spare copies. showLists() opens a part of the view Lists
  overlayList.ts    useOverlayList(): reads a list of the overlay again when another window may have changed it. It
                    also keeps the refusal of an action. Used by OverlayFavourites, OverlayBuffer and OverlaySpare
  overlayFakeShell.ts  stand-in for the windows of the overlay in an ordinary browser. It holds what is open and does
                    what each message asks. Used by overlayShell.ts and OverlayStage
  overlayItemCopies.ts  useItemCopies(): reads the copies of a row, and finds the one that a card describes. A text of
                    the search can limit these copies. It also finds the copy that a pair compares. Used by OverlayCard, OverlayCopiesList and OverlayReferenceCard
  overlaySearch.ts  search of the overlay: text, filter, chosen line, results, entries of the catalogue, why a search
                    failed. The page keeps them until it closes. searchOverlay() searches. QUICK_FILTERS: what each
                    filter asks. listFilter(): the text that filters the views Mules and Lists
  overlayRecent.ts  recent searches of the overlay, kept in localStorage. rememberSearch() adds one
  overlayCommands.ts  commands of the overlay typed after "/": their list, and what /backup and /scan asked. It also
                    reads the size typed after /room
  overlayOpacity.ts applyOverlayOpacity(): turns a percentage into --overlay-opacity, the opacity of the
                    surfaces of the overlay
  overlayShortcut.ts  shortcutOf(): writes the shortcut of the overlay from the keys pressed. shortcutState: the
                    shortcut that works and the one refused. The overlay tells both. Used by OverlayShortcut
  overlayHeight.ts  usePostedHeight(): tells the window of the overlay the height of its surface. Used by
                    OverlayPanel, OverlaySettings, OverlayCard, OverlayCopiesList and OverlayReferenceCard
  overlayMove.ts    moveWindow(): tells the window of a card how far the pointer drags its head. Used by OverlayCard
                    and OverlayReferenceCard
  style.css         global styles: the two fonts (@font-face), the variables, the zoom of the page and the shared classes.
                    The shared classes style the windows, the panels, the blocks of an item card, what floats, the tabs and
                    the marks of the items (see frontend.md, Global styles)
  textures.css      texture layer, read right after style.css: stone, worn metal, ornament band and gold strip on
                    the page, the header, the windows, the title strips, the buttons, the grids of items, the
                    floating cards, the dividers and the surfaces of the overlay (see frontend.md, Texture layer)
  assets/fonts/     the fonts shipped with the application, each with its licence.
                    Titles and tabs: cinzel-var.ttf and cinzel-OFL.txt.
                    Text and numbers: sourcesans3-var.ttf and sourcesans3-OFL.txt
  assets/frame.svg  gold frame of the windows and of the dialogs; border-image cuts it in 9 slices (style.css)
  assets/gold.png   picture of the gold, shown by GoldLine
  assets/textures/  the seven tiles of textures.css, all under CC0 1.0 (sources in ui-design.md, Textures):
                    stone-page.webp, stone-window.webp, stone-button.webp, metal-worn.webp, gold-trim.webp,
                    band-ornament.webp and cell-slot.png
  api.ts            TypeScript types of the DTOs + REST client
  store.ts          global state: status, offline, revision, toasts, navigate/openOwner, openFavourites(item?, list?) (opens
                    Transfer › Favourites on the lists of an item, and on the list named. ItemFavourites gives the item,
                    ItemFavouriteLists gives the item and the list), muleRegex()/isMule()
  views.ts          views: the file of each view loaded on demand, as an import(). These views are the six tabs and the
                    character sheet
  onDemand.ts       onDemand(): component of a view loaded on demand. It shows "Loading…" after 200 ms, and an error when
                    the load fails. Used by App and CharactersView (see frontend.md, Views loaded on demand)
  gameMode.ts       modeName(): the name of a game mode. sameMode(): whether two modes are the same.
                    noSaveInMode: the text of the empty lists when the mode shown has no save
  i18n.ts           LANGUAGES (single list of the languages, Lang type), t(), tCount(), tItem(), tItemCount(),
                    formatNumber, formatDate, formatDay (a calendar day YYYY-MM-DD), formatDayOf,
                    formatTime and formatHour (local day and time of an instant)…
  locales/          one file per language (en.ts: reference of the keys, fr.ts): name, locale, dictionary, search
                    examples, size units
  itemIcons.ts      real images by item code: runes, gems, materials (assets/items), charms, rings, amulets and
                    jewels by image variant or by unique (assets/charms, assets/jewelry + index.json), own image
                    of uniques and set pieces (assets/uniques + index.json), base items (assets/bases + index.json)
  itemTypeIcons.ts  icon of an item type: real image (itemIcons.ts) or SVG category pictogram; recordIcon() for a read item, shared by ItemGrid and EquipmentDoll
  sharedIcons.ts    drawings of icons shown by several components: the bin (BinIcon, ButtonIcon) and the crossed arrows of
                    the active characters (FolderSidebar, ButtonIcon)
  itemBadges.ts     status icons: the statistics chosen by the backend (`DescribedItem.badges`), one drawing per `BadgeStat` (`STAT_BADGES`, vue-tsc refuses a missing one), then ethereal and sockets, decided here. Each one has its meaning in short words, except the skill tree
  itemFilters.ts    filters of the Items tab. NO_FILTER: the empty filters. useReferenceValues(): every value the
                    filters can take in the saves. withReference(): these values with the numbers of the last search,
                    0 included. Shared by ItemsView and ItemFilters
  copyDifferences.ts  copyDifferences(): compares the lines (defense, properties) of the copies of a group. It gives,
                    for each copy, the lines that are not the same on every copy. Used by ItemsView
  itemGroups.ts     groupBase(): base shared by the copies of a group. groupOwners(): its first three owners and the
                    number of the other ones. Shared by ItemsView and OverlayResult. groupKey(): key of the row of the
                    search that holds an item. It follows the rule of the backend. Used by OverlayListRow
  classIcons.ts     images and tints of the classes, by class identifier
  characterName.ts  nameSize(): step of the size of a character name, by its length. Used by CharacterCard and
                    CharacterRow
  skillIcons.ts     skillIcon(): image of a skill (assets/skills, file = skill identifier in lower case without
                    spaces), the variant icon of the mercenary card. skillPaths(): pictogram of a skill without an image
                    (Attack and the throws). Used by SkillPicture
  skillKeys.ts      skillKey(): selection key of a skill of the Skills tab (tree-, item- or aura-<id>)
  questIcons.ts     questIcon(): image of a quest (assets/quests, file = API quest id a1q1 … a5q6), Quests tab
  freeSpace.ts      freeSpace(): free and taken cells of a character (inventory + personal stash), and number of items
                    of each size that still fit. gridSpace(): free cells of one grid. stashSpace(): free cells of each
                    normal tab of a shared stash, and their total (Transfer tab). freeCellsText(): sentence that gives a number of free cells.
                    sizeText(): a size as the interface writes it
  muleRooms.ts      free room of every mule of the game mode shown, archives included. It reads a few sheets at a time. It keeps
                    what it has read until the saves change. followMuleRooms(): reads while a view shows the rooms. Used by
                    OverlayRooms
  spareCopies.ts    spare copies, and copies better than a worn one. followSpareCopies(): reads them while a view shows them.
                    comparedValues(): the values that tell the copies of an item apart. differentValues(): those that differ
                    between two copies. spareToBuffer(): puts the spare copies shown in the buffer. shownSpare, shownBetter: the rows that a text finds. outcomeLines(): the lines that tell the result of spareToBuffer(). Used by
                    SpareView, OverlaySpareList, OverlaySpare, SpareValues, SpareOutcome and cardPair.ts
  cardPair.ts       two copies of an item compared line by line. ROW_SIDES: the words and the colours of both copies, in a
                    row and on the cards. cardPair(): both cards, their gaps, and the rows of the grid they share.
                    isPair(): whether the bands of both cards are still true. Used by SpareView, SpareValues,
                    ComparedCards, OverlayCard and overlayViews.ts
  shownOwners.ts    owners shown in the Transfer tab, remembered in the browser per game mode and per side:
                    shownOwner(), rememberOwner(). Used by MoveView
  auraChoice.ts     auras that count for a character, remembered in the browser per game mode and per character:
                    auraChoice(), switchAura(). countedAuras() and aurasParameter() give the auras
                    that count, as a set then as a text. Used by AuraChoice
  skillChoice.ts    the choices of a user for a character: skills of the two buttons, attack skill of the mercenary.
                    The browser remembers them:
                    skillChoice(), chooseSkill(), hasChosenSkills(), backToSavedSkills(), chooseMercenarySkill()
  timedSkillChoice.ts skills with a duration that the user says are active, remembered in the browser per game mode and
                    per character: timedSkillChoice(), switchTimedSkill(), forgetTimedSkills().
                    timedSkillsParameter() writes them for the request. timedSkillGroups() puts together the skills
                    that exclude each other. Used by TimedSkillChoice and CharacterDetail
  skillCards.ts     cards of the Skills block: characterSkillCards() makes those of the two buttons of a character, with the
                    groups of their menu. itemAuraCards() makes those of the auras of its items.
                    mercenarySkillCards() makes those of a mercenary
  skillRows.ts      rows of the values of a skill, with their text and their colour: cardSections() for its card
                    (SelectedSkillCard), summaryRows() for the summary of the Overview (OverviewSummary)
  statTone.ts       colours of the values of a wearer: change() (raised, lowered), capped(). Shared by StatsPanel and
                    OverviewSummary
  damageText.ts     text, colour and name of a damage: damageValue(), damageColor(), damageName(). Shared by StatsPanel,
                    StatSources and skillRows.ts. isEnchanted() tells whether Enchant is active, which gives its
                    colour to the damages that count it. attackDamage() gives the damage of the normal attack, whose
                    colour the skills of COLORED_BY_ATTACK take
  storedChoice.ts   reads and writes the choices of auraChoice.ts, skillChoice.ts and timedSkillChoice.ts in the browser, per game
                    mode and per character
  collapsedGroups.ts collapsed groups of a sheet (useCollapsedGroups): localStorage key and defaults, groups opened by force, all expanded during a search, all replaced at once (setCollapsed); shared by CharacterDetail, StashDetail and CollectionWall
  listKeys.ts       up / down arrows on a list of items or of other lines (useListKeys): previous or next one selected, row scrolled into view. Without a selection, the arrows can go on from a position given by the view. Shared by SheetItems, ItemsView and OverlayPanel. useListSteps: the same moves without a key event, for OverlayCopiesList
  pagedHistory.ts   paged history read from the API (usePagedHistory): current page, size kept in localStorage, back to the last page when the current one became empty, late answer or failure of an older request dropped; shared by backups.ts (history of the Backups tab) and scans.ts (history of the Scans tab)
  polling.ts        periodic refresh of a kept-alive view (usePolling): load on mount, refresh every 5 s, stopped while deactivated; shared by BackupView and ScansView
  statusPolling.ts  regular reading of the status (useStatusPolling). It reads the settings again when their version
                    changed. It raises store.revision when the saves changed. Shared by App and OverlayApp
  backups.ts        state of the backups shared by the windows of the Backups tab: the last BackupOverview read, the paged history of the runs, the count of the runs seen to end. readBackups() (state and history, called by BackupView), runBackup(), keepOverview(), copyDay() (the day of a dated backup in full, in the interface locale), nothingCopied(), causes(), triggerLabel(). readBackups() drops the late answer or failure of an outdated read
  scans.ts          state of the scans shared by the parts of the Scans tab: the paged history, its filter kept in localStorage, the last scan, the owners that the Characters tab can open. readScans(), refreshScans(), setHideUnchanged() (filter that hides the unchanged scans, called by ScanHistory), readOwners() (called by ScansView), scanNow() (immediate scan, called by ScanState and App), triggerLabel(), contentRead(). readOwners() drops the late answer of an older read
  copiesLoading.ts  copies of an item under its card (useCopiesLoading): request key, reload on a new key and on each
                    revision, late answer dropped, failure shown as an error toast; shared by UniquePanel and RunewordPanel
  setInfo.ts        pieces of a set and their owners (useSetInfo). It keeps one answer per set until the next
                    revision. It drops the answer of a request that a newer one or a new revision replaced. It
                    gives a failure to the caller. ownedPieces() counts the pieces owned. Shared by SetPanel,
                    OverlayCard and OverlayCardSet
  cardTabs.ts       useCardTabs(): open tab of the card of an item. CardTab: what a tab shows, the copies, the rolls
                    or the set. Used by ItemCardColumn and OverlayCard. lastCardTab: tab chosen last on a card of the
                    application, for the next card
  rolls.ts          rollLines(): the rolls of an item, the values that the game picked in a range. For
                    each one: its text, its value, its range and its place in this range. Used by RollsList.
                    textOf(): the line of the item that holds a roll. spareCopies.ts uses it too
  dropdown.ts       home-made drop-down (useDropdown): open state, closed by a click outside its root element or by Escape. It leaves Escape alone when a window above the list is open, or when the focus is in the list itself or in another floating element. A toast does not count. The component of the list closes the list that has the focus. Shared by SizeSelect, ExportMenu, FavouriteButtons, MoveSelectionBar, OverlayCardActions, CollectionProgressChart and SelectedSkillCard
  escape.ts         what Escape may have to close first: openWindows() (the open windows, with or without the focus) and
                    floatingAround() (the window or the floating element around the target, a toast excepted).
                    inFilledSearch(): true when the target is a search field that holds a text. This field goes first.
                    emptiesSearch(): empties this field on Escape, whatever the browser does with the key.
                    useTabEscape(): Escape on a tab when nothing else uses the key (CharactersView, ItemsView).
                    provideSheetParts() and useSheetPart(): the parts of a sheet that Escape closes with its cards
                    (SheetItems, SourcedValue). Also used by dropdown.ts, floatingCards.ts and sheetCards.ts
  dialogs.ts        dialog state read by DialogHost (confirmDialog, alertDialog, promptDialog), folderLabel(), and the
                    character moves and folder creation that go through these dialogs (moveCharacters, createFolderInteractive)
  focusTrap.ts      trapFocus(): keeps the keyboard focus in the window on top. Tab and Shift+Tab stay inside.
                    When the window closes, the focus goes back to the element that had it. Called by PopWindow,
                    FavouriteListMenu and SkillMenu
  lastInput.ts      followLastInput(): marks the page with data-pointer-focus while a press of the pointer moved the focus
                    last, until Tab. The checkboxes shown on hover read this mark in style.css. Called by main.ts
  draggableCard.ts  useDraggableCard(): the pointer moves a floating card by its top band. The card stays inside the window
                    and inside the part of the page that scrolls. A card that grows stays inside too (ResizeObserver).
                    The move takes the zoom of the page into account. Shared by ItemCardColumn, CollectionEntryDetail and
                    CollectionReferenceCard.
                    visibleRoom(): the part of the page where a card can be seen. cssZoom(): the zoom of the page.
                    Both are shared with floatingPlace.ts
  floatingPlace.ts  floatingPlace(): place where a floating card opens, beside its anchor or above a window, off
                    the places taken.
                    raisedPlace(): higher place of an open card that grows. measureFloating(): reads in the page the
                    measures that these two functions need
  floatingCards.ts  useFloatingCards(): the floating cards of a page. It handles the pin, the fold, the limit
                    (setting maxFloatingCards), the front card and the focus. The cross, Escape or a click outside
                    closes a card. The cards stay after a new read. A card that grows goes up. A card follows an item
                    that its page moves. On a page that never scrolls as a whole, the card stays in the window.
                    Used by sheetCards.ts, by CollectionWall and by hoverCards.ts
  sheetCards.ts     useSheetCards(): the item cards of a sheet and its chosen item. The tabs of the sheet share them.
                    The cards float over the tabs that draw the items. They are docked on the Items tab.
                    Escape closes at once all that is open in the sheet.
                    Built on useFloatingCards(). Shared by CharacterDetail and StashDetail
  hoverCards.ts     useHoverCards(): the floating cards of the hovered items, built on useFloatingCards().
                    hover() alone decides whether a card opens. After a new read, refresh() shows
                    each item as the page gives it, and closes the card of an item that is gone.
                    justMoved(): names the items just moved. Hovering one opens no card until the pointer
                    has been on it and has left it, or has been on another item. A card already open stays open.
                    MoveView and ItemMoveDialog call it.
                    useHoverCards() is used by MoveView, FavouritesView and SpareView
  cardAutoClose.ts  useCardAutoClose(): closes a card 0.5 second after the pointer and the keyboard focus have left
                    its item and the card. A pinned card stays. Used by hoverCards.ts
  keptScroll.ts     keepScroll(), putBackScroll(), forgetScroll(): keep, put back and forget the scroll positions of
                    a tab behind another one. An element can say what it shows in data-shows. Used by App
  nearEnd.ts        useNearEnd(): loads the next rows of a list when its end is near. Used by ItemsView
  wholeRows.ts      useWholeRows(): number of rows that a list shows whole in its height, for a list that does not
                    scroll. Used by CollectionStats for the last finds
  rereadItem.ts     rereadItem(): finds an item again in a new read of its owner. It looks for the game identifier of
                    the item, otherwise for its place and its content. Used by sheetCards.ts and MoveView after a scan
  weaponSets.ts     weaponSetOptions(): the two views (I, II) of the choice of the weapon set, for ViewSelector.
                    CharacterLayout and CharacterDetail share it.
                    withSet() writes a text with its set. Used by ownerLabel.ts and levelInSet().
                    levelInSet() gives a level with its set. Used by AuraChoice and TimedSkillChoice
  updateCheck.ts    new version (EF-ETAT-04): comparison of versions, latest release read from the GitHub API (null on any
                    error, never for a beta), version ignored kept in localStorage (d2r.dismissedVersion).
                    checkForUpdate() keeps the result for the page. newerRelease and versionState read it. Shared by
                    UpdateBanner, AboutDialog and App
  links.ts          REPOSITORY: address of the GitHub repository. USER_GUIDE: link that downloads the user guide.
                    Used by AboutDialog and App
  components/       the views, one folder per screen, see "Front-end components" below. The rule that chooses the
                    folder of a component is in frontend.md, Folders of the components
    shell/             the application itself: choice of the game mode, About window, new version banner
    characters/        Characters tab
    character-sheet/   sheet of a character. wearer.css: layout of the doll and of the statistics blocks of the
                       Character and Mercenary tabs, loaded by SheetCharacter and SheetMercenary
      skills/          Skills tab of the sheet
      statistics/      statistics of the sheet and detail of a value
    stash/             sheet of a shared stash
    items/             Items tab. itemRow.css: the columns of a row of the results, shared by ItemsView and
                       ItemResultRow
    collection/        Collection tab
    transfer/          Transfer tab: the tab itself
      move/            Move sub-tab
      favourites/      Favourites sub-tab
      spare/           Sort out sub-tab
    backups/           Backups tab
    scans/             Scans tab
    settings/          Settings window
    overlay/           overlay above the game, page overlay.html. Style sheets shared by several components:
                       overlayCardPart.css: the content of a tab of a card of the overlay, shared by OverlayCard,
                       OverlayCardSet, OverlayCopiesList and OverlayReferenceCard.
                       overlayChip.css: the small buttons of a choice.
                       overlayListPart.css: the parts of the views Lists and Mules
    common/            what several screens share, and the general parts
      owner/           characters and shared stashes: rows, names, folders, badges
      item-card/       card of an item and its blocks. itemText.css: the text of an item, shared by ItemTooltip and
                       ReferenceItemText
      item-layout/     grids, dolls and layouts of items
      item-list/       list of items; marks, icons and buttons of an item
      item-move/       move of the picked items
  selection.ts      items picked for the item move (ordered, kept across sheets)
  itemDrag.ts       start of the drag of an item (its id as text/plain, effect move); startRecordDrag() for a read item, shared by ItemGrid and EquipmentDoll
  searchText.ts     normalizeSearchText(): text as the filters compare it (no accents nor other marks, lower case, straight apostrophes, no-break spaces as spaces, ligatures as two letters), used by nameFilter() and itemMatch.ts. plainText(): the same, but it leaves the ligatures as they are. It follows normalize() of the backend. nameFilter(): tells whether a name holds the text typed, shared by CharactersView and collectionWall.ts
  itemMatch.ts      itemFilter(): tells whether an item matches the text of a filter (name, base, properties), shared by SheetItems and StashStacks. leftOut(): ids of the items that this filter leaves out. CharacterLayout and StashOverview dim them
  itemPlace.ts      itemPlace(): place of an item in its group (slot of a worn item, column and row in a grid), on the rows of SheetItems
  ownerLabel.ts     ownerLabel(): name of an owner in the owner lists (followed by its folder when archived), shared by ItemMoveDialog, OwnerPicker, OwnerTitle, MoveView and BufferPanel
                    slotName(): name of an equipment slot, shared by itemPlace.ts and locationLabel()
                    recordOwner(): owner of a read item (or last place of a favourite), shared by FavouritesPanel, FavouriteEntries, ItemMoveDialog and recordPlace()
                    recordPlace(): "owner · place" of a read item, shared by ItemSearchPicker and notFoundText()
                    notFoundText(): "Not found", with the last place where a scan found the favourite. Used by FavouriteEntries
  bufferPlace.ts    bufferPlace(): owner and place of an item of the buffer, from the characters and the shared stashes read
                    by the page; type ItemPlace, where an item is as its card shows it. Shared by BufferPanel, MoveView
                    and ItemCardColumn
  moveUndo.ts       offerUndo(): message of the last drop, with its button "Undo", for ten seconds. withdrawUndo() takes it
                    away, as does any newer message. Used by MoveView; ItemMoveDialog withdraws the offer
  answerOrder.ts    createAnswerOrder(): tells whether the answer of a reading is older than what is shown. Used by
                    moveBuffer.ts, favourites.ts, spareCopies.ts and foundItems.ts
  foundItems.ts     items that the text of a field finds, to filter a list. followFoundItems(): asks the backend while the
                    view shows. isFound(), emptyText(). Used by spareCopies.ts, SpareView, OverlaySpareList, OverlaySpare,
                    OverlayBetter, OverlayFavourites and OverlayBuffer
  moveBuffer.ts     state and actions of the move buffer (entries, accumulated messages); showBuffer() applies a
                    buffer view (routes of the buffer, or favourites put in the buffer)
  favourites.ts     favourite lists shared by every view that shows them (TASK-26): followFavourites() (read when
                    the first view mounts, then once per store.revision while one is open), listNames()/listsOf(),
                    itemCount() (text of the number of items of a list),
                    actions of the rows and of the pick bar (error toasts), of the favourites views and of the card of
                    the overlay (refusals thrown), favouritesToBuffer() (puts the chosen items of a list in the buffer,
                    shows the new buffer, and gives what became of each item), outcomeParts() (the outcomes to write)
  favouriteTicks.ts useFavouriteTicks(): items ticked in the favourite list that a place shows, their sending to the
                    buffer, and the texts of the button that sends them. Shared by FavouriteEntries and FavouritesPanel
  refusal.ts        keepRefusal(): runs an action and keeps the message of its refusal, which its window shows.
                    Shared by FavouriteLists, FavouriteEntries, OverlayCardActions and OverlaySettings
  collection.ts     collection of the game mode shown, for the Collection tab (TASK-25, TASK-86).
                    followCollection(): reads at each showing of the tab, then at each store.revision or change of
                    the mode shown while the tab is shown. It reads the dated collection and the trophies, then
                    the collection chosen. A read that brings novelties clears them, never for a trophy.
                    chooseCollection(): global, dated or trophy. Also startDatedCollection(),
                    deleteDatedCollection(), restoreCollection(), markCollectionSeen(), collectionPercent().
                    collectionOptions(): the lines of the list of the collections. shownCollectionLabel(): the
                    label of the one shown
  dataImport.ts     importData(): import of a zip of the data (POST /api/data/import), then, after an import that
                    wrote (success, or DATA_IMPORT_WRITE_FAILED), a new read of the settings (reloadConfig of
                    config.ts), of the status and of every view that follows store.revision (changed())
  collectionChart.ts  scales and paths of the progress chart of the collection (CollectionProgressChart): chartPoints()
                    (real time scale on x, 0 to the total on y), stepLine(), stepArea(). foundSince(): number of
                    finds of a period, for the pace of the finds. PACE_DAYS: the periods
  collectionWall.ts the wall of the Collection tab (TASK-25): filterGroups() (the tree reduced to the entries a filter
                    keeps), filterByName() (the tree reduced to the entries whose name holds a text), groupCount() (the
                    number of the heading of a group under a filter), findFound() (a found entry by its key, at any
                    depth), findMissing() (the same for a missing one), hasReference() (the game tables describe the
                    entry), parentPaths() (the groups that hold an entry), entryTone() (quality class of the name of
                    an entry), groupCopies() (the copies socketed in the same item on one line of the card), shared by
                    CollectionWall, CollectionTile, CollectionEntryDetail, CollectionReferenceCard, CollectionStats and
                    OverlayEntry
  dollSlots.ts      slots and sizes of the equipment dolls (character 8×7, mercenary 6×5), shared by CharacterLayout and ItemMoveDialog
  hiddenItems.ts    unservedCells(): hidden cells that are not those of a served hidden item (drawn as an item), shared by CharacterLayout, StashGrids and ItemMoveDialog
  charmTones.ts     colour of a charm source in the compositions (charm, Hellfire Torch, Annihilus): provided by CharacterDetail (provideSourceTones), read by StatSources and SkillsSummary (useSourceTone)
  *.test.ts         Vitest tests next to the module under test (freeSpace.test.ts, store.test.ts…)
  style.test.ts, localStyles.test.ts, windows.test.ts, screen.test.ts, textures.test.ts
                    guard tests of the graphic base (see testing.md). They read style.css, textures.css and the
                    components as text.
                    style.test.ts: palette, fonts, frames, buttons, tabs and marks.
                    localStyles.test.ts: local colours, corners and fonts of each component. No size in a hover.
                    windows.test.ts: windows and side windows of each tab.
                    screen.test.ts: zoom of the page.
                    textures.test.ts: tiles, textured elements, surfaces without a texture, buttons without a plate
  statValues.fixture.ts  test data shared by the tests (statistics of a wearer), not part of the application
  backups.fixture.ts     test data shared by the tests of the Backups tab (a state of the backups, a run, a page of the history), not part of the application
  intersectionObserver.fixture.ts  stubIntersectionObserver(): the IntersectionObserver of the tests, which happy-dom never calls. Not part of the application
  resizeObserver.fixture.ts  stubResizeObserver(): the ResizeObserver of the tests, which happy-dom never calls. Not part of the application
  intersectionObserver.fixture.ts  stubIntersectionObserver(): the IntersectionObserver of the tests, which happy-dom does not have. Not part of the application
  stashSheet.fixture.ts  test data shared by the tests of the shared stash sheet (a stash, its items, the opened sheet), not part of the application
  selectedSkills.fixture.ts  test data shared by the tests of the Skills block (usable skills, buttons, values), not part of the application
  favourites.fixture.ts  test data shared by the tests of the Favourites sub-tab, of ItemFavourites and of TransferView (entries, lists, their view, a page of results), not part of the application
  spare.fixture.ts       test data shared by the tests of the spare copies (copies of an item, an answer of api.spare), not part of the application
  referenceItem.fixture.ts  test data shared by the tests of the reference items (items described from the game tables), not part of the application
  monotonicClock.fixture.ts  monotonic(): a clock that never goes back. Not part of the application
  vitest.setup.ts        run before each test file: puts monotonic() on Date.now (see testing.md). Not part of the application
frontend/index.html, overlay.html  the two pages: the application, and the overlay above the game
frontend/vite.config.ts          build of the application, and development server
frontend/vite.overlay.config.ts  build of the page of the overlay. npm run build runs it after the build of the application
frontend/vitest.config.ts        Vitest (happy-dom, V8 coverage of all of src/). css.include keeps the text of style.css, textures.css and the style sheets of components/, at any depth, for the guard tests.
                                 server.fs.allow lets api.test.ts read the contract doc/technical/openapi.yaml, outside frontend/ (see testing.md)
frontend/scripts/coverage-gate.mjs  coverage gate, ledger frontend/coverage-ledger.txt (see testing.md)
frontend/scripts/user-guide-pdf.mjs  npm run user-guide:pdf: user guide → frontend/public/user-guide.pdf (see development.md)
frontend/public/user-guide.pdf   the user guide as a PDF, generated and committed, served at /user-guide.pdf
frontend/public/favicon.svg      the detailed drawing of the application icon (see frontend.md, Application icon)
frontend/public/favicon-16.svg, favicon-24.svg, favicon-32.svg  the simplified drawing, one tracing per size
frontend/public/favicon-16.png, favicon-32.png  the icons of the browser tab, written by installer/windows/make_icon.py

installer/windows/  Windows installer of the Rust binary (Inno Setup, build.sh, make_icon.py, LICENSE-WebView2Loader.txt; see windows-installer.md)
tools/              groma_lint.py: groma lint without the accepted findings (groma-accepted.txt), and its tests (see development.md)
                    doc_links.py: links from the identifiers of the documentation (requirements, API error codes, keys of settings.json) to their definitions, and its tests (see development.md)
                    game-data/: extract.sh takes the tables and texts out of the installed game (casc_extract.cpp, built with CascLib), compare.sh lists what changed against the embedded ones (compare.py); tests in test_game_data.py (see game-data-extraction.md)
```

### d2r-game-data modules

The tables and the texts of the game, embedded in the binary. This crate depends on no other crate of the application.

Why the tables have a crate of their own:

- **They are at the bottom of the workspace.** `d2r-save` needs them to read a save. `d2r-core` needs them to describe an item. Both take them from the same place. No crate of the application is below this one.
- **The raw texts of the game files are private.** The code of the other crates gets parsed tables, never the text of a file. So one crate alone reads the columns of the game files. A few tests of `d2r-core` open a file themselves, to compare a result with it.
- **`d2r-save` reads a save with them.** It asks `save_codec` for the tables of the version of the save. It holds no game file.

| Module | What it does |
|---|---|
| `codec_sources` | the texts of the codec tables: `CodecSources` and the constants `SOURCES_*`. `ItemTypes` is the tree of item types: `descendants` lists the types under a root, `descends_from` climbs from one type. `stat_id` gives the identifier of a row of `itemstatcost.txt`. `STAT_COUNT` is the number of possible identifiers. Only `CodecSources` is public: no other crate gets the text of a game file |
| `save_codec` | what the reading of a save needs: stat widths, and item families per version 97 / 99 / 105. `CodecTables::for_version` gives the tables of a save version. `stat` and `item` give a row, or nothing when it is absent |
| `item_stat` | `ItemStat`: a stat of an item (identifier, layer, value) |
| `txt_table` | reading of a tab-separated `.txt` game table |
| `language` | the languages of the game texts. `Language::is_singular` tells whether a count takes the singular in a language |
| `game_kind` | the kinds of game, `GameKind` (Expansion, Reign of the Warlock). `key` and `from_key` convert a kind to its key and back. `of_game_version` gives the kind of a character from its game version. `describing` gives the kind whose tables describe a character |
| `per_kind` | `PerKind` holds a game table for each kind of game and parses it on first use. `excel!` embeds the text of a table of `donnees/excel/<kind>/`. The table modules `codec_tables`, `affixes`, `experience`, `states`, `skills_and_classes`, `missiles`, `properties`, `gems`, `uniques_and_sets`, `runewords` and `mercenaries` give the set of a kind with `::game(kind)`. `string_table` has one set for both kinds: `StringTable::game()` takes no kind |
| `codec_tables` | the codec tables on the description side, one set per kind of game. The families and the categories come from the `ItemTypes` of `codec_sources`. `items_of` gives the base items of a category. `item_type` gives the body locations and the class of an item type. `type_family` gives a type and its descendants. `ItemBase` holds the damage, the defense range and the durability of a base. `ethereal_value` raises a defense or a damage for an ethereal item |
| `string_table` | en / fr strings of the game, indexed by key and by numeric identifier (`entry_by_id`) |
| `affixes` | the affixes of the items. The module reads the `levelreq` (required level column) of the magic affixes and of `automagic.txt` |
| `experience` | the experience of the levels (`experience.txt`): [below](#experience) |
| `states` | the groups of the states that skills put on a character, from `states.txt`: `States::game(kind).group(name)`. Two states of the same group exclude each other |
| `skills_and_classes` | classes and skills: [functions below](#skills_and_classes) |
| `skill_description` | the lines of the description of a skill (`skilldesc.txt`), their text and their formula: [below](#skill_effects-and-skill_formulas) |
| `skill_effects` | what a skill gives to the statistics: its parameters, its passive statistics and those of its aura: [below](#skill_effects-and-skill_formulas) |
| `skill_formulas` | the evaluation of a formula of `skills.txt` or `skilldesc.txt` for a level of the skill: [below](#skill_effects-and-skill_formulas) |
| `skill_screen` | what the character screen of the game shows for a skill (`skilldesc.txt`): [below](#skill_effects-and-skill_formulas) |
| `skill_use` | how a skill uses the weapons (`skills.txt`): [below](#skill_effects-and-skill_formulas) |
| `skill_buttons` | which of the two skill buttons of the game accept a skill (`skills.txt`), `AcceptedButtons` |
| `missiles` | the missiles of the skills, from `missiles.txt`: [below](#missiles) |
| `properties` | `properties.txt`: the stats of a property: [below](#properties). `properties::ranges`: whether a property is rolled, and where the item saves its value. `properties::effects`: what a property gives to an item, from its row alone. `properties::columns`: reads the properties of a row of `uniqueitems.txt`, `setitems.txt`, `sets.txt` or `runes.txt` |
| `gems` | `gems.txt`: `Gems::properties(code, Socketed)`, the properties a rune or a gem gives in a weapon, an armour or a shield |
| `uniques_and_sets` | unique items, set items and set names (`uniqueitems.txt`, `setitems.txt`, `sets.txt`). Each row says whether the game's Chronicle leaves it out (`disableChronicle`). Their properties are described under the table |
| `runewords` | the runewords of the game (`runes.txt`), in the order of the table. Each one says whether the game makes it (`complete`) and gives its runes in order (`Rune1` to `Rune6`). Their properties are described under the table |
| `mercenaries` | the kinds of mercenary, from `hireling.txt`: [below](#mercenaries) |
| `quest_names` | names of the quests and of the waypoints in a language: [below](#quest_names) |
| `chronicle_sources` | names of the sources of the Chronicle finds in a language, and texts of some words of the magic and rare names: [below](#chronicle_sources) |
| `elements` | `Elements<T>`: a value for each element of the resistances (fire, cold, lightning, poison) |
| `donnees/codec/` | embedded tables. `97/`, `99/` and `105/` read the saves, one folder per save version. `105/` is Reign of the Warlock. `105-expansion/` holds the same five tables for the Expansion. They describe its items and never read a save ([game-data-update.md](../procedures/game-data-update.md#tables-of-each-kind-of-game)) |
| `donnees/excel/reign-of-the-warlock/`, `donnees/excel/expansion/` | embedded tables of each kind of game (below). Each save is described with the tables of its kind ([rules-implementation.md](rules-implementation.md#tables-of-each-kind-of-game)) |
| `donnees/strings/` | embedded texts of the game (below) |

The properties that `uniques_and_sets` and `runewords` read:

| Field | What it holds |
|---|---|
| `UniqueDef.properties`, `SetItemDef.properties` | the properties of a unique and of a set item, each with its minimum and its maximum |
| `SetItemDef.own_bonuses` | the own set bonuses of a set item, each with the number of its list, from 1 to 5 |
| `RunewordDef.properties` | the properties of a runeword, each with its minimum and its maximum. The properties of its runes are left out |

Embedded tables of `donnees/`:

- `mercenaries.json`: the mercenary names.
- `quests.json` and `levels.json`: the 27 quest titles and the 39 waypoint area names. They come from D2ItemToolkit, reduced to these entries and to the fields `id`, `Key`, `enUS`, `frFR`. They are compact JSON without BOM, like the other string tables.
- `monsters.json`, `npcs.json` and `objects.json`: the names of the monsters, of the characters and of the objects of the game. Every entry is kept, reduced to the fields `id`, `Key`, `enUS`, `frFR`. Only `chronicle_sources` reads these files.
- `excel/reign-of-the-warlock/`: the tables of Reign of the Warlock at patch 3.4. The values of blizzhackers/d2data (MIT, `donnees/LICENSE-d2data.txt`) are applied on the game files. `gems.txt`, `properties.txt` and `experience.txt` are converted from d2data.
- `excel/expansion/`: the tables of the Expansion. They come from D2ItemToolkit `data/d2r/excel/base/`. The six tables that D2ItemToolkit does not have come from d2data `json/base/`.
- `missiles.txt` and `states.txt` of both folders come from the game's own archives.
- Where each table comes from: [game-data-update.md](../procedures/game-data-update.md#tables-of-each-kind-of-game).

#### experience

- `Experience::level(level)` gives `LevelExperience`: the experience that reaches a level of a character, and the one that reaches the next level.
- There is no next level at the highest level (the `MaxLvl` row, 99). There is nothing for a level outside 1 to 99.
- Every class has the same values. The module reads the `Amazon` column.
- `d2r-app` `character_scan` reads it into `CharacterDetail.experience`. The scan stores it in `Snapshot.experiences`.

#### quest_names

Names of the quests and of the waypoints in a language, from `quests.json` and `levels.json`, trimmed.

| Function | What it gives |
|---|---|
| `quest_name(index, language)` | the name of one of the 27 quests, in the order of the save: act I 1–6, II 1–6, III 1–6, IV 1–3, V 1–6. Its key is `qstsa<act>q<n>` |
| `quest_act_number(index)` | the act and number of a quest |
| `waypoint_name(index, language)` | the name of one of the 39 waypoints, in the bit order of the save. The function looks it up by its key in `levels.json` (`WAYPOINT_KEYS`) |
| `waypoint_act(index)` | the act of a waypoint: 9 waypoints per act, 3 in act IV |

- The key differs from the English name for some areas: `Kurast Docktown`, `Rigid Highlands`…
- `d2r-app` `QuestAct::all` reads them, with `quest_status`, into `CharacterDetail.quests`, in the interface language.

#### chronicle_sources

For each unique and set item found, the Chronicle of a shared stash saves a 16-bit source. This source is the numeric identifier (`id`) of a game string: the name of the monster that dropped the item, or of the object opened.

| Function | What it gives |
|---|---|
| `source_name(source, language)` | the name of the source in the language (below) |
| `source_entry(key)` | the texts of a key of the three files (below) |

- `source_name` looks the `id` up in `monsters.json`, then `npcs.json`, then `objects.json`. The first file that has the `id` wins.
- It gives None for 0 (no source, as for a runeword) and for an unknown `id`.
- The `name` module of `describe` calls `source_entry` for a word of a magic or rare name when the item texts do not have it ([rules-implementation.md](rules-implementation.md#name-of-a-rare-item)).
- The three files have their own `StringTable`, apart from the texts of the item describer. Some of their keys are also keys of the item tables (`Urn`, `Wolf`, `Maggot`, `Fire`, `Corpse`). In the same table, they would change the describer's texts.
- Examples: 3021 Andariel, 3062 Mephisto, 22447 Baal (`monsters.json`), 22483 Nihlathak (`npcs.json`), 3261 Chest (`objects.json`).

#### skills_and_classes

| Function or type | What it does |
|---|---|
| `class_name` | the name of a class in a language, read by the describer and by `d2r-app` |
| `SkillsAndClasses::parse` | reads the skills. It leaves out a row of `skills.txt` without `*Id` (the skill identifier). The Expansion keeps the rows of the Warlock's skills, but without this identifier |
| `class_skill_ids` | the 30 skills of a class in save order |
| `class_skill_tree` | the layout of its skill trees, `SkillTreeCell` |
| `tree_name`, `skill_name` | names of a tree and of a skill in a language |
| `skill_icon` | the icon key of any skill, empty if unknown |
| `element_skills_name` | the game's wording of an element skill bonus, without its value |
| `SkillElement::elemtypes_row` | the row of an element in `elemtypes.txt`, the parameter of `item_elemskill` |
| `skill_element` | the damage element of a skill, `SkillElement`, from `EType` (the damage element column of `skills.txt`) |
| `SkillsAndClasses::skill_effects` | what a skill gives to the statistics, `SkillEffects`. None for an unknown skill |
| `SkillsAndClasses::skill_screen` | what the character screen shows for a skill, `SkillScreen`. None for an unknown skill |
| `SkillsAndClasses::skill_description` | the lines of the description of a skill, `DescriptionLine`. Empty for an unknown skill |
| `SkillsAndClasses::skill_use` | how a skill uses the weapons, `SkillUse`. None for an unknown skill |
| `SkillsAndClasses::accepted_buttons` | the skill buttons that accept a skill, `AcceptedButtons`. No button for an unknown skill |

#### skill_effects and skill_formulas

Five modules read and calculate what a skill does:

- `skill_effects` reads the columns of a skill.
- `skill_formulas` calculates a formula. The rule is in [calculation-engine.md](../functional/calculation-engine.md#formulas-of-a-skill).
- `skill_screen` reads how the game shows a skill, in the columns of `skilldesc.txt`.
- `skill_description` reads the texts of the description of a skill and their formulas, in `skilldesc.txt`.
- `skill_use` reads how a skill uses the weapons, in the columns of `skills.txt`.

These submodules of `statistics` of `d2r-core` use them:

| Submodule | Modules it uses | For |
|---|---|---|
| `statistics::passives` | `skill_effects`, `skill_formulas` | the passive skills |
| `statistics::passive_lines` | `skill_description`, `skill_use` | the lines of the passive skills |
| `statistics::auras` | `skill_effects`, `skill_formulas` | the auras |
| `statistics::timed_skills` | `skill_effects`, `skill_formulas`, `skill_use`, `states` | the skills with a duration |
| `statistics::selected_skill` | `skill_screen`, `skill_use` | the values of a selected skill |
| `statistics::spell_damage` | `skill_effects`, `skill_formulas`, `skill_use` | the damage that a skill deals by itself |

| Function or type | Module | What it does |
|---|---|---|
| `SkillEffects` | `skill_effects` | the numbers of a skill, its passive statistics with the weapon they ask for, the statistics of its aura, its physical damage, the length of its elemental damage and its share of the damage of the weapon. `SkillsAndClasses::parse` builds it with `SkillEffects::read` |
| `StatFormula` | `skill_effects` | the name of a statistic and its formula, without the double quotes of the table |
| `StatFormula::value` | `skill_effects` | the value of the statistic for the numbers and the level of a skill |
| `SkillNumbers` | `skill_formulas` | the numbers that the formulas of a skill use: its parameters, its attack rating, its `ElementalDamage` and its numbered formulas (`calc1` to `calc10`) |
| `FormulaLevel` | `skill_formulas` | the level of a skill: the points invested (`base`) and the level with the items (`with_items`) |
| `evaluate` | `skill_formulas` | the value of a formula. None when the formula holds something unknown, or when its calculation has no result. It never panics on a formula of the game |
| `evaluate_with_percent` | `skill_formulas` | the same with a percent of the element. `enms` and `exms` count this percent |
| `evaluate_with_params` | `skill_formulas` | the same for a formula that names a skill or a missile (`Named`) and reads its parameters |
| `SkillScreen` | `skill_screen` | the number of the calculation of the attack rating, the number of the calculation of the damage, the two formulas of the damage, the formula of the converted percent (`converted_percent`) and the first missile of the description. `missile_with_mastery` says whether the description shows the damage of this missile with the mastery of its element. `evaluate` calculates these formulas |
| `SkillUse` | `skill_use` | the hand and the types of weapon that a skill asks for (`WeaponChoice`, `WeaponTypes`), the shape it asks for, the formula of its attack rating, the part of the damage of the weapon it keeps, and its own damage (`OwnDamage`) |

A formula can use the level of another skill. The caller gives `evaluate` a function for that. This function takes the name of a skill and gives its level.

#### missiles

`missiles` reads the missiles of the skills, one table per kind of game. The rule is in [calculation-engine.md](../functional/calculation-engine.md#damage-of-a-missile). It reuses `DamageByLevel` and `ElementalDamage` of `skill_formulas`. `statistics::spell_damage` of `d2r-core` uses it for the damage per second of a spell.

| Function or type | What it does |
|---|---|
| `Missiles::missile` | a missile by its name, in any case. None for an unknown name |
| `Missile` | the columns of a missile: its damages, its length, its element, the formula of its range, the skill that gives its damage, its parameters |
| `Missile::physical_damage`, `Missile::elemental_damage` | its damage at a level, a `MissileDamage` in 256ths of a point |
| `MissileDamage::whole_points` | the same damage in whole points |
| `Missile::elemental_length` | the length of its elemental damage at a level, in frames |

#### properties

`Properties::stats(tables, property)` gives the stats of a `Property` (code, parameter, minimum `value`, `max`). `CodecTables::stat_id` finds the stat.

The function of the property row decides the value and the layer of the stat (`ItemStat.layer`, the parameter the stat carries):

| Function | What it gives |
|---|---|
| 16 | the value is the maximum |
| 17 | the value is the parameter, even when it is empty |
| 21 | the layer is the `val` of the row: the class of `item_addclassskills`, the element of `item_elemskill` |
| 10 | the layer is the skill tab: class × 8 + tab |
| 11 | the layer is the skill × 64 + its level, for a chance to cast. The skill is the parameter. The level is the maximum |
| 22 | the layer is the parameter: the skill |
| other | the layer is 0 |
| 5, 6, 7 | they name no stat: they give the damage stats the game saves for them (`implied_stats`) |

For the function 10, the parameter of the table is class × 3 + tab. An item saves class × 8 + tab.

For the function 17, an empty parameter gives 0. Example: the full set bonus `fade` of Natalya's Odium. Nothing reads this statistic.

The module `properties::ranges` adds `Properties::roll(tables, property)`. It gives a `Roll`: the range of a value that the game picks when it makes the item. The `Carrier` of the roll says where the item saves this value. `PropertyStat::layer` gives the layer to `Properties::stats` and to `Properties::roll`. See [Ranges of the variable values of an item](rules-implementation.md#ranges-of-the-variable-values-of-an-item).

The module `properties::effects` adds `Properties::effect(tables, skills, base, property)`. It gives an `Effect`: what a saved item would hold for this property. It also handles the functions that `Properties::stats` does not: 12, 14, 19, 20, 23, 24 and 36. It gives `None` when the tables cannot describe the property. See [Properties of an item read from its row alone](rules-implementation.md#properties-of-an-item-read-from-its-row-alone).

#### mercenaries

The kinds of mercenary, from `hireling.txt`, expansion rows only. The tables below name the columns read.

| Function | What it gives |
|---|---|
| `Mercenaries::mercenary(mercenary_type)` | `MercenaryDef`: `MercenaryKind`, the equivalent class and the names of its skills |
| `Mercenaries::level(mercenary_type, experience)` | the level of a mercenary by the game's rule: `Exp/Lvl` (experience per level) of the row of its level, capped at 98 |
| `Mercenaries::attributes(mercenary_type, level)` | its base values at its level (below). It also gives its base life and resistances, see [statistics](#statistics) |
| `Mercenaries::level_experience(mercenary_type, level)` | the experience of a level (`LevelStep::experience_of`, shared with `level`) |

Base values given by `Mercenaries::attributes`:

| Value | Columns of `hireling.txt` |
|---|---|
| strength and dexterity | `Str` / `Dex` of the row of its level, raised by `Str/Lvl` / `Dex/Lvl` eighths per level |
| level of each of its skills (`skill_levels`) | `Level1` to `Level6`, each raised by its `LvlPerLvl` thirty-seconds per level |
| defense | `Defense`, raised by `Def/Lvl` per level |
| attack rating | `AR`, raised by `AR/Lvl` per level |
| damage | `Dmg-Min` / `Dmg-Max`, raised by `Dmg/Lvl` eighths per level |

### d2r-save modules

The save format, without input / output: bytes in, model out.

| Module | What it does |
|---|---|
| `bit_reader` | `BitReader`: reads the bits of a save, least significant bit first |
| `huffman` | Huffman decoding of the item codes |
| `codec_tables` | `stat_of` and `base_of`: a row of the tables of `save_codec` of `d2r-game-data`. An absent row is a `ReadError` |
| `item` | the items of a save and the reading of an item |
| `weapon_set` | `WeaponSet`: the weapon set I or II, a tab of the game. It exchanges the slots of the hands between the file and the tabs |
| `character` | `read_d2s`, v97 to v105: the character, its weapon set in hand, its skill buttons, quests, waypoints, base stats and skills section (points invested per class skill) |
| `stash` | `read_d2i`, materials tab included. `chronicle` reads the Chronicle tab |
| `chronicle` | `read_chronicle`: the finds of the Chronicle tab of a `.d2i` (set items, uniques, runewords), see [The Chronicle tab](#the-chronicle-tab) |
| `item_position` | `place_item`: the position of an item rewritten in its bytes (bits 35 to 52), for the item move; `read_one_item`. `Placement::in_file` gives the slot of the file for a hand given by tab |
| `graft` | item move: `remove_item`, `insert_item`, `move_item` graft the bytes of an item into an item list of a `.d2s`, then rewrite the count, the size and the checksum; `d2s_checksum` |
| `stash_graft` | the same for a normal tab of a `.d2i`: count and 16-bit size of the tab rewritten; moves inside a tab or between two tabs |
| `error` | `ReadError` |
| `bit_writer` | bit writer that only serves the tests |

A full writer (re-encoding items) is designed, not implemented. The item move only grafts bytes (`item_position`, `graft`, `stash_graft`).

#### What d2r-save reads

| Field | What it holds | Used for |
|---|---|---|
| `Item.byte_range` | the range of bytes the item occupies in its file, its socketed items included | the item move |
| `Item.identifier` | for a complete item, its 32-bit identifier | |
| `ItemListSpan` | where an item list lies: count and items | the item move |
| `Character.item_list`, `merc_item_list` | the item lists of the character and of its mercenary | |
| `StashTab` | for each tab: its version, its range and its list | |
| `StashTab.chronicle` | for the Chronicle tab: its finds (`Chronicle`, three lists of `ChronicleFind`) | the collection |
| `Character.mercenary_type`, `mercenary_experience` | the type and the experience of the mercenary | |
| `Character.strength`, `dexterity` | the base strength and dexterity | the equipment checks of the item move |
| `energy`, `vitality`, `unused_stat_points`, `unused_skill_points`, `experience` | the other base statistics of the character | its statistics |
| `max_life`, `max_mana`, `max_stamina` | the values as saved, in 256ths of a point (`FIXED_POINT`) | its statistics |
| `Character.quests` | the 27 quest words of each difficulty, `[[u16; QUEST_COUNT]; 3]` | quests |
| `Character.anya_scrolls` | whether Anya's scroll of resistance was read in Normal, Nightmare and Hell, taken from `quests` | resistances |
| `Character.waypoints` | the active waypoints of each difficulty, `[[bool; WAYPOINT_COUNT]; 3]` | waypoints |
| `Character.skills` | the points invested in each skill of the class, `[u8; CLASS_SKILL_COUNT]` (30) | skills |
| `Character.weapon_set_in_hand` | the weapon set in hand at the last save (`WeaponSet`), offset 16 of the header | the slots of the hands, the order of the skill buttons, the warnings of a move, the sheet |
| `Character.skill_buttons` | the skills of the left and right buttons, for weapon set I then II, `[SkillButtons; 2]` | `button_choice` of `d2r-core` |

Where the skill buttons, the quests, Anya's scroll, the waypoints and the skills lie in the save:

- **Skill buttons.**
  - Four little-endian 32-bit words in the header: left and right of the weapon set in hand, then left and right of the other set. `read_d2s` gives them in the order of the tabs of the game ([The two tabs of weapons](rules-implementation.md#the-two-tabs-of-weapons)).
  - They start at byte 104 from version 104 on, and at byte 120 up to version 103. The older header holds a 16-byte name before them.
  - Each word is the `*Id` of a skill in `skills.txt`. 0 is Attack.
  - The reference saves of version 105 confirm the position and the left / right order.
  - The order of the two weapon sets is checked in the game.
  - The reference saves of versions 97 to 99 only hold zeros there. Their position fits. Their order comes from the known format.
  - No reference save has a version from 100 to 104.
- **Quests.**
  - Little-endian 16-bit words at fixed offsets of the 96 quest bytes of each difficulty.
  - These bytes come after the `Woo!` marker (the marker that opens the quest section), its version and its size.
  - Source: dschu012/d2s `src/d2/versions/default_header.ts`.
- **Anya's scroll.** Bit 7 of the "Prison of Ice" quest word (act V quest 3, offset 74).
- **Waypoints.**
  - After the `WS` marker (the marker that opens the waypoint section) and 6 bytes, 24 bytes per difficulty.
  - The 39-bit field comes after their first 2 bytes, least significant bit first: bit 0 Rogue Encampment … bit 38 Worldstone Keep Level 2.
  - `Character` has a hand-written `Default`: the standard library gives none to an array of 39 elements.
- **Skills.**
  - After the `if` marker that follows the `gf` stats (the markers of the skills section and of the stats section).
  - One byte per skill, in the order of the class skills of `skills.txt`, by `*Id` (the identifier column of `skills.txt`).
  - The header gives the number of bytes, 30 in the game's files. Those beyond 30 are skipped.

#### The Chronicle tab

The Chronicle tab is the game's record of the set items, uniques and runewords the account has found. Its type byte in a tab header is 2 (`TabKind::Chronicle`). It exists in the shared stashes of Reign of the Warlock. It holds no item list. After its 64-byte tab header, its body is read by `chronicle::read_chronicle`. All values are little-endian.

| Offset in the body | Size (bytes) | Field |
|---|---|---|
| 0 | 4 | magic `c0 ed ea c0` |
| 4 | 2 | version (1 in the game's files, not checked) |
| 6 | 2 | number of set items found |
| 8 | 2 | number of uniques found |
| 10 | 2 | number of runewords made |
| 12 | 8 | zeros |
| 20 | 10 per find | the finds: the set items, then the uniques, then the runewords |
| after the finds | 64 in the game's files | trailer of unknown meaning, ignored |

Each find (`ChronicleFind`):

| Offset in the find | Size (bytes) | Field | What it holds |
|---|---|---|---|
| 0 | 4 | `id` | set item: column `*ID` of `setitems.txt`; unique: column `*ID` of `uniqueitems.txt`; runeword: identifier of its name string (the one a save holds for a runeword) |
| 4 | 2 | `source` | identifier of the game string naming what dropped the item (a monster or an object such as a chest); 0 for a runeword |
| 6 | 4 | `minutes` | date of the find, in minutes since 1970-01-01 00:00 UTC |

What happens to a Chronicle that cannot be read:

| Case | Result |
|---|---|
| fewer than 20 bytes in the body | `ReadError::EndOfFile` at the start of the body |
| wrong magic | `ReadError::ChronicleExpected`, with the 32 bits read |
| a find that does not fit in the tab (counts larger than the data) | `ReadError::EndOfFile` at the start of that find |

In every case:

- the error goes into `StashTab.error`;
- `StashTab.chronicle` stays empty;
- `read_d2i` goes on with the next tab.

The body stops at the declared end of the tab. So the finds are never read from the next tab.

The scan of a shared stash (`d2r-app` `scan/stash_scan.rs`) puts the Chronicle tab in `ScannedStash.chronicle`: the tab read, or its error. The snapshot keeps it for the collection:

- in `Snapshot.chronicles`;
- or, for a stash of a mode not shown, in the `ModeEntries` of its mode (`Snapshot.other_modes`).

The error of the Chronicle tab is not the error of the stash (`StashInfo.error`).

### d2r-core modules

The pure domain.

| Module | What it does |
|---|---|
| `known_items` | `knows(tables, item)`: whether the codec tables of a kind of game know the base of an item and those of its socketed items |
| `collection_catalogue` | the catalogue of the collection, one per kind of game: the uniques, set items, runes and runewords there are to find, their keys, the runes of a runeword, and the key of a described item or of an item as a save holds it ([rules-implementation.md](rules-implementation.md#collection)) |
| `collection_catalogue/kind_only_list` | a list kept by hand of what only exists in one kind of game (`KindOnlyList`), read from `donnees/collection/` and checked against the catalogue of the game tables |
| `collection_catalogue/search` | the search of the catalogue by name, `search_names`. Its rules are under the table |
| `describe/` | description of an item: [submodules below](#describe) |
| `search` | normalisation, query syntax, matching, the words of the sockets and their searched text (`socket_text`) |
| `scan_labels` | locations, serialized by their API key, and labels. `slot_name` gives the name of an equipment slot. `category_label` gives the label of an item category |
| `game_mode` | the game modes, `GameMode` (a kind of game, softcore or hardcore). The kind is `GameKind` of `d2r-game-data`. `of_character` gives the mode of a character. `of_shared_stash` gives the mode of a shared stash from its file name. `in_order` gives the modes found, in the order of `ALL`. `is_classic` recognises a Classic character |
| `save_files` | name rules: [below](#save_files) |
| `text` | `utf16_len`: a length counted in UTF-16, like Windows and the `maxlength` of the front end. `not_blank`: a text kept as it is, or none when it is missing or blank |
| `placement` | free space, equipment and attributes of the item move: [below](#placement) |
| `move_buffer` | references of the items to move: [below](#move_buffer) |
| `mercenary_identity` | the name, the kind, the variant and the level of the mercenary of a character, in a language: [below](#mercenary_identity) |
| `quest_status` | the state of a quest and its reward not collected yet, [`RG-QUE-01`](../functional/functional-specification.md#rg-que-01): [below](#quest_status) |
| `statistics` | the statistics of a wearer, [`EF-PERS-08`](../functional/functional-specification.md#ef-pers-08) / [`EF-PERS-09`](../functional/functional-specification.md#ef-pers-09): [below](#statistics) |
| `rune_upgrades` | the rune upgrades of the Horadric Cube: `cube_upgrade(code)` gives the rune of the rank just below and how many of it make one rune `code`: 3 up to Pul, 2 from Um, none for El. Deduced from the game, since `cubemain.txt` is not embedded ([rules-implementation.md](rules-implementation.md#a-rune-made-in-the-horadric-cube-is-not-a-find)) |
| `spare_copies` | compares the copies of one item by their rolls and their defense. `spare_copies` gives the copies that you do not need. `better_copies` gives the copies better than a worn one ([rules-implementation.md](rules-implementation.md#spare-copies)) |
| `translations` | texts the backend writes for the user, looked up by key: `text`, `text_with`, and `text_counted` for a text that agrees with a count |
| `donnees/collection/reign-of-the-warlock-only.txt` | embedded list, kept by hand, of what only exists in Reign of the Warlock: [rules-implementation.md](rules-implementation.md#one-catalogue-per-kind-of-game) |
| `donnees/collection/expansion-only.txt` | embedded list, kept by hand, of what only exists in the Expansion: [rules-implementation.md](rules-implementation.md#one-catalogue-per-kind-of-game) |
| `translations/en.json`, `fr.json` | one embedded file per language, see [Texts of the backend](#texts-of-the-backend) |

How `search_names` searches the catalogue by name:

- It takes a kind of game, a typed text and a language.
- It follows the rule of the item search (`search`), on the names only.
- It finds an entry whether the saves hold it or not.
- A result is a `NameMatch`: the entry of the catalogue, its name and the name of its base. A runeword has no name of a base.
- The entries whose name has exactly the typed words come first. Accents and case do not count. The others follow in the order of the catalogue.

#### describe

| Submodule | What it does |
|---|---|
| `text_format` | formatting of the game texts (printf formats, positional arguments, French agreement rules). Its arguments are numbers, ranges, fractions or texts. See [Values in the game texts](rules-implementation.md#values-in-the-game-texts) |
| `name` | the name of an item: base, magic, rare, set, unique, runeword and ear names |
| `stat` | the text of a stat: of one item (`stat_text`) or summed over several items (`summed_stat_text`) |
| `stats` | the properties of an item: each stat described, the stats of a group paired into one line. Each line keeps the stats it describes. The saved items and the rows of the tables share this code. It also gives the lengths of the poisons (`poison_lengths`) and their mean (`mean_length`) to `placement::attributes` and to `statistics::damage` |
| `span` | `Span`: the values a stat can take, from the lowest to the highest. A stat of a saved item has a single value |
| `table_rows` | `describe_rows`: the lines of a unique item or of a set item from its row in the tables, with the ranges. See [Lines of an item described from its row](rules-implementation.md#lines-of-an-item-described-from-its-row) |
| `random_skills` | the texts of a skill or of a class that the game picks at random. The row of the item names neither of them |
| `rolls` | `RolledValue`, `RollPlace`: the values that the game picked in a range, for a unique item, a set item or a runeword. Each value has its range and its line. `UnrolledStat`: a statistic of the item that no roll explains. `spare_copies` reads it. The module `rolls` reads `properties::ranges` |
| `described_item` | `DescribedItem` (with `RequiredClass`) |
| `item_describer` | the describer of the items: `ItemDescriber::game(kind)` gathers the tables of a kind of game |
| `badges` | `Badge`, `BadgeStat`: the statistics shown as icons in the item lists, chosen by stat identifier while the property lines are written |
| `reference` | `ReferenceItem`: the whole description of a unique or set item from the game tables (`ItemDescriber::describe_reference`). It joins `reference_base`, `table_rows`, `properties::effects` and the bonuses of the set. See [Whole description of an item from the tables](rules-implementation.md#whole-description-of-an-item-from-the-tables) |
| `reference_base` | `ReferenceBase`: the base part of a unique or set item described from the game tables, without an item of a save (`ItemDescriber::reference_base`). See [Base of an item described from the tables](rules-implementation.md#base-of-an-item-described-from-the-tables) |
| `required_level` | the complete required level of the game, [`RG-OBJ-02`](../functional/functional-specification.md#rg-obj-02) |
| `required_attributes` | the required strength and dexterity of the game, [`RG-OBJ-03`](../functional/functional-specification.md#rg-obj-03), read by the describer, by `reference_base`, by `placement::equipment` and by `placement::attributes` (`is_strong_enough`) |

#### save_files

Name rules:

- `validate_windows_name`: a single-level name under the Windows rules, trimmed. It checks the length of 80 UTF-16 units, the forbidden characters, a leading or trailing dot and the device names (`WindowsNameError`). Used as is for the favourite lists.
- `validate_folder_name`: the same rules for the archive folders. A missing name is refused.

#### placement

The free space, the equipment and the attributes of the item move.

| Submodule | Function or type | What it does |
|---|---|---|
| `placement` | `Grid` and its sizes | inventory 10×4, personal stash and shared stash tab 10×10, cube 3×4 |
| `placement` | `check_cell` | refuses an item outside the grid before an occupied cell |
| `placement` | `first_free_cell` | searches column by column, top to bottom |
| `packing` | `pack(grid, occupied, sizes)` | the bounded search of a series, read by `move_service::series` |
| `occupancy` | `character_occupancy`, `stash_occupancy` | the grid and the taken rectangles of a location (below) |
| `occupancy` | `item_size` | the size of an item, from `inv_width` / `inv_height` of the tables |
| `occupancy` | `is_cube` | the item is a Horadric Cube (`box`, its base code) |
| `occupancy` | `has_cube` | a Horadric Cube in the inventory or the personal stash: the single rule of the `hasCube` field of the scan and of the [`NO_CUBE`](api.md#no-cube) refusal of the move |
| `limited_charms` | `inventory_already_holds` | the unique of the same `carry1` group already held, the rule of the [`UNIQUE_CHARM_ALREADY_IN_INVENTORY`](api.md#unique-charm-already-in-inventory) refusal (below) |
| `limited_charms` | `inventory_conflicts` | the `carry1` groups an inventory already holds more than once (below). Both functions leave out an item when the tables of the kind do not know its base or the base of one of its socketed items |
| `equipment` | `first_free_slot`, `required_class_id`, `check_equip` | the equipment checks (below) |
| `attributes` | totals, attributes, unusable items | the stats of the active items (below) |

**Packing** (`pack`), the bounded search of a series:

1. Start: the first free cells, in the given order.
2. Then a depth-first search over the cells, in the game's order.
3. At most `STEP_LIMIT`, 10 000 placements, are tried.
4. The placement fitting strictly more items wins.

**Occupancy.** The location is:

- a location of a character: inventory, personal stash, cube. Its items are those that `scan_labels::character_location` puts there, potions and items on the ground included, socketed items excluded;
- or a normal tab of a shared stash, numbered among the normal tabs.

**Limited charms.** `carry1` is a column of `uniqueitems.txt` (`UniqueDef.carry_group`). It gives the group of a unique. An inventory holds at most one unique of each group.

- The groups: Gheed's Fortune, Annihilus, Hellfire Torch, and the six renewed sunder charms as one group.
- `inventory_already_holds` gives the row of the unique already held.
- `inventory_conflicts` gives the groups held more than once as indexes in the items of the character. It is read by `character_scan` into `CharacterDetail.inventory_carry_conflicts`.

**Equipment.**

- `first_free_slot` finds the first slot that `check_equip` accepts. It tries the slots in the order of the numbers. The hands of the weapon set that was not in hand at the last save come last. Otherwise it gives the first refusal by a rule. It gives `EquipRefusal::SlotTaken` only when every slot that takes the type of the item is taken.
- `required_class_id` gives the class a type is restricted to. It is read by `check_equip` and by the describer (`DescribedItem.requiredClass`).
- `check_equip` checks that a `Slot` accepts the item for a `Wearer`.
  - It reads:
    - the attributes of the wearer (below), with the weapon set of the hand that receives the item. For another slot, it is the set in hand at the last save;
    - the `type_code`, `two_handed`, `one_or_two_handed` of the `ItemBase` of codec_tables;
    - the `required_strength` / `required_dexterity` of the item, through `describe::required_attributes`.
  - Refusals (`EquipRefusal`): body locations of the item types, free slot, rules of the hands.
  - The mercenary is checked by the rule of its kind (`mercenaries`). Class items are refused for it.

  Warnings of `check_equip`:

  | Warning | When |
  |---|---|
  | `EquipWarning::Class` | the type is restricted to another class |
  | `EquipWarning::Level` | the level of the character, or of the mercenary, is below the complete required level of the item (below) |
  | `EquipWarning::Strength` / `Dexterity` | the effective strength or dexterity (from `attributes`) is below the complete required one of the item, for the character and for the mercenary. Carries the effective (`actual`) and `base` values |

  - The caller gives the complete required level: `ItemDescriber::item_required_level` computes this level alone, without describing the item.
  - The level of the mercenary comes from `Mercenaries::level`. There is no level warning if its experience is unknown.
  - `check_equip` computes the required strength and dexterity from the item and the tables, through `describe::required_attributes`. They are the values of `DescribedItem.strength_req` / `dexterity_req`.

**Attributes.** The active items of a wearer:

- character: the items worn on slots 1 to 3 and 6 to 10, the two hands of one weapon set and the charms of its inventory;
- mercenary: the base values of `Mercenaries::attributes` and the items it wears.

What the active items give:

- own, runeword and socketed item stats, and per level variants;
- the own set bonus lists of a set item, unlocked by the active pieces of its set (below);
- the properties of the runes and gems in sockets (`gems`, by the kind of the item);
- the bonuses of the whole sets (`UniquesAndSets::set_bonuses`).

Two values decide which own set bonus lists the active pieces unlock:

- `SetItemDef.add_func`, the `add func` column of `setitems.txt`:

  | `add func` | The lists are unlocked |
  |---|---|
  | 1 | by the other items of the set worn |
  | 2 | by their number |
  | 0 | never: the item has no list, its `aprop` bonuses are saved in `Item.stats` |

- `Item.set_bonus_mask`: one bit per bonus list of the set item.

`UniquesAndSets::own_bonus_condition` reads `add_func`. It gives what a list needs: a number of pieces, or a given piece.

`properties` turns the properties into stats.

| Function | Visibility | What it does |
|---|---|---|
| `character_totals(kind, character, WeaponSet)`, `mercenary_totals` | public | the totals of every stat of the active items (`StatTotals`), weapon set I or II. The totals are kept by stat and by layer. Per level stats resolved by `op` 2 of `itemstatcost.txt` (`StatDef.op` / `op_stat1`) |
| `character_detailed_totals`, `mercenary_items_detailed_totals` | crate-internal | the same total and the totals of each source (`DetailedTotals`). The two functions above are taken from them. Read by `statistics` for the detail by source |
| `mercenary_skill_bonuses(kind, character, mercenary, skill_id)` | crate-internal | the levels each source of the mercenary adds to a skill (`item_allskills` and `item_nonclassskill` of that skill), from the raw stats of the sources (`source_stats`, shared with the totals). Read by `statistics::mercenary_variant_skill_level` |
| `mercenary_source_stats(kind, character, mercenary)` | crate-internal | those raw stats of each source of the mercenary. Read by `mercenary_skill_bonuses` and `statistics::defense` |
| `character_source_stats(kind, character, WeaponSet)` | crate-internal | the same for the character with a weapon set. Read by `statistics::skills` and `statistics::defense` |
| `character_attributes(kind, character, WeaponSet)`, `mercenary_attributes` | public | the base and effective strength and dexterity of a wearer (`Attributes`): its base values raised by the stats of the active items it can use (`counted`). Read by `check_equip` |
| `character_hit_totals(kind, character, WeaponSet, other)` | crate-internal | the same as `character_detailed_totals`, for the hits of one of two weapons. `other` is the index of the other weapon. The function leaves out the statistics of this other weapon that act on the hits (`StatDef.damage_related`). Read by `statistics::two_weapons` and `statistics::passive_chances` |
| `character_sheet_totals(kind, character, WeaponSet, left)`, `mercenary_sheet_totals(kind, character, mercenary, left)` | crate-internal | the statistics of the items for the values that the sheet gives once with two weapons. `left` is the index of the weapon of the left hand. Its statistics that act on the hits are left out, but its chances to cast and its reanimations (`StatDef::acts_by_itself`). Read by `statistics::damage` |
| `character_totals_without_weapons(kind, character, WeaponSet, weapons)` | crate-internal | the same, for a hit with the shield or with the boots. `weapons` gives the weapons in hand. The function leaves out their statistics that act on the hits. Read by `statistics::shield_and_boots` |
| `mercenary_hit_totals(kind, character, mercenary, other)` | crate-internal | the same for a mercenary with two weapons. Read by `statistics::two_weapons` |
| `counted` | private | the single place that decides which active items a wearer can use (below) |
| `character_counted_items(kind, character, WeaponSet)` | crate-internal | the active items of the character that `counted` keeps. Read by the totals, by the raw stats of the sources and by `statistics::damage` for its weapons |
| `mercenary_counted` | crate-internal | `counted` for the mercenary; also read by `statistics::damage` for its weapon |
| `character_unusable(kind, character, WeaponSet)`, `mercenary_unusable(kind, character)` | public | the indexes of the active items that `counted` drops. Read by `d2r-app` `character_scan` into the ids of `CharacterStats.unusable_items` / `MercenaryStats.unusable_items` |
| `known` | private | the items that the tables of the kind know (`known_items::knows`). The tables must know the base of the item and the bases of its socketed items. Only these items can be active. So an item the scan ignores never counts and is never unusable |

Arguments that several of these functions take:

- `kind` is the `GameKind`, the kind of game. Each function reads the game tables of this kind.
- `mercenary` is a pair `(u16, u8)`. It holds the type and the level of the mercenary. The function `mercenary_level` gives this pair.

`op` is the column of `itemstatcost.txt` giving the operation by which a stat changes another one: 2 is a value per character level. `op_stat1` (`op stat1`) is the first stat it changes.

`DetailedTotals`:

- `total`: the raw stats of every source summed, then the per level stats resolved once;
- `sources`: a `SourceTotals` per `ItemSource`, its per level stats resolved on its own values. `poison_lengths` holds the length of each poison of the source.

The order of the sources (`ItemSource`):

1. each active item (`Item`, its index in `Character.items` or `merc_items`): the worn items by slot, then the charms of the inventory;
2. a set item that has active own set bonuses is followed by them (`OwnSetBonus`);
3. then each whole set, by its first piece (`SetBonus`: its key, its number of active pieces).

`counted` checks each active item in this order:

1. the complete required level, through `describe` `ItemDescriber::item_required_level`;
2. the class, through `equipment::required_class_id`;
3. then the strength and dexterity, through `describe::required_attributes`, with the other items counted.

Items are dropped in rounds, until none drops.

The scan calls `counted` for each value of each weapon set, so a round is kept short:

- the private `Candidate` holds what each item requires, and the statistics that it gives to the strength and to the dexterity. Both are read once per item;
- a round adds up these statistics and the bonuses of the sets. It does not calculate the other statistics.

#### move_buffer

| Item | What it does |
|---|---|
| `ItemReference` | a reference of an item to move |
| `resolve` | finds a reference in the candidate files: found, modified or missing |
| `content_hash` | FNV-1a of the bytes of the item, without the position bits |
| `MoveBuffer` | the move buffer |

#### mercenary_identity

`identity(mercenaries, character, strings, skills, language)` names the mercenary of a character in a language. It gives a `MercenaryIdentity`. The scan stores it in `Snapshot.mercenaries`. The API serves it as `CharacterDetail.mercenary`.

`MercenaryIdentity` holds:

- the name: from `NameFirst`, the key of the first of its names in the strings of the game, plus the name number;
- the kind, the act, the difficulty;
- the variant: `Skill2`, the skill that sets the variant apart;
- dead: whether the mercenary is dead;
- the level and experience bounds.

#### quest_status

`quest_status(index, word)` reads the saved 16-bit word of a quest. It gives `QuestStatus { state: QuestState, reward: Option<QuestReward> }`, serialized in camelCase.

The bits of the word, as constants:

| Constant | Bit | Meaning |
|---|---|---|
| `COMPLETED` | 0 | the quest is completed, its reward received |
| `REQUIREMENTS_MET` | 1 | the requirements are met, the reward not collected yet |
| `RECEIVED` | 2 | the quest was received |
| `SCROLL_READ` | 7 | of "Prison of Ice": Anya's scroll of resistance was read |
| `CLOSED` | 12 | the quest is closed |
| `DONE_IN_CURRENT_GAME` | 13 | the quest was done in the current game |

#### statistics

The statistics of a wearer, [`EF-PERS-08`](../functional/functional-specification.md#ef-pers-08) / [`EF-PERS-09`](../functional/functional-specification.md#ef-pers-09).

The skill statistics of the items read here (`itemstatcost.txt`):

| Stat | What it gives |
|---|---|
| `item_allskills` | "+N to All Skills" |
| `item_addclassskills` | "+N to <class> Skill Levels", the class in its parameter |
| `item_addskill_tab` | "+N to <tab> Skills (<class> Only)": a tree of a class |
| `item_elemskill` | "+N to Fire Skills": the skills of an element (`EType`), of any class |
| `item_singleskill` | "+N to <skill> (<class> Only)": a skill of the class |
| `item_nonclassskill` | "+N to <skill>": a skill of any class |
| `item_aura` | "Level N <aura> Aura When Equipped" |

Values of a wearer:

| Function or type | What it gives |
|---|---|
| `character_statistics(kind, character)` | `CharacterStatistics`: the unused stat and skill points, `base` (the values of the save), `equipped` (with the active items of the weapon set I then II, from `damage::sheet_totals`) |
| `mercenary_statistics` | `MercenaryStatistics`: its `level`, `base` (the values of its type at its level), `equipped` (with the items it wears, from `damage::sheet_totals_of_the_mercenary`). None without a mercenary of known type and experience |
| `StatValues` | the values (below) |
| `character_breakdown(kind, character)` | `[Breakdown; 2]`, weapon set I then II: the detail by source of the values with items |
| `mercenary_breakdown` | `Option<Breakdown>`, the same for the mercenary |
| `mercenary_variant_skill_level(kind, skills, character)` | `SkillLevel` of the variant skill (below) |

`StatValues` holds:

- the attributes;
- the maximum life, mana and stamina (function `maximum`):
  - the base value: the one of the save for a character, the one of its type at its level for a mercenary;
  - plus the flat bonus of the items;
  - plus the vitality (life, stamina) or the energy (mana) of the items, times the rate of the class. `charstats.txt` gives this rate in quarters of a point (`LifePerVitality`, `StaminaPerVitality`, `ManaPerMagic`). A mercenary has no rate: this part is 0;
  - plus the percent bonus of the items. It is taken of the base value and of the flat bonus, without the bonus per character level;
  - the sum is rounded down once, at the end;
- the resistances by difficulty (`Elements<[i32; 3]>`, penalty and cap) and the maximum resistances;
- the speeds, the magic and gold find, the damage reductions.

**Breakdown.**

- `Breakdown` is parallel to `StatValues`: a `Detail` per statistic, `None` where the value is `None`, three per resistance.
- A `Detail` is a list of `Contribution { source, value }`. The parts add up to the value. The private submodule `statistics/shares.rs` turns their exact values into whole points ([Whole points of the parts](rules-implementation.md#whole-points-of-the-parts)).
- It is built from `attributes::character_detailed_totals`.
- `Source`: `Base`, `Quest`, `Item`, `OwnSetBonus`, `SetBonus`, `Skill`, `PassiveAura`, `Synergy`, `Aura`, `Percent`, `Strength`, `Dexterity`, `Penalty`, `Cap`. A `Breakdown` never holds `Strength` nor `Dexterity`. Only the details of the submodules `defense`, `attack` and `damage` below hold them. `Skill` is only in the values of the submodules `with_skills`, `two_weapons` and `selected_skill` below. `Synergy` is only in those of `selected_skill`.
- `Quest` is the +10 per Anya's scroll read (`Character.anya_scrolls`). It counts in the base resistances of the character, in every difficulty. In their detail, it comes right after `Base`.

**Variant skill of the mercenary.** `mercenary_variant_skill_level` calls `skills::mercenary_skill`. It gives `SkillLevel`: `base`, `with_items`, and `detail` (a `Base` line, then the item and set bonus lines). It gives none without a mercenary of known type and experience, or without a variant skill known to `skills`.

**Submodule `statistics/skills.rs`.** It reads `attributes::character_source_stats` and the trees of `SkillsAndClasses::class_skill_tree`.

`skills::character_skills(kind, skills, character, WeaponSet)` gives `CharacterSkills`:

| Field | What it holds |
|---|---|
| `class` | a `CharacterSkill { skill_id, level: SkillLevel }` per skill of the class, in the order of the save (below) |
| `items` | the skills outside the class that an `item_nonclassskill` gives, with a level above 0, by identifier. `item_allskills` and `item_elemskill` of their element raise them too |
| `bonuses` | a `SkillBonus { kind: SkillBonusKind, value, source: Source }` per source and kind that counts for the class (below) |
| `auras` | the auras its active items give when equipped (`item_aura`), by identifier, served as the `ItemSkillLine`s with `aura` true (below) |
| `casts` | the skills that its active items cast by themselves or hold in charges, an `ItemCast` per statistic. `timed_skills` reads them |

A skill of `class`:

- `base` is the points invested of `Character.skills`.
- These stats raise it:
  - `item_allskills`;
  - `item_addclassskills` of its class;
  - `item_addskill_tab` of the tree of the skill;
  - `item_elemskill` of its element (`EType`);
  - `item_singleskill` and `item_nonclassskill` of the skill.
- A skill without points is raised only when one of these last two names it.

`bonuses`:

- the kinds: `AllSkills`, `ClassSkills`, `Tree { page }`, `ElementSkills { element }`, `Skill { skill_id }`, `OtherSkill { skill_id }`, `Aura { skill_id }`;
- the stats of a source of a same kind are summed;
- sorted by source, then kind.

`auras`:

- the level is the level of the stat alone;
- the levels of a same aura are added up;
- one detail line per source.

`skills::mercenary_item_auras(kind, character)` gives the same auras for the mercenary. It reads the items the mercenary wears that count for its statistics (`attributes::mercenary_source_stats`, source indexes in `Character.merc_items`). It is empty without a mercenary of known type and experience. The detail by source is built as for the variant skill.

**Submodule `statistics/defense.rs`.** It gives the defense of a wearer:

- `defense::character_defense(kind, character, WeaponSet, dexterity)` for a character;
- `defense::mercenary_defense(kind, character, base_dexterity, dexterity)` for its mercenary. It gives none without a mercenary of known type and experience.

`dexterity` is the dexterity with the items. `base_dexterity` is the one without them.

Both give a `Defense`:

- `base`: the defense without the items. It is a quarter of the dexterity. A mercenary adds the defense of `hireling.txt` at its level;
- `with_items`;
- `detail`: a `Base` line, then the item and set bonus lines, then a `Dexterity` line. Each armour comes with its own enhanced defense. Every source gives its defense and its defense per level.

The private `Wearer` holds the computation that both share. The sources come from `attributes::character_source_stats` and `attributes::mercenary_source_stats`.

**Submodule `statistics/attack.rs`.** It gives the attack rating of a wearer:

- `attack::character_attack_rating(kind, character, WeaponSet)` for a character;
- `attack::mercenary_attack_rating(kind, character)` for its mercenary. It gives none without a mercenary of known type and experience.

Both give an `AttackRating`:

- `base`: the attack rating without the items. It comes from the dexterity and from the own points of the wearer. `ClassDef.to_hit_factor` gives these points for a character. `Mercenaries::attributes` gives them for a mercenary;
- `with_items`;
- `detail`: a `Base` line, the item and set bonus lines, then the `Dexterity` and `Percent` lines.

The sources come from `attributes::character_detailed_totals` and `attributes::mercenary_items_detailed_totals`. The details are in [Attack rating of the character](rules-implementation.md#attack-rating-of-the-character).

**Submodule `statistics/damage.rs`.** It gives the damages of a wearer:

- `damage::character_damage(kind, character, WeaponSet)` for a character. It gives none with a usable weapon in each hand;
- `damage::mercenary_damage(kind, character)` for its mercenary. It gives none with a usable weapon in each hand. It also gives none without a mercenary of known type and experience.

Both give a list of `Damage`:

- `Damage { kind, min, max, frames, detail }`. `Damage::seconds` and `Damage::tenths` read the length of a poison.
- `DamageKind`: physical, fire, cold, lightning, poison, magic. The kinds at 0 are left out. Only `selected_skill` gives a magic damage. The magic damage of the items does not count for a normal attack.
- `DamagePart { source, min, max }`. Two sources are the bonuses of the attributes:
  - `Source::Strength`: the damage the strength gives, with a weapon or with bare hands;
  - `Source::Dexterity`: the damage the dexterity gives with a weapon. Bare hands have no dexterity bonus.

It is computed from:

- the damage of the wearer without a weapon: `Mercenaries::attributes` for a mercenary, plus `BARE_HANDS_DAMAGE` for a character or a mercenary without a usable weapon;
- the attribute bonuses of a character or a mercenary without a usable weapon: `BARE_HANDS_BONUSES`;
- the sources of `attributes::character_detailed_totals` or `attributes::mercenary_items_detailed_totals`. Their per level stats are resolved, because the elemental maximums per level need it;
- the weapon in its hands: `ItemBase` `one_hand_damage`, `two_hand_damage`, `throw_damage` (for a thrown weapon), `strength_bonus`, `dexterity_bonus` of codec_tables, from `weapons.txt`.

**Submodule `statistics/advanced.rs`.** It gives the lines of the advanced statistics. They are the lines of the Advanced Stats screen of the game. The application adds the lines of the auras, of the chances to cast and of the reanimations. Its functions are:

- `advanced::character_advanced_lines(kind, character, WeaponSet, language)` for a character;
- `advanced::mercenary_advanced_lines(kind, character, language)` for its mercenary. It gives none without a mercenary of known type and experience;
- `advanced::speed_lines(tables, skills, language)` for the speeds that the passive skills, the auras and the skills with a duration give. Only `with_skills` calls it, for the character and for its mercenary.

An `AdvancedLine` holds the statistic, its layer, its value, its text in the language asked and its `Detail`. The details are in [Advanced statistics](rules-implementation.md#advanced-statistics).

**Submodules `statistics/passives.rs` and `statistics/with_skills.rs`.** They give the values of a character with its passive skills and the active auras, and those of its mercenary:

- `with_skills::character_with_skills(kind, character, WeaponSet, AuraChoice, language)` gives a `WithSkills`: the maximum life, mana and stamina, the resistances and their maximums, the defense, the attack rating, the damages and the advanced lines that a skill changes. It gives none when the skills change nothing.
- `with_skills::mercenary_with_skills(kind, character, WeaponSet, AuraChoice, language)` gives a `WithSkills` for its mercenary, which has no maximum mana nor stamina. Its passive skill counts, and the active auras, those of the character included. The `WeaponSet` is that of the character. It changes the auras of the character.
- `passives::passive_bonuses(tables, skills, levels)` gives the statistics of each passive skill that counts. It reads the levels of `skills::character_skills`, or the skill given by `skills::mercenary_skill`, and the formulas of `SkillEffects`. It is internal to `statistics`.
- `passives::weapon_mastery(tables, skills, levels, weapon)` gives what the masteries of a weapon add to the attack rating and to the damage.
- `skill_bonuses::SkillBonuses::of(kind, character, WeaponSet, AuraChoice)` gathers what the passive skills, the auras and the active skills with a duration of a character give. It is internal to `statistics`. `with_skills`, `two_weapons` and `selected_skill` use it.
  - `without_weapon` gives the bonuses that depend on no weapon.
  - `with(weapon)` adds the masteries of a weapon. It calls `weapon_mastery`.
  - `active` gives the bonuses of the active auras, then those of the active skills with a duration.
  - `keep_for_the_shape(shape)` leaves out the active bonuses that a selected skill does not have in its shape. It calls `shapes::stays_with_the_shape`.
- `skill_bonuses::SkillBonuses::of_the_mercenary` gathers the same for the skills of a mercenary. It holds no passive skill nor mastery. `attacker`, `with_skills` and `two_weapons` call it.

`Bonuses` of `statistics` holds the bonuses of a wearer by `Source`. It comes from the `DetailedTotals` of the items. `Bonuses::and_skills` adds the skills to it, as sources of kind `Source::Skill`, then the bonuses of the auras that are not active, of kind `Source::PassiveAura`, then the active auras, of kind `Source::Aura`. The code computes the breakdown, the attack rating and the advanced lines from a `Bonuses`, with or without the skills. The details are in [Passive skills in the statistics](rules-implementation.md#passive-skills-in-the-statistics).

**Submodule `statistics/passive_lines.rs`.** `character_passive_lines` gives the passive skills of a character whose effect no value of the sheet shows, with the texts of the game. It takes the skills of `counted_passives`, which reads the statistics of `passives::passive_statistics` and checks the weapons. It takes the texts of `SkillsAndClasses::skill_description`. `character_scan` of `d2r-app` calls it. The rules are in [Lines of the passive skills](../functional/calculation-engine.md#lines-of-the-passive-skills).

**Submodule `statistics/passive_chances.rs`.** `character_passive_chances` groups the chances of critical strike and of pierce of the passive skills with those of the items. It takes the skills of `passive_lines::counted_passives` and the lines of `advanced::character_advanced_lines`. With two weapons, it also takes the statistics of the hits of the left one (`attributes::character_hit_totals`). It gives the `PassiveChance`s, and the advanced lines that no chance counts. `character_scan` of `d2r-app` calls it. The rules are in [Critical strike and pierce](../functional/calculation-engine.md#critical-strike-and-pierce).

**Submodule `statistics/auras.rs`.** It tells which auras can act on a character and on its mercenary:

- `auras::available_auras(kind, character, WeaponSet, AuraChoice)` gives the auras of the character, of its items, of its mercenary and of the items of its mercenary. Each `AvailableAura` holds its level and the statistics it gives.
- `AuraChoice::by_default(available)` gives the choice of a user who has not chosen yet: every aura but those of the character itself.
- `AuraChoice` holds one aura of the character for each weapon set. The other auras are the same for both. Its field `timed` holds the skills with a duration that the user chose.
- `auras::active_auras(available, choice, WeaponSet)` keeps the auras that an `AuraChoice` switches on with a weapon set. The same aura counts once.
- `auras::available_mercenary_auras(kind, character, WeaponSet, AuraChoice)` gives the auras that can act on its mercenary, with what each one gives to it. The auras that the mercenary bears come first.
- `auras::aura_bonuses(available, choice, WeaponSet)` gives the active auras as sources. `skill_bonuses` calls it for a character. `SkillBonuses::of_the_mercenary` calls it for its mercenary.
- `auras::permanent_bonuses(tables, skills, levels, active)` gives the statistics that some auras give when they are not active. `skill_bonuses` calls it.

`character_scan` of `d2r-app` computes the values with the default `AuraChoice`, or with the one of the request. The aura of the character comes from its right button in both cases. The details are in [Auras that act on a character](rules-implementation.md#auras-that-act-on-a-character).

**Submodule `statistics/timed_skills.rs`.** It tells which skills with a duration a character can have active, and what they give:

- `timed_skills::available_timed_skills(kind, character, AuraChoice)` gives the `TimedSkill`s of the character, a list per weapon set shown. Each one holds its level, the weapon set that gives this level, the item that casts it, the lines that it excludes, the group of its state, the skill of the shape that it asks for, whether it reaches the mercenary, and whether it is active.
- `timed_skills::available_mercenary_timed_skills(kind, character, AuraChoice)` gives the `TimedSkill`s that the items of the mercenary cast, in one list.
- `timed_skills::levels_with` and `timed_skills::mercenary_skills_with` give the levels of the skills, raised by Battle Command when it is active. `auras`, `passive_lines` and `skill_bonuses` read them. `timed_skills::counted_level` and `timed_skills::counted_level_of_the_mercenary` give the one of a selected skill.
- `timed_skills::TimedCaster` gives the statistics of the active skills, one source per skill. `skill_bonuses` calls it for the character and for its mercenary.

`character_scan` of `d2r-app` computes the values with the active skills of the `SheetChoice`, none by default. It serves the list of the skills, and the one of the items of the mercenary. The rules are in [Skills with a duration](../functional/calculation-engine.md#skills-with-a-duration). The details are in [Skills with a duration](rules-implementation.md#skills-with-a-duration).

**Submodule `statistics/two_weapons.rs`.** It gives the values of a wearer with each of its two weapons:

- `two_weapons::character_two_weapons(kind, character, WeaponSet, AuraChoice)` for a character;
- `two_weapons::mercenary_two_weapons(kind, character, WeaponSet, AuraChoice)` for its mercenary. The active auras count, those of the character included. The skill of the mercenary itself does not count, except an aura: no passive skill of a mercenary changes these values. The `WeaponSet` is that of the character. It changes the auras of the character.

`two_weapons::with_hands_exchanged(kind, character, exchanged)` gives a copy of the character with its two weapons exchanged, for the simulation of the sheet.

The first two give a `HeldWeapon` for each weapon. A `HeldWeapon` holds the attack rating and the damages with this weapon, with the items then with the skills. Both return `None` without a usable weapon in each hand. They read:

| What | For the character | For the mercenary |
|---|---|---|
| the statistics that count for the hits of a weapon | `attributes::character_hit_totals` | `attributes::mercenary_hit_totals` |
| the masteries of the weapon | `skill_bonuses::SkillBonuses` | none |
| the auras and the active skills with a duration | `skill_bonuses::SkillBonuses` | `SkillBonuses::of_the_mercenary` |
| the values | `attack::character_rating` and `damage::weapon_damage` | `attack::mercenary_rating` and `damage::mercenary_weapon_damage` |

The details are in [Two weapons in hand](rules-implementation.md#two-weapons-in-hand) and [Two weapons of a mercenary](rules-implementation.md#two-weapons-of-a-mercenary).

**Submodule `statistics/selected_skill.rs`.** It gives the values of a character, or of its mercenary, with a skill selected:

- `selected_skill::character_selected_skill(kind, character, WeaponSet, AuraChoice, skill_id)` gives a `SelectedSkill`. It gives none for a skill whose calculation is not known.
- `selected_skill::mercenary_selected_skill(kind, character, WeaponSet, AuraChoice, skill_id)` gives the same for a skill of its mercenary. The `WeaponSet` is that of the character.
- `selected_skill::character_item_auras(kind, character, WeaponSet, AuraChoice)` gives the auras of the items that deal damage around the character, with this damage.
- `selected_skill::holy_shield_changes` tells whether an active Holy Shield changes the values of a skill. The function is in `shield_and_boots`, and `selected_skill` exports it.
- `SelectedSkill::OtherWeaponNeeded`: the skill asks for a weapon that the character does not hold.
- `SelectedSkill::Hits` holds a `SkillHits`. It gives the attack rating and the damages with each weapon that the skill uses. It holds one value for Smite and for a kick.
- `SkillHits.own_damage` holds the damage that the skill deals apart from the hit. Leap Attack, Charged Strike, Lightning Strike and the javelins of the Amazon have one.
- `SelectedSkill::Spell` holds the damages of a spell. It has no weapon and no attack rating.
- `SelectedSkill::Lasting` holds a `LastingSpell`. It gives the damage per second of a spell. It also gives its damage at once when the spell leaves a missile.

It reads `skill_screen` and `skill_use` for the skill, and `SkillBonuses` for the other bonuses. `skill_buttons_dto` and `mercenary_skills_dto` of `d2r-app` call it. The details are in [Values of a selected skill](rules-implementation.md#values-of-a-selected-skill).

**Submodule `statistics/attacker.rs`.** It is private to `statistics`. `Attacker` is who uses the skill, a character or its mercenary. `selected_skill` has one calculation for both. It asks `Attacker` for what differs:

| What | For the character | For the mercenary |
|---|---|---|
| the levels, the passive skills and the auras (`bonuses`) | `SkillBonuses::of` | `SkillBonuses::of_the_mercenary` |
| the items (`items`, `hit_totals`) | `attributes::character_totals`, `character_detailed_totals`, `character_hit_totals` | `attributes::mercenary_items_totals`, `mercenary_items_detailed_totals`, `mercenary_hit_totals` |
| the weapons (`weapons`) | `damage::held_weapons` | `damage::mercenary_held_weapons` |
| the attack rating (`rating`) | `attack::character_rating` | `attack::mercenary_rating` |
| the damages (`damage`) | `damage::weapon_damage` | `damage::mercenary_weapon_damage` |

**Submodule `statistics/mercenary_skills.rs`.** It gives the skills of a mercenary:

- `mercenary_skills::mercenary_skills(kind, character)` gives its skills with their levels, as `CharacterSkill`.
- `mercenary_skills::ShownMercenarySkills::of(kind, character, asked)` gives three skills: the attack skill whose values are shown, the default attack skill and the aura.

`mercenary_skills_dto` of `d2r-app` calls them. The details are in [Skills of the mercenary](rules-implementation.md#skills-of-the-mercenary).

**Submodule `statistics/shapes.rs`.** It holds the shapes of a Druid, `Shape`:

- `shapes::possible_shapes(kind, character, WeaponSet, skill_id)` gives the shapes in which a character can use a skill.
- `shapes::shape_bonuses` gives what the shape adds, from the active skill of the shape when there is one. Only `selected_skill` calls it.
- `shapes::stays_with_the_shape` tells whether an active skill counts for a selected skill that asks for a shape.

**Submodules `statistics/usable_skills.rs` and `statistics/button_choice.rs`.** They give the skills of the two skill buttons:

- `usable_skills::usable_skills(kind, character, WeaponSet)` gives the skills that a character can put on a button, `UsableSkill`. It reads the levels of `skills` and the columns of `skill_buttons`.
- `button_choice::ChosenButtons::of(usable, saved, asked)` gives the skills of the two buttons of a weapon set. It chooses them from those that the user asks for (`asked`) and those of the save (`saved`).
- `ChosenButtons::own_aura(usable)` gives the aura of the character for this weapon set.

`skill_buttons_dto` of `d2r-app` calls them. The details are in [Skills of the two buttons](rules-implementation.md#skills-of-the-two-buttons).

**Submodule `statistics/shield_and_boots.rs`.** It is private to `statistics`. Only `selected_skill` uses it. `character_strike` gives the values of two groups of skills:

- Smite, which hits with the shield;
- Dragon Talon, Dragon Flight and Dragon Tail, which hit with a kick.

It reads:

| What | Where |
|---|---|
| the shield and the boots that count | `attributes::character_counted_items` |
| the bonuses of the items, without those of the hits of the weapons | `attributes::character_totals_without_weapons` |
| the passive skills and the auras | `skill_bonuses::SkillBonuses` |
| the damage of Holy Shield | `spell_damage::Caster` |
| the sum of the kick and of its fire | `spell_damage::joined` |
| the values | `attack::character_rating`, `damage::shield_damage` (Smite) and `damage::kick_damage` (a kick) |

The details are in [Smite and the kicks](rules-implementation.md#smite-and-the-kicks).

**Submodule `statistics/spell_damage.rs`.** It is private to `statistics`. `selected_skill` and `shield_and_boots` use it:

- `Caster::own_damages` gives the damages that a skill deals by itself. They are the whole damage of a spell.
- `Caster::around` gives the damage that an aura deals around its bearer.
- `joined` adds them to the damages of the weapon, for a skill that hits with a weapon.
- `Caster::part_of` turns a percent of a physical damage into the damage of an element. Vengeance needs it.
- `Caster::per_second` and `Caster::missile_per_second` give a damage per second.

**Submodule `statistics/lasting_damage.rs`.** Some calculations of `descdam` (the number of the damage calculation in `skilldesc.txt`) give a damage per second. This submodule tells which ones, and how each one counts:

- `Lasting::of` reads the number of the calculation. `Lasting::spell` calculates the values with a `Caster`. Only `selected_skill` uses them.
- `LastingSpell` is the result.

The details are in [Damage per second of a spell](rules-implementation.md#damage-per-second-of-a-spell).

**Where `d2r-app` reads them.** `d2r-app` `character_scan` puts:

| Value of `statistics` | Into |
|---|---|
| the statistics | `CharacterDetail.stats` / `mercenary_stats` |
| the breakdowns | their `equipped_sources` |
| the defense | `CharacterStats.defense` / `MercenaryStats.defense` (`d2r-app` `DetailedValue::of_defense`) |
| the attack rating | `CharacterStats.attack_rating` / `MercenaryStats.attack_rating` (`DetailedValue::of_attack_rating`) |
| the damages | `CharacterStats.damage` / `MercenaryStats.damage` (`SourceNames::damages`) |
| the advanced statistics | `CharacterStats.advanced` / `MercenaryStats.advanced` (`AdvancedStatLine::new`) |
| the values with the passive skills | `CharacterStats.with_skills` (`StatsWithSkills::new`) |
| the values of each of two weapons | `CharacterStats.two_weapons` / `MercenaryStats.two_weapons` (`WeaponStats::new`) |
| the variant skill level and the item auras (`skills::mercenary_item_auras`) | `MercenaryInfo` (`MercenaryInfo::new`, `MercenaryAura::new`), named by the `SkillNames` of the item language, their sources named as those of the statistics |

### d2r-app modules

Use cases and ports, one folder per domain. A parent file such as `scan.rs` holds the use case and declares the submodules of its folder.

#### Layers of the modules

A top-level module of `d2r-app` is a file or a folder directly under `crates/d2r-app/src`. Each one has a layer. A module may only cite a module of a strictly lower layer. A citation is a `crate::` path. Test code does not count. A link between two modules of the same layer is refused too.

| Layer | Modules |
|---|---|
| 0 | `time`, `page_size`, `error_chain`, `saves_write_lock`, `folder_opener`, `exclusive_work`, `storage_layout` |
| 1 | `save_store`, `history`, `game_process` |
| 2 | `error_messages`, `save_files` |
| 3 | `settings` |
| 5 | `scan`, `logs` |
| 6 | `archive`, `collection`, `export`, `item_move`, `spare` |
| 7 | `backup`, `data` |
| 8 | `favourites` |
| 9 | `inbound` |
| 10 | `facade` |
| 11 | `testing` |

- The source of truth is `backend/quality/app-layers.txt`. This table copies it.
- The sub-sections below say what each module does.
- The layers gate of `cargo xtask verify` checks the rule. [testing.md](../development/testing.md#step-1-layers-of-the-modules-of-d2r-app) describes it.
- A new top-level module gets its line in that file and its place in this table.

#### Ports of d2r-app

| Port | Module | What it does | Adapter |
|---|---|---|---|
| `SaveStore` | `save_store` | reads the saves: folder listing, kind, date and size of an entry, content of a file; `list_with_kinds` (below) | `FsSaveStore` |
| `SaveWriter` | `save_store` | moves an entry, creates and deletes a folder, `copy_new_file` (below); never overwrites | `FsSaveStore` |
| `SaveRewriter` | `save_store` | copies, writes, replaces and deletes a file, overwriting: for the item move, and to delete the files a restore copied when it is undone | `FsSaveStore` |
| `SettingsStore` | `settings::settings_store` | the file of the settings, `settings.json` | `JsonSettingsStore` |
| `HistoryStore<T>` | `history::history_store` | the file of a history, `T` its content: `ScanHistoryData` or `BackupHistoryData` | `JsonHistoryStore` |
| `Clock` | `time::clock` | `now`, `utc_offset_seconds`, `local_date_time` | `SystemClock` |
| `GameProbe` | `game_process` | looks for the game process | `ProcessProbe` |
| `GitClient` | `backup::git_sync` | runs git | `ProcessGit` |
| `BackupTarget` | `backup` | `copy_files`, `delete_file`, `delete_folder` (below) | `FsBackupTarget` |
| `Trash` | `backup::trash` | `send_to_trash`: sends a folder to the Recycle Bin, from where the user can put it back | `RecycleBin` |
| `CommitSaves` | `backup` | the commit after a backup | `GitSync` (in `d2r-app`) |
| `TableWriter` | `export::table` | the sheets become the bytes of a file, in memory, one adapter per format | `CsvZipWriter`, `XlsxWriter` |
| `MoveBufferStore` | `item_move::buffer_store` | loads and saves the references of the move buffer of a game mode | `JsonMoveBufferStore` |
| `FavouritesStore` | `favourites::favourites_store` | `load`, `save`, `rename`, `delete` the favourite lists of a game mode | `JsonFavouritesStore` |
| `CollectionStore` | `collection::collection_store` | `load` the collection of a game mode (not started, started, or unreadable with its reason), `save` it | `JsonCollectionStore` |
| `DatedCollectionStore` | `collection::dated_store` | the dated collection of a game mode: `load_dated` (absent, kept, or unreadable with its reason), `save_dated`, `delete_dated`, `set_aside_dated`; its trophies: `trophies`, `save_trophies`, `add_trophy` | `JsonCollectionStore` |
| `CollectionCopyStore` | `collection::copy_store` | the backups of the collections, in the dated folders: the global collection, the dated collection and the trophies of a mode, and `set_aside` (below) | `JsonCollectionStore` |
| `DataFolder` | `data::data_folder` | the data folder as a whole, for the export and the import of the data (below) | `FsDataFolder` |
| `LogLevelSwitch` | `settings::log_level` | `set` changes at once the lowest level written to the logs | `LevelSwitch` (in `d2r-server` `logging`) |
| `LogFiles` | `logs::log_files` | `lines(number)`: the lines of the current log file (0), then of each rolled one; nothing for a file that does not exist. The facade holds two `LogFiles`: one for the backend, one for the overlay | `LogFolder` |
| `FolderOpener` | `folder_opener` | `open` shows a folder to the user; used for the folder of the logs and for the folders of the backups (`backup::explorer`) | `InExplorer` (in `d2r-server` `browser`) |

**`SaveStore::list_with_kinds`** lists a folder with the kind of each entry (`ListedEntry`, `EntryKind`: file, folder, other), in one call. Every store writes its own `list_with_kinds`.

**`copy_new_file`** copies a file to a new one and keeps its date. It goes through `<to>.tmp`, then a rename. It is refused if the target exists. The temporary file is removed after a failure.

**`BackupTarget`:**

| Method | What it does |
|---|---|
| `copy_files` | copies the files given, missing or changed, into a dated folder. Returns those whose copy is not up to date |
| `delete_file` | removes one file of a backup |
| `delete_folder` | deletes a whole dated backup for good, without the Recycle Bin |

**`CollectionCopyStore`:**

| Method | What it does |
|---|---|
| `load_copy` | reads the backup of a collection from a file of a dated folder, without a log |
| `save_copy` | writes the backup of a collection, creates its folders, and gives its size |
| `load_dated_copy` | reads the backup of a dated collection from a file of a dated folder: absent, kept, or unreadable with its reason, without a log |
| `save_dated_copy` | writes the backup of a dated collection, creates its folders, and gives its size |
| `load_trophies_copy` | reads the backup of the trophies, sorted by start date (none without a file), without a log |
| `save_trophies_copy` | writes the backup of the trophies, creates its folders, and gives its size |
| `set_aside` | copies the file of the collection of a mode, as it is, to a new file of the data folder, before a restore |

**`DataFolder`:**

| Method | What it does |
|---|---|
| `exported_files` | reads the files an export holds, as they are on the disk |
| `zip` | writes them with the manifest |
| `unzip` | reads the entries of a zip |
| `read_manifest` | reads its manifest |
| `check` | checks a file with the reader of its kind |
| `exists` | tells whether a file is on the disk |
| `write` | replaces a file |
| `trophies` | reads the trophies of a mode, for the import |
| `write_trophies` | replaces the trophies of a mode with the merged list of the import |
| `dated` | reads the dated collection in progress of a mode |
| `set_aside_dated` | copies the file of the dated collection in progress of a mode, as it is, to a new file of the data folder |
| `delete_dated` | deletes the file of the dated collection in progress of a mode, ended by a trophy of the zip |

#### Root of d2r-app

| Module | What it does |
|---|---|
| `facade.rs` + `facade/` | `AppFacade`, the application facade, split into one file per inbound port (below) |
| `inbound.rs` + `inbound/` | the inbound ports (below) |
| `save_files` | save files and folders through the `SaveStore` port: files of a character, archive folders, resolution of a folder name |
| `save_store` | the ports `SaveStore`, `SaveWriter`, `SaveRewriter` (see [Ports of d2r-app](#ports-of-d2r-app)). `SaveError` tells why a save could not be read: its file (`Store`) or its content (`Format`) |
| `archive` + `archive/archive_dto.rs`, `archive/archive_error_reports.rs` | `ArchiveService` moves the files of a character together between the root of the saves and the archive folders. It also creates, renames and deletes the archive folders. `archive_dto`: the API DTO `MoveResult`, a character moved by the archiving. `archive_error_reports`: the code and the en / fr text of each `ArchiveError` |
| `saves_write_lock` | `SavesWriteLock` (below) |
| `page_size` | `PageSize<LARGEST, USUAL>`, the number of rows of a page (below) |
| `exclusive_work` | `ExclusiveWork`, the kinds of work done while no backup runs: `BackupDeletion`, `CollectionRestore`, `DataImport` (see `recorded_backups` of [backup/](#backup)) |
| `storage_layout` | the places shared by the backups and the domains that read them. `DatedFolder { day, date, path }` is a dated folder of the backup folder. `SET_ASIDE_DIR` is the folder `set-aside` of the data folder |
| `error_messages` | `ErrorCode`, `ErrorReport` and the trait `ToErrorReport`. `ErrorCode` lists every code (`listed_codes!`). The module also gives the texts of the save reading errors (`read_error_message`, `save_error_message`) and the helpers that build a report. The module cites no domain. Each domain reports its own errors in a file `<topic>_error_reports.rs` of its folder |
| `error_chain` | `ErrorChain`: an error followed by the chain of its sources, for the logs |
| `folder_opener` | the port `FolderOpener`, a folder opened in the Explorer: the folder of the logs (`LogCommands::open_logs_folder`) and the folders of the backups (`backup::explorer`) |
| `game_process` | `GameProcess`; the port `GameProbe` |
| `testing.rs` + `testing/` | tests and `testing` feature only: the hand-written fakes of the ports, `log_capture` and `bounded_wait` (below) |

**`PageSize`.**

- `PageSize<LARGEST, USUAL>` is the number of rows of a page, from 1 to `LARGEST`. It is `USUAL` by default.
- `new` builds it and gives nothing out of the range. So a page size is valid wherever it is held.
- Its two uses:

  | Type | Range | Default | Module |
  |---|---|---|---|
  | `HistoryPageSize` | 1 to 100 | 20 | `history::history_store` |
  | `ItemPageSize` | 1 to 1000 | 100 | `scan::search_index` |

**`testing`.** Tests and `testing` feature only. Its submodules are hand-written fakes of the ports, plus `log_capture` and `bounded_wait`:

- clock, disk, save_store, save_rewriter, move_buffer_store, favourites_store;
- settings_store, history_store, table_writer, log_levels, log_files, folder_opener;
- backup_target: `FakeBackupTarget`, the fake of the port `BackupTarget`;
- bounded_wait: `received` waits for a signal. A test waits for the signal of a fake, or a fake waits for the signal of the test. The wait lasts at most `WAIT` (10 seconds). Without a signal, the test fails with a message that names what was awaited;
- trash: `FakeTrash`, the fake of the port `Trash`. `during_next_send` runs a test action while the next path is sent to the Recycle Bin;
- collection_store: `FakeCollectionStore`.
  - As the fake of `CollectionStore`: a collection per mode in memory, unreadable or unwritable on demand, writable again, number of reads and writes.
  - As the fake of `CollectionCopyStore`: backups by file in memory (of a collection, a dated collection or trophies), an unreadable one, some that cannot be written, each one `COPY_SIZE` bytes.
- dated_collection_store: `FakeDatedCollectionStore`, the fake of `DatedCollectionStore`: a dated collection and trophies per mode in memory, unreadable on demand, writes or deletions that fail on demand.
- data_folder: `FakeDataFolder`.
  - The files of the data folder in memory, one unreadable on demand.
  - A zip written as text: the manifest and the paths of its files.
  - For the import: a zip of text read back, a check result per content, a write that fails on demand or runs a hook.
  - Its trophies are those of a `FakeDatedCollectionStore` given to it (`with_dated_store`).

**`AppFacade`.**

- It builds the use cases from its outbound adapters (`Ports`, `Adapters`, `Setup`), the move buffer store, the favourites store, the collections store, the store of the dated collections (`Ports::DatedCollections`) and the data folder included.
- It implements every inbound port.
- It owns one `BackupSnapshots`: the snapshot of the last backup read, apart from the library.
- It owns a `RestoreService` over the save store, the game probe, the clock, the library as `Invalidate` and the shared `SavesWriteLock`.
- `copies_dir` gives the backup folder of the current settings, trimmed by `local_path` and made absolute by `absolute`. `BackupService::run` builds the folder where it writes the backups the same way. A blank folder is refused (`NoBackupFolder`).
- `existing_copies_dir` also refuses a backup folder that the `SaveStore` does not find (`BackupDirNotFound`). It answers `Application::backup_dir_exists` (`dirExists` of `GET /api/backup`) and `open_backup_folder`.

**Files of the facade** (`facade.rs` + `facade/`). The facade is split by inbound port. Each file of `facade/` holds the `impl` of one port for `AppFacade`, except `dated_collections.rs`. The private functions that only this port uses are in the same file.

`facade.rs` keeps what these files share:

| Item of `facade.rs` | What it is |
|---|---|
| `Ports` | the outbound ports of the application, as one set of adapter types |
| `Adapters` | the adapters of these ports |
| `Setup` | what configures the facade besides its adapters: the configured settings, the Windows profile, the home folder, the data folder, whether `GIT_SSH_COMMAND` is set |
| the type aliases `Library`, `Game`, `Git`, `Scans`, `ScanSchedule`, `Copies`, `CopySchedule` | the use cases written over the adapter types of `Ports` |
| `AppFacade` | the struct that holds the use cases |
| `new` | builds the use cases and reads the settings and the histories. It scans nothing and schedules nothing |
| `Shared` | the parts every use case is built over: the settings, the save files, the clock, the library of the saves, the game and the lock of the writes. Each use case takes a clone of the parts it needs |
| `read_settings` | reads the settings from their file over the configured ones. It looks for the folder of the saves when none is set. It applies the level of the logs |
| `shared_parts` | builds the `Shared` parts: the library of the saves, the game and the lock of the writes |
| `shared_collections` | builds the `SharedCollections` over the files of the collections. The routes, the scans and the backups see the same collections |
| `recorded_scans` | builds the `RecordedScans` and reads the history of the scans. It sets the step after each scan. This step runs `refresh_favourite_lists` first, then `record_collections` |
| `refresh_favourite_lists` | refreshes the favourite lists of the mode of a snapshot |
| `record_collections` | records the finds of a snapshot in the collection of every mode |
| `scan_schedule` | builds the `ScanScheduler` |
| `git_sync` | builds the `GitSync` of the git repository of the saves |
| `recorded_backups` | builds the `RecordedBackups` and reads the history of the backups |
| `copy_schedule` | builds the `BackupScheduler` |
| `archive_service` | builds the `ArchiveService`, which archives the characters |
| `restore_service` | builds the `RestoreService`, which restores the backups |
| `move_service` | builds the `MoveService`, which moves the items between the saves |
| `start_scans` | schedules the scans following the settings, then scans at once |
| `start_backups` | schedules the backups following the settings, then backs up at once when the backup is active and asked at startup |
| `snapshot_of` | the snapshot of the saves of given settings |
| `with_buffer` | runs a work with the `BufferService` of the mode shown, the current settings and their snapshot |
| `copies_dir`, `existing_copies_dir` | the backup folder of the settings (above) |

The files of `facade/`:

| File | What it implements | What it is for |
|---|---|---|
| `application.rs` | `Application` | the reads of the routes: the settings, the snapshot of the saves, the state of the scans and of the backups, the histories, the game, the git repository, the export of the inventory |
| `archive_commands.rs` | `ArchiveCommands` | the characters moved between folders, the archive folders created, renamed and deleted |
| `backup_commands.rs` | `BackupCommands` | the backup settings changed, the daily backup planned again, a backup run |
| `buffer_commands.rs` | `BufferCommands` | the move buffer: an item added or removed, the buffer listed and cleared |
| `collection_commands.rs` | `CollectionCommands` | the collection of the mode shown, its novelties, its backups and their restore, its dated collection |
| `data_commands.rs` | `DataCommands` | the data folder exported, a zip of the data inspected and imported |
| `dated_collections.rs` | no port: public functions of `AppFacade` | the dated collection of the mode shown started, deleted and read. `CollectionCommands` calls these functions |
| `favourites_commands.rs` | `FavouritesCommands` | the favourite lists of the mode shown changed, and their chosen entries put in the move buffer |
| `jobs.rs` | `Jobs` | the jobs the schedulers run: when a job is due next, and its run once it is due |
| `log_commands.rs` | `LogCommands` | the last events of the logs read, the folder of the logs opened |
| `move_commands.rs` | `MoveCommands` | a move or a series of moves previewed, a move executed |
| `restore_commands.rs` | `RestoreCommands` | the backups of the mode shown read, restored, deleted and opened in the Explorer |
| `settings_commands.rs` | `SettingsCommands` | the settings changed, the saves scanned again |
| `tray.rs` | `TrayFacade` | what the menu of the icon reads and runs |

The functions and types these files hold besides the `impl`:

| File | Item | What it does |
|---|---|---|
| `collection_commands.rs` | `collection_service` | builds the `CollectionService`. `dated_collections.rs` calls it too |
| `data_commands.rs` | `data_import` | builds the `DataImport` |
| `data_commands.rs` | `replacing_scan_history` | when the zip holds the history of the scans, runs the write while no scan runs |
| `data_commands.rs` | `dated_written` | tells whether the import wrote or deleted the dated collection of a mode |
| `data_commands.rs` | `Importing` | clears the flag of the import running when the import ends |
| `dated_collections.rs` | `unless_dated_blocked` | refuses a start or a deletion while a backup or another work runs |
| `favourites_commands.rs` | `favourite_lists` | builds the `FavouritesService` |
| `favourites_commands.rs` | `changed_favourites` | makes a change, then answers every list |
| `move_commands.rs` | `resolve` | finds the item an `ItemKey` names in the snapshot |
| `restore_commands.rs` | `backup_dir` | finds the folder of the backup of a day in the mode shown |
| `restore_commands.rs` | `backup_snapshot` | reads the snapshot of that backup |

The tests follow the same split. `facade/tests.rs` holds the fixtures and the functions the tests share. `facade/tests/` holds the tests, one file per file of `facade/`, under the same name.

**Inbound ports** (`inbound.rs` + `inbound/`):

| Port | Adapter | What it does |
|---|---|---|
| `Application` | HTTP | the whole application; the command traits below marked "part of Application" are part of it |
| `ArchiveCommands`, `BackupCommands`, `SettingsCommands` | HTTP | archiving, backup and settings commands |
| `LogCommands` | HTTP, routes `/api/logs…` | `recent_logs` (the last events of the logs of the backend or of the overlay) and `open_logs_folder`. Part of Application |
| `BufferCommands` | HTTP, buffer routes | add, list, remove and clear the move buffer, on the saves folder and in the item language of the settings. Part of Application |
| `MoveCommands` | HTTP, routes of the move | preview and execute a move, the execution under the write lock. Part of Application |
| `RestoreCommands` | HTTP, routes `/api/backup/copies/…` and `/api/backup/open-folder` | the dated backups, their restore, their deletion and the opening of the folders of the backups (below). Part of Application |
| `FavouritesCommands` | HTTP, routes `/api/favourites…` | the favourite lists (below). Part of Application |
| `CollectionCommands` | HTTP, routes `/api/collection…`, `/api/catalogue` and `collectionNovelties` of `GET /api/status` | the collection of the mode shown, and the search of its catalogue (below). Part of Application |
| `DataCommands` | HTTP, routes `/api/data/export`, `/api/data/import/inspect`, `/api/data/import` | the export and the import of the data (below). Part of Application |
| `Jobs` and its `Job`s | timers | the jobs the schedulers run |
| `TrayFacade` and its `LastCopy` | icon, overlay | what the menu of the icon reads and runs, `open_logs_folder` included. `overlay_starts_with_game` reads the setting for the overlay |

`RestoreCommands`:

- `backup_copies`: the dated backups of the backup folder.
- `backup_characters(day)` and `backup_character(day, folder, name)`: the `CharacterInfo` list and the `CharacterDetail` of a backup.
  - They are read through `BackupSnapshots`, in the languages and with the miscellaneous items of the settings, never through the `SaveLibrary`.
  - An unknown character is `RestoreError::CharacterNotFound`.
- `restore_character(RestoreRequest)`: `RestoreService::restore` into the saves folder of the settings. The next snapshot of the saves scans again (`Change`).
- `delete_backup(day)`: `copies::delete_copy` of the mode shown, through `RecordedBackups::unless_running`.
  - It is refused while one of these runs:
    - a backup (`RestoreError::BackupRunning`);
    - another deletion of a backup (`BackupDeletionRunning`);
    - the writes of an import (`DataImportRunning`);
    - a restore of the collection (`CollectionRestoreRunning`).
  - A backup asked meanwhile waits for the end of the deletion.
- `open_backup_folder` and `open_backup_copy_folder(day)`: `backup::explorer::open_in_explorer` opens the backup folder, or the folder of the backup `day` in the mode shown, checked by `day_dir`.
  - A folder is never created.
  - The backup folder must exist (`BackupDirNotFound`).
  - `day_dir` refuses a day it does not find (`BackupNotFound`).

`FavouritesCommands`:

- list, create, rename and delete a list, add and remove an item. Each answers every list, seen through the snapshot of the settings;
- put the chosen entries of a list in the move buffer, through `BufferService::add_items`, in the item language of the settings.

`CollectionCommands` (`inbound/collection_commands.rs`):

- `collection`, `search_catalogue` and `mark_collection_seen`: `CollectionService::view`, `search_catalogue` and `mark_seen` on the snapshot of the current settings, whose mode is the mode shown;
- `collection_novelties(GameMode)`: `CollectionService::novelties` of a mode, read from memory, for the status;
- `collection_copies`: the backups of the collection of the mode shown, in the dated folders (`backup::copies::dated_folders`, then `SharedCollections::list_copies` of `collection::backup_copies`);
- `restore_collection(day)`: the restore of one of these backups (`SharedCollections::restore_copy`, under `RecordedBackups::unless_running`). The replaced file is set aside in the data folder;
- `dated_overview`, `dated_view`, `trophy_view(started_at)`, `start_dated` and `delete_dated`: the dated collection of the mode shown and its trophies. They call the functions of the facade `dated_collections`, `dated_collection`, `trophy`, `start_dated_collection` and `delete_dated_collection`. These functions are in `facade/dated_collections.rs` ([rules-implementation.md](rules-implementation.md#dated-collections)).

`DataCommands`:

- `export_data`: the zip of the data of the data folder (`data::data_export::export_data` over the port `DataFolder` and the clock);
- `inspect_data_import`: what a zip holds next to the data folder;
- `import_data`: the zip written under the locks of the import (`data::data_import`). It takes the choice of the user about a dated collection in conflict. Then the settings, the histories, the collections and the dated collections written are read again.

The facade keeps the collections in a `SharedCollections`. Behind an `Arc`, it holds the store of the collections, the store of their backups, the store of the dated collections and `KnownCollections`. The facade shares it with the step after each scan (`record_scan`) and with `BackupService`. So the routes, the scans and the backups work on the same collections, read once per mode ([rules-implementation.md](rules-implementation.md#the-routes-of-the-collection)).

**`SavesWriteLock`.**

- One in-memory lock. The facade creates it and shares it, by clones, with every service that writes the saves.
- So two writes never cross: a second write waits.
- The backup of the saves (`BackupService`, around the selection of the files and `copy_files`) holds it while it reads the saves.
- The git commit (`GitSync`, from `git add` to the commit read back, the push and the detection of the repository without it) holds it too.

#### scan/

| Module | What it does |
|---|---|
| `scan.rs` (parent) | `item_hash`: the `contentHash` of a record; `MiscItems` and `is_hidden` (below); `occupied_cells` |
| `item_id` | `ItemId`, `OwnerId`: an owner `<folder>/<name>`, and an item by its order number `<folder>/<name>#<n>`; read by `parse`, written by `Display` |
| `item_key` | `ItemKey`, the item id of the API (TASK-49); read by `parse`, written by `Display` (forms below) |
| `numbered_items` | the items of a save numbered as by the scan (below) |
| `item_keys` | `ItemKeys`: the game identifiers of the snapshot, the duplicates and the item each `ItemKey` names (TASK-49) |
| `homonyms` | `mark_homonyms` (below, TASK-50) |
| `character_scan` | scan of a character: its `.d2s`, its information, its items described and located. `statistics_with`: its statistics and the levels of its auras for the choices of a user (`SheetChoice`), the simulated exchange of the two weapons included |
| `stash_scan` | scan of a shared stash: its `.d2i`, its information and counters, its items described and located; `units`, how many items a record holds (the quantity of a stack of the materials tab, otherwise 1), shared by the counters and the numbers of runes of the collection |
| `mode_entries` | `ModeEntries`: what the scan sees of a mode it does not show, for the collection of that mode: the keys of the collection catalogue its saves hold (`Catalogue::key_of_saved`, the items not described), the Chronicles of its shared stashes and the identities of its items |
| `item_identities` | `ItemIdentities`: the identities of the complete items of a mode, for its dated collection (below); `SeenItem`, an entry of the catalogue held by a complete item |
| `item_identity` | `ItemIdentity`, the identity of a complete item (see [collection/](#collection)) |
| `cached_read` | reading of a save through the cache of the parsed files |
| `parse_cache` | the cache, in memory. `ReadFile` keeps the bytes read with their analysis, for the fingerprints |
| `snapshot` | the walk, the fingerprint, the signatures (below) |
| `library` | `SaveLibrary`: the shared snapshot, the triggers; each scan is returned to its caller. `Invalidate`: a port. A service that changed the saves calls it, and the library forgets its snapshot |
| `recorded_scans` | `RecordedScans`: the use case "scan, record the history, then run the step after the scans (the refresh of the favourite lists, then the record of the collections)", under its own `recording` lock |
| `scan_scheduler` | the schedule of the scans |
| `scan_history` | the history of the scans. `ScanFilter`: which scans a page shows, all of them, or only those with a change or with unreadable files |
| `read_queries` | the read queries on a snapshot; `snapshot_status`: the counts and the revision of the status |
| `scan_error_reports` | the code and the en / fr text of each `NotFound` |
| `search_index` | the search index of the items. `ItemQuery`: its filters, its page (from 0) and its size (`ItemPageSize`). The filter `ids` keeps only the items named. The filter `key` keeps only the copies of one group |
| `item_search` | the item search: facets, groups, sort, pages. `found_ids`: the identifiers of the items that a text finds, in the order of the scan. It uses the same `matching` of `search_index` as the item search. `copies_key`: the key shared by the copies of an item |
| `saves_dto` | the API DTOs of the characters, the shared stashes and the folders: `CharacterInfo`, `StashInfo`, `CharacterDetail`, `StashDetail`, `CharacterExperience`, `MercenaryInfo`, `MercenaryAura`, `CarryConflict`, `OccupiedCells`, `FolderInfo` |
| `items_dto` | the API DTOs of the items found by the search: `ItemRecord` with its `OwnerKind` and its `ContentHash`, `ItemPage`, `ItemGroup`, `Facet` |
| `sets_and_uniques_dto` | the API DTOs of the sets, the unique items and the runewords, with the copies owned of each one: `SetInfo`, `SetMember`, `UniqueInfo`, `RunewordInfo`, `SetOwner` |
| `statistics_dto` | the API DTOs of the statistics: `CharacterStats`, `MercenaryStats`, `DetailedValue`, `StatValues`, `Elements`, `StatBreakdown`, `SourceLine`, `SourceKind`, `StatsWithSkills`, `ValueWithSkills`, `AdvancedStatLine`, `DamageLine`, `DamageKind`, `DamageSourceLine`, `WeaponStats`, `MercenaryWeaponStats`, `WeaponStatsWithSkills` (below) |
| `passive_chances_dto` | the API DTOs of the chances of critical strike and of pierce: `PassiveChance`, `PassiveChanceKind`, `ChanceRoll`, `ChanceWeapon`. They are a part of `CharacterStats` |
| `passive_skills_dto` | the API DTO of the passive skills with their lines: `PassiveSkill`. It is a part of `CharacterStats` |
| `timed_skills_dto` | the API DTO of the skills with a duration to choose from: `TimedSkillOption`, with its `TimedSkillItem`. It is a part of `CharacterStats` |
| `auras_dto` | the API DTO of the auras to choose from: `AuraOption` (below) |
| `sheet_choice` | `SheetChoice`: the choices of a user on the sheet of a character. They are the auras, the skills of the buttons, the skill of the mercenary, the skills with a duration, those that the items of the mercenary cast, and the simulated exchange of the two weapons in hand. `SheetChoice::timed_skills_of` reads the two kinds of skills with a duration from the text of a request. The scan uses the default one |
| `skill_buttons_dto` | the API DTOs of the skills of the two buttons: `SkillButtons`, `UsableSkill`, `SkillButton`, `SkillValues`, `SkillHit`, `ConvertedPart` (below) |
| `mercenary_skills_dto` | the API DTOs of the skills of the mercenary: `MercenarySkills`, `MercenarySkill`, `MercenaryAttack`, `MercenaryAuraSkill` (below) |
| `quests_dto` | the API DTOs of the quests and waypoints: `QuestAct`, `QuestLine`, `WaypointLine` (below) |
| `skills_dto` | the API DTOs of the skill trees: `SkillTrees`, `SkillTree`, `SkillCell`, `ItemSkillLine`, `SkillBonus`, `SkillBonusKind` (below) |

- **`numbered_items`.**
  - `character_items` / `stash_items`: the items numbered as by the scan, with their `Origin`. The move and the buffer use them too.
  - `NumberedItem::listed`: the place in the format of `ItemRecord`.
- **`MiscItems`.**
  - `MiscItems::of` reads the settings.
  - `MiscItems::hides` a code of a miscellaneous item (`ItemBase.misc_item`) while they are hidden. The scan, the move and the buffer share this one rule.
  - `is_hidden` tells a record hidden by the scan.
- **`mark_homonyms`.**
  - It fills `CharacterInfo.homonym_folders` with the other folders holding a save of the same name, regardless of case.
  - `SaveLibrary::refresh_locked` calls it after `scan_saves`. `scan_saves` also scans the characters of a dated backup: they keep an empty list.
- **`snapshot`.** It also holds the hidden items and cells of each character and shared stash, and the carry conflicts and statistics of each character, by its identifier. `read_queries::character` and `read_queries::stash` give them back.

**`ItemKey` forms:**

| Form | Example |
|---|---|
| `Game` | `1a2b3c4d` |
| `Duplicate` | `<folder>/<name>#1a2b3c4d` |
| `Compact` | `<folder>/<name>#<n>` |

`statistics_dto`:

| Type | What it is |
|---|---|
| `CharacterStats`, `MercenaryStats`, `StatValues` | the statistics of `CharacterDetail`, made from those of `d2r_core::statistics` |
| `AdvancedStatLine` | a line of the advanced statistics (`CharacterStats.advanced`, `MercenaryStats.advanced`) |
| `DetailedValue` | a defense or an attack rating of a wearer |
| `DamageLine`, `DamageKind`, `DamageSourceLine` | the damages of a wearer (`CharacterStats.damage`, `MercenaryStats.damage`) |
| `WeaponStats`, `MercenaryWeaponStats`, `WeaponStatsWithSkills` | the attack rating and the damages of each of two weapons (`CharacterStats.two_weapons`, `MercenaryStats.two_weapons`) |
| `StatsWithSkills`, `ValueWithSkills` | the values with the passive skills and the auras (`CharacterStats.with_skills`, `MercenaryStats.with_skills`) |
| `StatBreakdown`, `SourceLine`, `SourceKind` | their detail by source, made from a `Breakdown` by `StatBreakdown::new` with `SourceNames` |

- `AdvancedStatLine::new` makes a line from an `AdvancedLine` of `d2r_core::statistics::advanced`.
- `DamageLine::new` makes a line from a damage of `d2r_core::statistics::damage`. `SourceNames::damages` makes the lines of a list of damages.
- The sources of `AdvancedStatLine`, `DetailedValue` and `DamageLine` are named like those of `StatBreakdown`.
- `SourceKind`: `quest` for `Source::Quest`, without name nor pieces. `strength` is in the physical damage only. `dexterity` is in the physical damage, the defense and the attack rating.
- `SourceNames` holds the names, the ids (`ItemRecord.id`, `itemId`) and the slots of the items, the names of the sets and the names of the skills. `with_names` of `character_scan` builds it for a character. The statistics and the skill trees share it.
- `SourceNames::name` gives a `NamedSource`.
- `character_scan` takes these names from the records it described (those of the mercenary after those of the character) and from `ItemDescriber::set_name`, in the item language.

`auras_dto`:

- `AuraOption`: an aura that acts on the character or on its mercenary, of `CharacterDetail.auras`.
- Made by `AuraOption::all` from an `AvailableAuras`: the `AvailableAura`s of the two weapon sets, those of the character and those of its mercenary. This tells which sheet the aura reaches. It names the items of the character or those of its mercenary, by the origin of the aura.
- `AuraSource`: an item that gives the aura (`sources`) or that only raises its level (`levelSources`), with its slot. The origin of the aura chooses the list. `character_scan::slot_of` gives the slot.
- The auras of the character itself are left out. They are on its buttons.
- `origin_text` writes an `AuraOrigin`: `own`, `item`, `mercenary` or `mercenaryItem`. `SourceNames::name` uses it too.
- Stored by the scan in `Snapshot.auras`.
- `aura_choice` makes an `AuraChoice` from the keys of a request, from the aura of the buttons and from the active skills with a duration. `character_scan` calls it.

`skill_buttons_dto`:

- `HeldSkills::of_each_set` finds the skills that the buttons hold with each weapon set. `character_scan` then takes `HeldSkills::own_aura` for the `AuraChoice`. It calls `HeldSkills::with_values` for the DTO.
- `SkillValues::new` makes the values of the API from a `SelectedSkill`.
- `SkillButtons` is a part of `CharacterStats`. So the scan stores it in the snapshot.
- With a `SheetChoice` other than the default one, `read_queries::character` calls `character_scan::statistics_with`. This function computes the statistics again.

`mercenary_skills_dto`:

- `MercenarySkills::new` makes the skills of `MercenaryStats` from a `ShownMercenarySkills`.
- It calls `mercenary_selected_skill` for the values. It makes one call per weapon set of the character for the attack skill, and one call for the aura.
- It uses `SkillValues::new` of `skill_buttons_dto` for the values.
- `character_scan::wearers` calls it, with the names of the items of the mercenary.

`quests_dto`:

- `QuestAct`, `QuestLine`, `WaypointLine`: the quests and waypoints of `CharacterDetail.quests`, by act.
- Made by `QuestAct::all` from `Character.quests` / `waypoints`, `d2r_game_data::quest_names` and `quest_status::QuestStatus` (served as is).
- Named in the interface language. Stored by the scan in `Snapshot.quests`.

`skills_dto`:

- The skill trees of `CharacterDetail.skills`, and the skill bonuses of the items by weapon set, named and sorted by `SkillNames`.
- `SkillNames`: skill and tree names in the item language. The tree and skill targets are in the item language.
- `SourceNames::name` names the source as a `SourceLine`. It is the same `SourceNames` as the statistics, in the same language.
- Made by `SkillTrees::new` from the class tree of `SkillsAndClasses::class_skill_tree` and the `CharacterSkills` of `d2r_core::statistics::skills::character_skills`, for weapon sets I and II.
- The icon of a skill from items comes from `SkillsAndClasses::skill_icon`.
- Stored by the scan in `Snapshot.skills`.

#### backup/

| Module | What it does |
|---|---|
| `backup.rs` (parent) | `BackupService`, which reads the saves through a `SaveStore` and fills one dated folder per game mode, with the backups of the collections of the mode (`SharedCollections`: the global collection from memory, the dated collection and the trophies from its `DatedCollectionStore`); the ports `BackupTarget`, `CommitSaves` |
| `collection_copies` | `copy_collection` and `copy_dated_collections`: the backups of the collections of a game mode into its dated folder (below) |
| `recorded_backups` | `RecordedBackups`: the use case "back up, then record the history", under its own `recording` lock (below) |
| `backup_history` | the history of the backups |
| `mode_files` | `files_by_mode`: the files a backup copies, per game mode, listed through the `SaveStore` port; one character per name and per mode, the most recent (`KeptCharacter`) |
| `older_copies` | `remove_older_copies`: removes from the dated folder of the day the files of a character copied that lie in another of its folders, except for the names of the saves whose content cannot be read |
| `kept_copies` | `remove_old_copies`: deletes for good the dated folders of each group (game mode, or no mode) beyond the number of backups kept. It runs after a backup without error, or when the only failures are saves whose content cannot be read |
| `trash` | the port `Trash` |
| `copies` | the dated backups (below) |
| `explorer` | `open_in_explorer`: opens a folder of the backups found, through the `FolderOpener` port, and logs it (`INFO`). A refused folder is logged (`INFO`) and not opened |
| `restore` | `RestoreService` (below) |
| `restore_dto` | the API DTOs of the restore. `BackupCopy`: a dated backup; `RestoreResult`: a restored character |
| `restore_error` | `RestoreError` (below) |
| `restore_error_reports` | the code and the en / fr text of each `RestoreError` |
| `backup_error_reports` | the code and the en / fr text of `BackupError` |
| `backup_scheduler` | the schedule of the backups |
| `git_sync` | `GitSync`; the port `GitClient`. Each git command is logged with its exit code, a failure with its output. `without_credentials` removes the user name, the password or the token of an `http(s)` address from what is logged |

**`collection_copies`.**

- `copy_collection` copies the collection of a game mode, as the application holds it, into `collection.json` of its dated folder. It goes through the port `CollectionCopyStore`.
- `copy_dated_collections` copies the dated collection and the trophies of the mode, read through the port `DatedCollectionStore`, into `collection-dated.json` and `collection-trophies.json`. A mode without a dated collection, or without a trophy, gets no such file.
- An empty collection, dated or not, is left out when the mode has no character (`CopyTarget::leaves_out`). The trophies are never left out.
- Each file is skipped when the backup of the day already holds it up to date.
- What cannot be read is not copied. It is logged as a `WARN`, like a write that fails. The dated collection and the trophies are logged once, by the store that reads them (`Kept.unreadable_logged`).
- `CollectionCopy` tells what was done with one file. `COPY_FILE`, `DATED_COPY_FILE` and `TROPHIES_COPY_FILE` of `collection::copy_store` name the files.

**`recorded_backups`.**

- `RecordedBackups` is a `Backups` itself. A backup stays running until it is recorded.
- `unless_running` does a work of an `ExclusiveWork` kind (`exclusive_work`) under the same `recording` lock.
- It does nothing while a backup or another work runs. The refusal then names what runs: `None` for a backup, the kind of the work otherwise.
- `idle` tells whether a backup or a work runs, with the same answer. It registers nothing. The start and the deletion of a dated collection are refused when `idle` says something runs.

**`copies`.**

- `dated_folders`: the dated folders of the backup folder, newest first, as `DatedFolder { day, date, path }` (`storage_layout`).
  - Their name is `YYYYMMDD-<suffix>`: a valid date, then the suffix of the mode given (`GameMode::backup_suffix`).
  - The list of the backups of a collection reads them too.
- `list_copies`: the `dated_folders`, each with its number of characters.
  - Their `.d2s` are counted at the root and in the archive folders, without being read.
  - One listing per folder, with the kind of each entry (`list_with_kinds`): the backup folder, each dated folder, each archive folder.
  - No query per file: the number of disk queries follows the number of folders, not the number of files. This keeps the first listing of the dated backups in the Restore window fast while Windows has not yet cached the folders (Backlog task TASK-73).
  - A dated or archive folder that cannot be listed counts none. Only an unlistable backup folder is an error.
- `day_dir`: checks a day and gives its folder. A day is eight ASCII digits forming a date, then the suffix of the mode given. This check also rules out any other path.
- `backup_group`: the group of a dated folder for the removal of the oldest backups: its game mode, none for a valid `YYYYMMDD`, or not a backup.
- `delete_copy`: a day checked by `day_dir`, then its folder sent to the Recycle Bin through the `Trash` port, logged.
- `BackupSnapshots`: a one-slot cache of the snapshot of a backup.
  - Scanned by `scan::snapshot::scan_saves`, with its own `SaveCache`.
  - Kept while the folder, the languages, the miscellaneous items and `quick_fingerprint` do not change.
  - The `SaveLibrary`, its cache and the scan history are never touched.

**`RestoreService`** restores a character of a dated backup into the saves, from a `RestoreRequest { day, folder, name }`:

1. It checks everything first: game, day, folder name, character in the backup, saves folder, characters of that name in the saves, set-aside folder, stray files.
2. It creates the target and set-aside folders.
3. It copies the current character into `set-aside/YYYYMMDD/<Name>-HHMMSS` of the data folder.
4. It checks the copies.
5. It deletes the originals.
6. It copies the files of the backup with `copy_new_file`.

- If one write fails, every write done is undone. A set-aside copy whose original is not back is kept.
- It runs under the `SavesWriteLock`. The library is invalidated once a write was attempted.
- Ports: `SaveWriter` + `SaveRewriter` (deletion of a copied file on rollback), `GameProbe`, `Clock`, `Invalidate`.

**`RestoreError`**: `GameRunning`, `BackupRunning`, `BackupDeletionRunning`, `DataImportRunning`, `CollectionRestoreRunning`, `NotTrashed`, `BackupDirNotFound`, `DifferentGameMode`, `SavesDirNotFound`, `NoBackupFolder`, `BackupNotFound`, `FolderName`, `CharacterNotFound`, `SeveralCharacters`, `SetAsideExists`, `FileExists`, `SetAsideCopyDiffers`, `Interrupted`, `InterruptedSetAsideKept`, `Store`.

#### history/

| Module | What it does |
|---|---|
| `history_store` | the generic port `HistoryStore<T>`; `RunPage` and `page_of`, the page of a history (page from 0, size a `HistoryPageSize`; a page beyond the last one is empty). `page_of` takes the records already filtered, and counts them |
| `guarded` | `Guarded<D>`, private to the crate (below) |

- `Guarded<D>` holds the content of a history, read once from the store. An absent one is empty. An unreadable one is logged and empty.
- It sits behind a lock. The lock stays usable after a thread panicked while holding it.
- `scan::scan_history` and `backup::backup_history` each keep their own records, numbering, retention and store calls over a `Guarded`.

#### item_move/

The item move.

| Module | What it does |
|---|---|
| `save_rewrite` | `rewrite_saves`: one or more saves rewritten all or nothing (below); `RewriteError` |
| `reference_key` | the key of a buffer reference in the API, `<folder>/<file>\|<list>\|<start>-<end>\|<identifier>\|<hash>`, and its reading |
| `move_request` | a move as the API asks it (below) |
| `buffer_store` | the port `MoveBufferStore`: load and save the references of the move buffer of a game mode |
| `save_items` | shared by the move and the buffer (below) |
| `buffer` | `BufferService` (below) |
| `move_answer` | the API DTO of a move: `MovePreview` and its warnings in the interface language; `reserved_for_class` |
| `buffer_view` | the API DTO of the buffer: `BufferView` and its entries |
| `move_log` | the log lines of the moves and of the buffer: `moved`, `refused` (a refusal at `INFO`, a failure at `WARN`: `is_failure`, the codes [`IO_ERROR`](api.md#io-error) and [`MOVE_FAILED`](api.md#move-failed)), `buffered`, `buffer_refused`; `item_at` writes an item as its English name, its owner and its place |
| `move_error_reports` | the code and the en / fr text of each `ItemMoveError` and `InvalidMoveRequest`. They give the reason only, never the name of the item. The interface gives that name |
| `buffer_error_reports` | the code and the en / fr text of each `BufferError` |
| `move_service` + `move_service/series.rs`, `move_service/tests.rs`, `move_service/tests/stash.rs`, `move_service/tests/series.rs`, `move_service/tests/limited_charms.rs`, `move_service/tests/potions.rs` | `MoveService` (below); `ItemMoveError` |

**`rewrite_saves`**, for each save:

1. the original is copied to `<file>.bak`;
2. the new content is written to `<file>.tmp`;
3. it is renamed over the file.

If a rename fails, the files already replaced are put back from their `.bak`.

**`move_request`.**

- The destination is read from `owner`, `place`, `slot`, `cell` (`parse_destination`).
- `parse_series_destination` reads it for an item of a series. Its equipment without a slot becomes `Target::FreeSlot`.
- The content hash is read from its text.
- The request is refused before any save is read.

**`save_items`.**

- `owner_file`: the file of an owner, case ignored.
- `movable`: the check of an allowed source, for an item numbered by `scan::numbered_items`.

**`BufferService`.**

- Add by the API identifier, refusing what the move refuses.
- `add_items`: several items added in their order. Used by the favourite lists.
  - The buffer is loaded and written once, only when an item is added.
  - Each item gets its `BulkOutcome`: `Added`, `AlreadyInBuffer`, or `Refused` with its `BufferError`.
  - A refused item does not stop the others.
- List: the references are checked again in their candidate files. Each entry comes with its `itemId`, its place, and its item described as the scan describes it (in the language given, at the level of its owner).
- `BufferListing::item_ids`: the `itemId`s of the entries, the filter `ids` of an `ItemQuery` for `GET /api/items?buffered=true`.
- Remove, clear.

**`MoveService`.**

- `MoveService::preview`: the checks of a move between characters and shared stashes.
  - `Save`: a character or the tabs of a stash.
  - `MoveGraft`: the list left (`ItemList`) and the one receiving (`Receiving`, a character list or a tab).
  - The order of the checks is below.
- `MoveService::execute`:
  1. the same checks;
  2. the graft;
  3. the control reading of the rewritten files;
  4. `rewrite_saves`;
  5. the library invalidated.
- `MoveService::preview_series`, in `series` (below).

The checks of `preview`, in order:

1. `check_cube`: the Horadric Cube is kept to its own save and out of the cube (`CubeLeavesCharacter`, `CubeIntoItself`), before the checks of the place.
2. `check_hidden`, after `check_cube`: a hidden item is kept out of the shared stashes (`HiddenItemToSharedStash`, while `MiscItems::hides` the item).
3. The files are read again.
4. The cell or the equipment. In an inventory, a second unique charm of the same unique is refused before the cells (`UniqueCharmAlreadyInInventory`).
5. The warnings, and the fingerprint of the item.

`preview_series`:

1. A sequential pass, in the order received.
2. For a grid where an item got `NoRoom`, `placement::packing::pack` runs over the items that come from another save and have no chosen cell.
   - The cells left by the items of the destination moved before them count as free.
   - The destination is taken as it is after the moves that precede the first item searched.
3. A second sequential pass, with the cells found.

#### export/

The inventory export.

| Module | What it does |
|---|---|
| `sheet` | `Sheet`: the sheets of the inventory export, in their order, with a stable key and a label in the interface language. `Sheet::of` sorts a `DescribedItem` into its sheet: `None` for the potions and the throwing potions, never exported. The hidden items are already out of the snapshot |
| `table` | `ExportTable`: a sheet as text (name, headers and rows); the port `TableWriter`; `ExportWriteError` |
| `rows` | `headers`: the 14 column headers in the interface language; `row`: the cells of an `ItemRecord`, in the same order, socketed gems and jewels included |
| `grouping` | `group`: the indexed items sorted into the sheets, in their order, exclusions dropped, empty sheets absent; `json_sheets`: the sheets of the JSON export |
| `format` | `ExportFormat`: key, extension, media type, `parse`. Its refusal `UnknownExportFormat` only carries the value; the route names the `format` parameter |
| `inventory` | `InventoryExport<Z, X, C>`: the two writers and the clock. `export` gives the `ExportFile` of a format: dated name, media type, bytes of the writer or sheets of the JSON; `tables`, `file_name` |
| `export_dto` | the API DTO `ExportSheet`: a sheet of the JSON export, which borrows its items |
| `export_error_reports` | the code and the en / fr text of `ExportWriteError` |

#### data/

The data of the data folder as a whole: the settings, the collections, the dated collections, the trophies, the favourite lists and the histories (Backlog task TASK-88). It does no I/O: the files and the zip go through the port `DataFolder`. Its adapter is `d2r-infra` `data_folder`.

| Module | What it does |
|---|---|
| `data_folder` | the port `DataFolder` and the types of the files (below) |
| `data_export` | `export_data(folder, clock)`: the files of the data folder zipped with a manifest dated by the clock (below) |
| `data_import` | `DataImport`, over the ports `DataFolder` and `CollectionStore` (below) |
| `data_dto` | the API DTOs of the import. `DataImportInspection`: the inspection of an import (`ImportedCollection` with its `CurrentCollection`, `ImportedFavouriteList`, `ImportedHistory`). `DataImportResult`: its result ([data-model.md](data-model.md#import-of-the-data)) |
| `data_error_reports` | the code and the en / fr text of `UnreadableDataFile` and of each `DataImportError` |

Types of `data_folder`:

| Type | What it is |
|---|---|
| `DataFile` | a file an export holds, named by its kind (`Settings`, `Collection(mode)`, `DatedCollection(mode)`, `Trophies(mode)`, `FavouriteList { mode, file }`, `ScanHistory`, `BackupHistory`, `OverlayLog(number)`), with its `path` in the data folder and in the zip |
| `DataFileBytes` | a file of the data folder and its bytes |
| `ExportedFiles` | what an export reads: the files with their bytes, and the logs of the overlay that cannot be read |
| `UnreadableDataFile` | the path and the reason of a file that cannot be read |
| `Manifest` | the version of the application and the date of an export |

`export_data` gives a `DataExportFile` named `d2r-save-manager-data-YYYYMMDD-HHMMSS.zip`, in local time. It leaves out each log of the overlay that cannot be read, and logs a warning for it. It fails on any other file that cannot be read. The export is logged (category `data`).

`DataImport`:

- `check` reads the whole zip before any write, into a `CheckedImport`:
  1. the manifest first;
  2. each path, through `DataFile::parse`;
  3. each file, by `DataFolder::check`. `check` leaves out an `OverlayLog` before this step. The import neither checks nor writes it.
- `inspect` compares it with the data folder (`DataImportInspection`, `data_dto`). For the dated collections, it uses the same modes and the same `decide` as `write`, without a choice. For the trophies of each mode, it gives their number and the number the import adds (`ImportedTrophies`).
- `write` writes its files in the order of the zip. It counts the finds of each collection before and after.
- The trophies of a mode are merged, not replaced. `write` first reads the trophies in place. It adds the trophies of the zip whose start date is new (`merged_trophies`). It writes the list through `DataFolder::write_trophies`. Trophies in place that cannot be read stop the import before its first write. `merged_counting` gives the merged list and the number added, for `inspect` and `write` alike. The result gives that number per mode (`TrophiesImported`).
- Before any write, `write(import, choice)` decides the dated collections of each mode of the zip (`plan`). It uses `collection::dated_restore::decide`. The modes are those of its dated collections, then those of its trophies alone (`CheckedImport::dated_modes`). Then:
  - a conflict without a choice is refused (`DatedChoiceRequired`);
  - a dated collection that is replaced, or ended by a trophy of the zip, is first set aside (`DataFolder::set_aside_dated`);
  - a dated collection is written only when it is put back;
  - a dated collection that is ended and not replaced is deleted after every file (`DataFolder::delete_dated`).
- `DataImportError`: the refusals and the failure.
- The import is logged (category `data`).

The facade (`facade/data_commands.rs`, `DataCommands::import_data`) holds the import together with the rest of the application:

1. the flag of the import running (`AtomicBool`): a second import is refused;
2. the lock of the backups (`RecordedBackups::unless_running`): the import is refused while a backup, a deletion of a backup or a restore of the collection runs. No backup starts before the end;
3. the recording of the scans (`RecordedScans::replacing_history`), when the zip holds the history of the scans, read again after the write;
4. the lock of the writes of the favourite lists;
5. the known collections: the collections of the modes of the zip are forgotten (`KnownCollections::forget`). So are the dated collections it wrote or deleted (`forget_dated`). They are read again from their files at the next use;
6. the settings (`AppSettings::reloaded_after`), when the zip holds them: read again from the file after the write;
7. the history of the backups (`RecordedBackups::reload_history`), when the zip holds it;
8. after the locks: the scheduled scan (`scan_scheduler::follow_settings`) and the daily backup planned again, when the zip held the settings;
9. a scan of the saves (`RecordedScans::refresh`, trigger `Change`), after every import that wrote, even after a failed write. An import refused for a dated collection in conflict reads nothing again and scans nothing.

The memory is read again even when a file cannot be written midway.

```mermaid
flowchart TD
    Route[POST /api/data/import] --> Param{dated: keep, replace,<br/>absent or empty?}
    Param -- no --> BadRequest[BAD_REQUEST, nothing written]
    Param -- yes --> Check[DataImport::check: size bounds, manifest, paths, each file]
    Check -- refused --> NotWritten[error, nothing written]
    Check -- checked --> Flag{another import running?}
    Flag -- yes --> Running[DATA_IMPORT_RUNNING]
    Flag -- no --> Backups{a backup, a deletion of a backup<br/>or a restore of the collection running?}
    Backups -- a backup --> BackupRunning[BACKUP_RUNNING]
    Backups -- a deletion of a backup --> DeletionRunning[BACKUP_DELETION_RUNNING]
    Backups -- a restore of the collection --> RestoreRunning[COLLECTION_RESTORE_RUNNING]
    Backups -- no --> Locks[locks: scans, favourite lists, collections forgotten, settings]
    Locks --> Trophies{trophies in place readable?}
    Trophies -- no --> NotWrittenTrophies[DATA_IMPORT_WRITE_FAILED, nothing written]
    Trophies -- yes --> Dated{another dated collection in progress<br/>and no choice?}
    Dated -- yes --> Choice[DATED_COLLECTION_CHOICE_REQUIRED, nothing written, no scan]
    Dated -- no --> SetAside{dated collections replaced or ended<br/>by a trophy of the zip: set aside?}
    SetAside -- no --> NotWrittenSetAside[DATA_IMPORT_WRITE_FAILED, nothing written]
    SetAside -- yes --> Write[DataImport::write: each file through a temporary file, trophies merged, dated collections put back]
    Write --> Ended[dated collections ended and not replaced: deleted]
    Ended --> Reload[read again: settings, histories, collections, dated collections written or deleted]
    Reload --> Schedule[scan and daily backup planned again]
    Schedule --> Scan[saves scanned, trigger CHANGE]
    Scan --> Answer[DataImportResult, or DATA_IMPORT_WRITE_FAILED]
```

#### collection/

The collection of the items found, one per game mode (Backlog task TASK-25). It does no I/O:

- the collections go through the port `CollectionStore`, whose adapter is `d2r-infra` `json_collection_store`;
- the dated collections and the trophies go through the port `DatedCollectionStore`, with the same adapter;
- the scan comes as a `Snapshot`.

| Module | What it does |
|---|---|
| `mode_collection` | `Collection` (start date, finds of one mode and the numbers of runes of its last recorded scan), `Find`, `Origin`, `Sighting`, `Recording`, `Recorded`, `chronicle_date` |
| `rune_counts` | `RuneCounts`, the number of each rune held, by code. `RuneCounts::gains`: each rune more numerous than at the last recorded scan, `RuneGain::PickedUp` or `RuneGain::MadeInCube` (below) |
| `collection_store` | the port `CollectionStore` and `LoadedCollection` |
| `copy_store` | the port `CollectionCopyStore`: the backups of the collections, made with each backup of the saves, and the collection set aside before a restore. `COPY_FILE`, `DATED_COPY_FILE` and `TROPHIES_COPY_FILE` name the files of the backups |
| `backup_copies` | the backups of the collection of a mode, in the dated folders, and the restore of one of them (below) |
| `collection_service` | `CollectionService`, `SharedCollections` (below) |
| `collection_view` | `collection_view`, the read model behind `CollectionService::view` (below) |
| `catalogue_search` | `search_catalogue`, the search behind `CollectionService::search_catalogue` (below) |
| `catalogue_dto` | the API DTOs of this search: `CatalogueMatch`, `CatalogueKind` |
| `reference_item` | describes a unique or set item through `ItemDescriber::describe_reference`. It uses the tables of the kind of game and the item language of the snapshot. The route `GET /api/reference` calls it directly |
| `collection_dto` | the API DTOs of the Collection tab. `CollectionView`: the collection of the mode shown for the Collection tab, its wall (`CollectionGroup`, `CollectionEntry` with its `EntryFind` and its `CollectionCopy`s), its `RecentFind`s and its `ProgressPoint`s. `CollectionBackup`: the backup of the collection in a dated folder. `CollectionRestored`: the answer of its restore ([data-model.md](data-model.md#collection)) |
| `start_snapshot` | `StartSnapshot`, what the saves of a mode held when a dated collection started (below) |
| `dated_collection` | `DatedCollection`, the collection of a mode that counts only what is found after its start (Backlog task TASK-86, below) |
| `trophy` | `Trophy`, a dated collection complete at 100 %, read-only (below) |
| `dated_store` | the port `DatedCollectionStore`, `LoadedDatedCollection`, and `keep_as_trophy` (below) |
| `dated_service` | the use cases of the dated collections, as methods of `CollectionService`, and `DatedCollectionError` (below) |
| `dated_collections_dto` | the API DTOs of the dated collections. `DatedCollections`: the dated collection of the mode shown (`DatedCollectionSummary`, its `DatedCollectionState`) and its trophies (`TrophyEntry`). `DatedCollectionStarted` and `DatedCollectionDeleted`: the answers of a start and of a deletion ([data-model.md](data-model.md#collection)) |
| `dated_restore` | what becomes of a dated collection and of trophies brought back by a restore or an import: `DatedChoice`, `decide`, `merged_trophies`, `log_dated_outcome` (below) |
| `collection_error_reports` | the code and the en / fr text of each `CollectionError`, `DatedCollectionError` and `CollectionCopyError` |
| `dated_blocked_error_reports` | the code and the en / fr text of a `DatedBlocked`. The code tells what runs |

`RuneGain::MadeInCube` is a rune made in the Horadric Cube from the runes lost just below, runes upgraded in a row included.

`backup_copies`:

- `SharedCollections::list_copies` lists the backups of the collection of a mode, in the dated folders. Each one is a `CollectionBackup`.
- It also reads the dated collection and the trophies kept in each backup. It tells whether one of these trophies ends the dated collection in progress, read from `KnownCollections`.
- `SharedCollections::restore_copy` restores one of them (`CopyRestore`, `restore_refused_while_running`):
  1. the dated collection and the trophies of the backup are read. `dated_restore::decide` decides what becomes of them, under the lock of `KnownCollections`;
  2. the current file is set aside in `set-aside/` of the data folder. So is the dated collection in progress, when it is replaced or ended by a trophy of the backup;
  3. the trophies added and the dated collection put back are written and kept in memory. A dated collection in progress that is ended and not replaced is deleted and forgotten in memory;
  4. then the backup of the collection is written and kept in memory.
- `CollectionCopyError`.
- `set_aside_in_free_file` chooses the name of a file set aside, numbered when the name is taken. The restore, the deletion of a dated collection and the import of the data use it ([rules-implementation.md](rules-implementation.md#name-of-a-collection-set-aside)).
- Rules: [rules-implementation.md](rules-implementation.md#restore-of-a-backup).

`CollectionService` works over the collections kept in memory (`KnownCollections`). They are read once per mode from the store, under one lock shared by every change.

| Function or type | What it does |
|---|---|
| `record_scan` | for every mode, records the finds of the scan in its global collection, or starts it by take-over when the scan found its saves and it has none (below). Then records in its dated collection (`record_dated`) |
| `take_over` | the global collection of a mode, filled with its Chronicles and the items the scan saw (socketed items included), without novelties |
| `novelties` | counts the novelties of a mode: those of its dated collection while the setting [`datedCollections`](configuration.md#datedcollections) is on and it can be read, otherwise those of its global collection |
| `mark_seen` | clears those of the global collection, then those of the dated collection while the setting is on |
| `current` | gives the collection of a mode as it is held, to back it up with the saves |
| `view` | gives the collection of the mode of a snapshot as the Collection tab shows it, without recording anything |
| `search_catalogue` | gives the entries of the catalogue whose name matches a text, with their copies in the snapshot and their state in the global collection. Records nothing |
| `CollectionError` | why a collection could not be changed |

- `record_scan` runs after each scan.
  - It reads the mode shown from the described items, and the other modes from `Snapshot.other_modes`.
  - It records a rune only when it was picked up, not made in the Horadric Cube.
  - It keeps the numbers of runes of a scan that read every save.
- The routes reach `CollectionService` through `CollectionCommands`.
- `SharedCollections` holds the three stores (`CollectionStore`, `CollectionCopyStore`, `DatedCollectionStore`) and `KnownCollections`. The facade, the step after each scan and `BackupService` share it. `service(clock, dated_collections)` gives a `CollectionService` over them. It also gives it the setting [`datedCollections`](configuration.md#datedcollections).
- `KnownCollections` holds the global collection and the dated collection of each mode, each read once from its store. `forget(mode)` and `forget_dated(mode)` make the next use read them again.

`collection_view` builds a `CollectionView` (`collection_dto`) from the catalogue of the mode, its collection and the items of the snapshot. The view holds:

- the wall, in four categories and their sub-groups;
- the state and the copies of each entry;
- the last finds;
- the progress day by day.

`search_catalogue` builds the `CatalogueMatch`es (`catalogue_dto`) of a typed name:

- `d2r_core::collection_catalogue::search_names` finds the entries.
- The copies come from the items of the snapshot. The items in a socket count too.
- The state comes from the global collection of the mode and from these copies. The collection tells whether the entry was found. The copies tell `owned` from `notOwned`.
- `EntryPicture` (`collection_dto`) holds the fields that show the picture of an entry. `CollectionEntry` and `CatalogueMatch` share it.

The rules are in [Search of the catalogue](rules-implementation.md#search-of-the-catalogue).

`Collection`:

- `start(at)` gives a started collection with nothing found.
- `restore(started_at, finds, rune_counts)` gives back the collection a store kept.
- `rune_counts()` gives the numbers of runes of the last recorded scan, `keep_rune_counts(counts)` replaces them.
- `record(sighting, recording)` adds a find, or gives a find seen by a scan the date and source of the Chronicle. It returns `Recorded`: `New`, `Updated` or `Unchanged`.
- `Recording::AfterStart` makes the new finds novelties, `Recording::TakeOver` does not.
- `novelties()` counts the novelties, `clear_novelties()` clears them.
- The finds are in a private map sorted by catalogue key: no find is ever removed.

The rules: [Collection](rules-implementation.md#collection).

`ItemIdentity` (`scan/item_identity.rs`) tells an item held at the start of a dated collection from a new one:

- `ItemIdentity::of(identifier, content_hash)` gives the identity of an item. `content_hash` is a function, called only for the identifier 0.
- `Id` is the game identifier of the item, when it is not 0.
- `Content` is the content hash of an item whose game identifier is 0. This hash is `d2r_core::move_buffer::content_hash`: the bytes of the item, socketed items included, without its mode and position.
- A compact item, such as a rune, has no identity.
- As text, an identity is `id:` and 8 hexadecimal digits, or `content:` and 16 hexadecimal digits (`Display`, `FromStr`).

`StartSnapshot` holds the identity of every item of the mode at the start, catalogue entry or not, socketed items included. It also holds the number of each rune (`RuneCounts`). `holds(identity)` says whether an item was there at the start. `identities()` gives them back sorted, for the store. `add(identities)` adds the items a resume finds.

`DatedCollection` wraps a `Collection` and its `StartSnapshot`:

- `start(at, snapshot)` starts it with nothing found. The runes of the snapshot are the numbers of its last recorded scan.
- `record(seen, catalogue)` records what a scan saw, a `SeenInMode`: its date, the finds of the Chronicles, the `SeenItem`s and the numbers of runes. Every new find is a novelty. It returns `DatedRecorded`: new finds, finds updated by the Chronicle, numbers of runes replaced, collection completed.
- `ended_at()` is the date of the scan that found the last entry of the catalogue. A complete collection records nothing more: it is a trophy.
- `pause(at)` pauses it while the dated collections are off. It records nothing then.
- `resume(at, identities, runes)` ends the pause. The items held join the snapshot. The runes held become the numbers kept. `pauses()` gives the pauses (`Pause`: `from`, and `to` once resumed).
- `restore(collection, snapshot, ended_at, pauses)` gives back the dated collection a store kept. `snapshot()` gives its `StartSnapshot`.

`record` takes, in order:

1. the finds of the Chronicles dated from the start and out of every pause. Another find of the Chronicles never counts;
2. the entries of the items whose identity is not in the snapshot. An item of the snapshot never counts, even when it became a runeword;
3. the runes picked up, by `RuneCounts::gains` against the numbers of the last recorded scan. A rune made in the Horadric Cube does not count.

When a save of the mode could not be read, `SeenInMode.runes` is none. No rune is recorded then, and the numbers kept stay.

`Trophy` is a dated collection complete at 100 %:

- `Trophy::of(dated)` gives the trophy of a complete `DatedCollection`, none while it is in progress.
- It keeps the start date, the end date and the finds. It drops the snapshot, the numbers of runes and the pauses.
- `restore(started_at, ended_at, finds)` gives back the trophy a store kept.

`dated_store`:

- The port `DatedCollectionStore` is apart from `CollectionStore`. The global collection keeps its port as it is. The dated collections have a life of their own: deleted by the user, turned into trophies.
- `add_trophy` replaces a trophy of the same start date. It refuses trophies that cannot be read: they are never overwritten.
- `set_aside_dated(mode, to)` copies the file of the dated collection, as it is, before the user deletes it.
- `save_trophies` replaces the whole list of trophies of a mode. The import of the data writes the merged list with it.
- `keep_as_trophy(store, mode, dated, failing)` turns a complete dated collection into a trophy. It adds the trophy, then deletes the dated collection. A stop between the two loses nothing, and doing it again adds no second trophy. A failure is logged as an `ERROR`, or as a `DEBUG` when the last try failed too (`failing`). Order of the writes: [storage.md](storage.md#dated-collections-and-trophies).

`dated_service` holds the use cases of the dated collections, as methods of `CollectionService`:

| Function or type | What it does |
|---|---|
| `start_dated` | starts the dated collection of the mode of a snapshot |
| `record_dated` | records what a scan saw in the dated collection of a mode; called by `record_scan` (below) |
| `delete_dated` | sets the dated collection of a mode aside in the data folder, then deletes it |
| `dated_overview` | the dated collection of a mode (`DatedState`) and its trophies (`TrophySummary`), nothing while the setting is off; `DatedOverview::listing` makes it the DTO `DatedCollections` |
| `dated_view`, `trophy_view` | the `CollectionView` of the dated collection or of a trophy, built by `collection_view` |
| `DatedCollectionError` | why a dated collection could not be started, deleted or shown |

`record_dated`:

- It writes the dated collection, and keeps it as a trophy once it is complete.
- It pauses the dated collection while the setting is off.
- Once the setting is on, it resumes it at the first scan that reads every save.

The facade gives them for the mode shown: `start_dated_collection`, `delete_dated_collection`, `dated_collections`, `dated_collection`, `trophy`. The start and the deletion are refused first while a backup, a deletion of a backup, a restore of the collection or an import runs (`RecordedBackups::idle`, `DatedCollectionError::Blocked`). The inbound port `CollectionCommands` gives them to the routes.

`dated_restore` holds the rules shared by the restore of a backup of the collection and the import of the data:

- `DatedChoice`: the choice of the user, `keep` or `replace`, read from a request;
- `decide`: the `DatedDecision` of a mode, or `ChoiceRequired`.
  - The decision holds the `DatedOutcome` of the dated collection brought back.
  - It also holds `won_as_trophy`: a trophy brought back has the start date of the one in progress.
  - Its methods `sets_aside`, `puts_back` and `removes` tell the restore and the import what to write;
- `merged_trophies`: the trophies of a mode with those brought back whose start date is new, sorted;
- `log_dated_outcome`: the `INFO` lines of the decision. The end of the one in progress comes first, then the outcome.

```mermaid
flowchart TD
    Won{in progress Kept, and a trophy brought<br/>has its start date?} -- yes --> W1[won_as_trophy: true]
    Won -- no --> W0[won_as_trophy: false]
    W1 --> Brought
    W0 --> Brought
    Brought[dated collection brought back] --> None{Absent?}
    None -- yes --> O1[None]
    None -- no --> Unreadable{Unreadable?}
    Unreadable -- yes --> O7[Unreadable]
    Unreadable -- no --> Trophy{a trophy has its start date?}
    Trophy -- yes --> O2[AlreadyTrophy]
    Trophy -- no --> Ended{won_as_trophy?}
    Ended -- yes --> O3[Restored]
    Ended -- no --> Current{in progress}
    Current -- Absent --> O3
    Current -- Kept, same start date --> O4[Replaced]
    Current -- Kept, another one, or Unreadable --> Choice{choice}
    Choice -- Keep --> O5[Kept]
    Choice -- Replace --> O4
    Choice -- none --> O6[ChoiceRequired]
```

What the restore and the import then do:

| Case | What they do |
|---|---|
| `won_as_trophy` or `Replaced` | set aside the one in progress |
| `Restored` or `Replaced` | write the one brought back |
| `won_as_trophy`, and nothing written in its place | delete the one in progress |

The rules: [Dated collections](rules-implementation.md#dated-collections).

#### spare/

This folder finds the copies that you do not need. It also finds the stored copies better than the worn ones.

The rules: [Spare copies](rules-implementation.md#spare-copies).

| Module | What it does |
|---|---|
| `spare_items` | `spare_items(snapshot, mules)`: groups the copies of each unique item, set item and runeword of a snapshot. It then calls `d2r_core::spare_copies`, which compares them. The route `GET /api/spare` calls it directly |
| `spare_dto` | the API DTOs. `SpareItems`: the whole answer. `BetterCopy`: a stored copy better than a worn one. `SpareItem`: a copy that you do not need |

#### favourites/

The favourite lists (Backlog task TASK-26).

| Module | What it does |
|---|---|
| `favourite_list` | `FavouriteList`, `StoredFavourite`, `LastSeen`, `same_name` (below) |
| `favourites_store` | the port `FavouritesStore` (below) |
| `favourites_service` | `FavouritesService`, `FavouritesError` (below) |
| `favourite_items` | `view`, `refreshed`, `entry`, `put_in_buffer` (below) |
| `favourites_error_reports` | the code and the en / fr text of each `FavouritesError` |
| `favourites_view` | the API DTOs: `FavouritesView`, `FavouriteListView`, `FavouriteItem` (a stored entry and its copies of the scan), `FavouritesBufferResult` and its `BufferedFavourites` |

`favourite_list`:

- `FavouriteList`: a name and its entries, in the order of the list.
- `StoredFavourite`: an entry, serialised in camelCase. It holds:
  - the game identifier of its item, in 8 lower-case hexadecimal digits;
  - a snapshot of the item: name, base name, quality, code, category, image variant, unique and set item ids, inventory size;
  - `last_seen` (`LastSeen`): where it was last found, the language-independent fields of `ItemRecord` and the owner name.
- `same_name`: two list names compared regardless of case.

`FavouritesStore`:

- `load` gives `LoadedLists`: the lists read, and the `UnreadableList`s. An unreadable list is a file skipped, whose name stays taken;
- `save`;
- `rename`, including a change of case only;
- `delete`.

`FavouritesService`:

- The lists are sorted by name, regardless of case.
- Create, rename, delete a list.
- Add an entry, at a position or at the end. An identifier already in the list changes nothing.
- Remove an entry.
- `refresh` writes the lists a scan changed. A failure is logged.
- Every change runs under the `writing` lock, shared by the facade and the step after the scans.
- Names are checked by `validate_windows_name`, and unique regardless of case, unreadable lists included.
- Each unreadable file is logged as a warning.

`favourite_items`:

- `view`: the lists seen through a snapshot. Each entry comes with the listed items of the snapshot that hold its game identifier, in the order of the scan, and is refreshed from the first of them.
- `refreshed`: the lists whose entries a snapshot changes, refreshed.
- `entry`: the `StoredFavourite` of an item of the snapshot named by its `ItemKey`. Refused when unknown, compact or hidden.
- `put_in_buffer`: the first copy of each chosen entry added through an `AddToBuffer` callback, in one call. The names of these entries are sorted by outcome. It logs the number of entries of each outcome.

#### logs/

The format of the log lines and the reading of the logs ([`EF-JRN-01`](../functional/functional-specification.md#ef-jrn-01) to [`EF-JRN-04`](../functional/functional-specification.md#ef-jrn-04)). The lines themselves are written by `d2r-server` `logging`.

| Module | What it does |
|---|---|
| `logs` | `logs_folder(data_dir)`: the folder `logs` of the data folder. `OVERLAY_LOG`: the name of the log files of the overlay. `log_file_name(name, number)`: the name of the current file (0) or of a rolled one |
| `log_line` | the single source of the format of a line (below) |
| `recent_logs` | `recent_logs(files, query)`: the last events that pass the `LogQuery` (`lines`, lowest `level`, `category`), from the oldest to the newest, read file after file through `LogFiles`. The current file can be missing. The rolled files stop at the first missing number. `LogLineCount` is `PageSize<1000, 200>`. The `source` of the query (`LogSource`: `Application` or `Overlay`) tells the facade which files to give |
| `log_files` | the port `LogFiles` |
| `logs_dto` | the API DTOs of the logs: `RecentLogs` and its `LogEntry` |

`log_line`:

| Item | What it does |
|---|---|
| `line` | writes an event: date, level, category, message, continuation lines indented by `INDENT` |
| `read_line` | reads a line back as `ReadLine::Event`, or as `ReadLine::Further` (a continuation line) |
| `CATEGORIES` | the category of each module |
| `category(target)` | the category of the module that logged |
| `OTHER_CATEGORY` (`app`) | the category of every other module |
| `categories()` | lists the categories, sorted |
| `CATEGORY_WIDTH` | aligns the messages |

A module of `d2r-infra` takes the category of the module of `d2r-app` whose port it serves:

| Module of `d2r-infra` | Category |
|---|---|
| `json_favourites_store` | `favourites` |
| `json_collection_store` | `collection` |
| `json_settings_store` | `settings` |
| `json_history_store` | `history` |
| `json_move_buffer_store` | `move` |
| `fs_backup_target`, `game_probe` | `backup` |
| `git_process` | `git` |
| `data_folder` | `data` |

Two modules of `d2r-app` keep the category `history` outside the folder `history`: `scan::scan_history` and `backup::backup_history`. In `CATEGORIES`, the first module that matches gives the category. So the row of each one comes before the row of its folder, `scan` or `backup`.

A test of `d2r-server` `logging` reads back with `read_line` a line written by the real format.

#### settings/ and time/

| Module | What it does |
|---|---|
| `settings` | `AppSettings`, `detect_saves_dir`, the typed updates and `applying_log_level` (below) |
| `settings::log_level` | `LogLevel` (`Error`, `Warn`, `Info` by default, `Debug`, ordered from the most to the least serious): its key in the settings (`key`, `from_key`: `info`) and its label in a log line (`label`, `from_label`: `INFO`); the port `LogLevelSwitch` |
| `settings::mule_pattern` | `MulePattern`: tells whether a character is a mule. It compares its name with the pattern of the settings |
| `settings::overlay_place` | `OverlayPlace` (`Left`, `Centre` by default, `Right`): the place of the overlay. `key` gives its key in the settings. `from_key` finds the place of a key |
| `settings::overlay_shortcut` | `OverlayShortcut`: the shortcut of the overlay. `parse` reads its text and accepts only the exact form. `Display` writes this text |
| `settings_store` | the port `SettingsStore` |
| `settings::settings_error_reports` | the code and the en / fr text of each `SettingsError` |
| `time::clock` | the port `Clock`: `now`, `utc_offset_seconds`, `local_date_time` |
| `time::timestamp` | `Timestamp`: an instant in milliseconds since 1970, serialised as such |
| `time::millis` | a `Duration` as milliseconds, serde; a negative value read as 0 |
| `time::local_time` | civil date and time of an instant |

The typed updates of `settings`:

| Function | What it gives |
|---|---|
| `language_update` | a typed language. A blank one changes nothing |
| `game_kind_update` | the same for the kind of game of the mode chosen |
| `log_level_update` | the same for a log level |
| `overlay_place_update` | the same for the place of the overlay |
| `overlay_shortcut_update` | the same for the shortcut of the overlay |

- They all go through the private `keyed_update`. It finds a typed value by its key or its text. It builds the refusal of an unknown value.
- `applying_log_level` gives the level to a `LogLevelSwitch` when the settings are read, then after each change of the settings.

Instants and durations are `Timestamp` / `Duration` inside. They are milliseconds only at the edges: `d2r-http` `json_time` and views, the history files, `d2r-infra` `system_clock` `timestamp_of`.

### d2r-infra modules

The outbound adapters.

| Module | Adapter | What it does |
|---|---|---|
| `fs_save_store` | `FsSaveStore` | read, safe move, folders; the `SaveRewriter` of the item move; the listing of a folder (below) |
| `fs_backup_target` | `FsBackupTarget` | the files of the backup of the saves, and the deletion of the oldest backups |
| `recycle_bin` | `RecycleBin` | the Windows Recycle Bin, through the crate `trash`, on a thread of its own (its COM apartment is set up on that thread) |
| `json_settings_store` | `JsonSettingsStore` | `settings.json` |
| `json_history_store` | `JsonHistoryStore` | the history files |
| `json_move_buffer_store` | `JsonMoveBufferStore` | `move-buffer-<mode>.json`, one file per game mode, and the files of older versions (below) |
| `json_favourites_store` | `JsonFavouritesStore` | the folder `favourites/` of the data folder, one sub-folder per game mode, one file per list; moves the lists found at the root to `favourites/rotw/` (below) |
| `json_collection_store` | `JsonCollectionStore` | the folder `collection/` of the data folder, one file `<mode>.json` per game mode, and the backups of the collections; its submodule `dated`, the files `<mode>-dated.json` and `<mode>-trophies.json` (below) |
| `data_folder` | `FsDataFolder` | the data folder as a whole, for the export and the import of the data (below) |
| `json_file` | — | the read and the write of a JSON file of the data folder, whatever its format (below) |
| `versioned_json` | — | the files that start with `"version": 1` (below) |
| `git_process` | `ProcessGit` | the git processes, each git in a Windows Job Object of its own (crate `process-wrap`), stopped with every process it started |
| `game_probe` | `ProcessProbe` | the game process, through `sysinfo`. The overlay gives some processes to `among`. It answers with those that are the game |
| `system_clock` | `SystemClock` | the clock; the time zone through jiff |
| `rolling_file` | — | the log file, rolled by size; `numbered` names the current file and the rolled ones |
| `log_folder` | `LogFolder` | the adapter of `LogFiles`: reads the lines of a log file of the folder `logs` |
| `csv_zip_writer` | `CsvZipWriter` | an adapter of the port `TableWriter` of the inventory export: a zip of CSV files, bytes built in memory |
| `xlsx_writer` | `XlsxWriter<C: Clock>` | the other adapter of `TableWriter`: an `.xlsx` built in memory, the workbook dated with the instant of the clock |

- **Listing of `FsSaveStore`.**
  - `read_folder` reads a folder and applies one function to each entry. `list` uses it for the paths, `list_with_kinds` for the paths with their kinds.
  - `list_with_kinds` takes the kind of an entry from the listing itself (`DirEntry::file_type`), without a query per entry.
  - Only a link (a junction included) or an unreadable kind is followed with `fs::metadata`. So file and folder mean what `is_regular_file` and `is_directory` mean.
- **`SaveRewriter` of `FsSaveStore`.** Copy and write overwrite, then `sync_all`, so that a file is on the disk before the rename that follows. Replace is a single rename, which Windows refuses onto a read-only file.
- **`JsonMoveBufferStore`.** While the file of the mode does not exist, it reads the files of older versions (`move-buffer-warlock….json`, `move-buffer.json`). It deletes them after its first write (`old_files`, `remove_replaced`).
- **`JsonFavouritesStore`.**
  - The rename goes through `<name>.json.renamed`. An orphan `.renamed` is taken back at load (`files_taken_back`).
  - `folder_of` calls `root_lists_moved` for Reign of the Warlock softcore. It moves the lists found at the root of `favourites/` to `favourites/rotw/`. `moved_list` renames a list whose name is taken.
  - A file left at the root is logged once while the application runs (`left_at_root`).
- **`JsonCollectionStore`.**
  - A file of `collection/` that cannot be read is logged and left untouched.
  - It also stores the backups of the collections in the dated folders (`CollectionCopyStore`): the global collection, the dated collection and the trophies, each in the format of its file. It reads them without a log.
  - Before a restore, it copies the file of a mode as it is to `set-aside/`.
  - Its submodule `dated` serves the port `DatedCollectionStore`: the dated collection and the trophies of each mode. The finds are written as in the file of the global collection. Being a submodule, it logs in the category `collection`.
- **`FsDataFolder`**, for the export of the data ([storage.md](storage.md#export-of-the-data)):
  - it reads the files an export holds as they are on the disk: `settings.json`, `collection/<mode>.json`, `collection/<mode>-dated.json`, `collection/<mode>-trophies.json`, the `.json` files of `favourites/<mode>/`, the two histories, then the logs of the overlay:
    - a missing file is skipped. The current log of the overlay can be missing like any other file;
    - the rolled logs of the overlay are read from 1. The reading stops at the first missing number;
    - a log of the overlay that cannot be read goes to `ExportedFiles::unreadable_logs`;
    - any other file that cannot be read is the error;
  - it writes the zip in memory, deflated, its `manifest.json` first.
- **`FsDataFolder`**, for the import of the data ([storage.md](storage.md#import-of-the-data)):
  - it reads the entries of a zip within `IMPORT_BOUNDS`: 10,000 entries, 256 MiB inflated, each entry through a reader bounded by what is left;
  - it checks its manifest, and each file with the parser of its store;
  - it writes a file through `json_file::replace`;
  - it reads and writes the trophies of a mode through `JsonCollectionStore`, for the merge of the import.
- **`json_file`.** It is shared by `settings.json` and the files of `versioned_json`.
  - `load` reads a whole file and hands its text to the parser of its format. An absent file gives nothing. An error starts with the path of the file.
  - `replace` writes a file through a temporary file, then renames it. The import of the data uses it too.
- **`versioned_json`.** It is shared by the histories, the move buffer, the favourite lists and the collections.
  - `load` and `save` go through `json_file`. `save` writes the version first.
  - `parse` reads the text of a file. The check of an import uses it too.

### d2r-http modules

The inbound HTTP adapter (axum `Router`).

| Module | What it does |
|---|---|
| `router` | the route table; the 404 / 405 answers; the refused bodies (codes below) |
| `router/body.rs` | strict JSON bodies: missing, malformed (with the text of serde_json), not JSON, or larger than axum's 2 MiB limit; `zip_body`, the body of an import: missing, not `application/zip`, or larger than its own limit of 64 MiB |
| `router/character.rs` | `CharacterParams`, the parameters of the two routes of the sheet of a character (`/api/character`, `/api/backup/copies/{day}/character`). `sheet` makes its `SheetChoice` |
| `router/settings_update.rs` | `PUT /api/settings` and `POST /api/rescan` |
| `router/archive.rs` | the archiving routes |
| `router/export.rs` | `GET /api/items/export`: the file of the inventory export as a download, through the `download` handler of the router, for an answer that is not JSON |
| `router/backup_writes.rs` | `PUT /api/backup` and `POST /api/backup/run` |
| `router/restore.rs` + `router/restore/tests.rs` | the dated backups, their characters, the restore and the opening of the folders of the backups, through `RestoreCommands` (below) |
| `router/buffer.rs` + `router/buffer/tests.rs` | the move buffer routes (below) |
| `router/favourites.rs` + `router/favourites/tests.rs` | the favourite lists routes (below) |
| `router/collection.rs` + `router/collection/tests.rs` | `GET /api/collection` (the global collection, the dated collection or a trophy, chosen by `which` and `started`), `POST /api/collection/seen`, `GET /api/collection/copies`, `POST /api/collection/restore`, `GET/POST/DELETE /api/collection/dated` and `GET /api/catalogue`, through `CollectionCommands`. `GET /api/reference` reads the snapshot through `collection::reference_item`. `CollectionSeen` is the answer of `POST /api/collection/seen` ([api.md](api.md#collection)) |
| `router/data.rs` + `router/data/tests.rs` | `GET /api/data/export`: the zip of the data as a download (`download` handler); `POST /api/data/import/inspect` and `POST /api/data/import`: the zip as the body and the query parameters (`with_zip` handler, limit `IMPORT_LIMIT` set by `Route::limited`); `import` reads the choice `dated` with `one_of` of `params`; all through `DataCommands` ([api.md](api.md#export-of-the-data), [api.md](api.md#import-of-the-data)) |
| `router/logs.rs` + `router/logs/tests.rs` | `GET /api/logs` and `POST /api/logs/open-folder`, through `LogCommands`. The second is a command answered 204 without a body (`without_answer`, below) |
| `router/request_log.rs` | `log_request`: a layer over the whole router that writes one `DEBUG` line per request once its answer is ready (method, path and query, status, duration read on the clock of the application) |
| `router/item_move.rs` + `router/item_move/tests.rs` | `POST /api/items/move/preview` and `/api/items/move` (below) |
| `params` | typed query extractor `Query<T>` (below) |
| `ports` | `ApiState`: the application through `d2r_app::inbound::Application` |
| `views.rs` + `views/` | typed `Serialize` DTOs, fields in the served order (below) |
| `api_error` | the HTTP status of each code, the error bodies (below) |
| `json_time` | `rfc3339_millis`: the single date format of the API, `2026-01-01T10:15:30.120Z` |
| `contract` | the OpenAPI validator, test-only feature. `error_codes` reads the codes of the `ErrorCode` schema. `cited_error_codes` reads the codes that a response cites |
| `fakes` | `FakeApp` and fakes of the command traits, tests only |

The refusals of the HTTP layer itself (`HttpErrorCode`, and [`BAD_REQUEST`](api.md#bad-request) of `params`):

| Code | Status | When |
|---|---|---|
| [`ROUTE_NOT_FOUND`](api.md#route-not-found) | 404 | unknown route |
| [`METHOD_NOT_ALLOWED`](api.md#method-not-allowed) | 405 | method not allowed |
| [`MALFORMED_BODY`](api.md#malformed-body) | 400 | malformed body |
| [`UNSUPPORTED_MEDIA_TYPE`](api.md#unsupported-media-type) | 415 | body that is not JSON |
| [`PAYLOAD_TOO_LARGE`](api.md#payload-too-large) | 413 | body over the limit |
| [`MISSING_PARAMETER`](api.md#missing-parameter) | 400 | a missing required parameter, named |
| [`BAD_REQUEST`](api.md#bad-request) | 400 | a wrongly typed query parameter |

**Restore routes.**

- `GET /api/backup/copies`, `/api/backup/copies/{day}/characters` and `/character`;
- `POST /api/backup/copies/{day}/restore`;
- `DELETE /api/backup/copies/{day}`, `POST /api/backup/open-folder` and `POST /api/backup/copies/{day}/open-folder`, commands answered 204 without a body (`without_answer`);
- `name` missing is answered [`MISSING_PARAMETER`](api.md#missing-parameter).

**`without_answer`.** A command answered 204 without a body may also be refused. The refusal is answered like those of the other routes.

**Buffer routes.**

- `GET`, `POST`, `DELETE /api/buffer`, and `POST /api/buffer/remove`.
- The whole buffer view is answered after each command, even while D2R runs.
- A 500 is logged once: `Move buffer action failed: …`.

**Favourite lists routes.**

- `GET`, `POST /api/favourites`;
- `PATCH`, `DELETE /api/favourites/{name}`;
- `POST /api/favourites/{name}/items`, `DELETE /api/favourites/{name}/items/{id}`;
- `POST /api/favourites/{name}/buffer`.

Every list is answered after each command, even while D2R runs. Missing body fields are answered [`MISSING_PARAMETER`](api.md#missing-parameter). A 500 is logged once: `Favourite lists action failed: …`.

**Item move routes.** Missing fields of the body are answered [`MISSING_PARAMETER`](api.md#missing-parameter) with their JSON path. A single log line per 500: `Item move failed: …`.

**`params`.**

- `Query<T>` reads a struct with serde. Repeated texts are joined by commas.
- A refusal is answered before the handler: [`MISSING_PARAMETER`](api.md#missing-parameter) naming the parameter, [`BAD_REQUEST`](api.md#bad-request) for a wrongly typed value.
- Its error `InvalidParameter` / `ParameterType` and its en / fr text are defined here.
- `in_range` checks an integer against an `IntegerRange`: a least value, and a greatest one or none.
  - It refuses a value outside the range with the same `InvalidParameter`, of type `ParameterType::IntegerIn`, which names the range.
  - The page and the size of the paginated routes go through it (`page_and_size` of `router.rs`).
- `one_of` reads a text that must be one of a few words, and gives the value of the word. An absent or empty text gives none.
  - It refuses another word with the same `InvalidParameter`, of the type given by the route.
  - The choice of an import (`dated`) goes through it.

**`views/`.**

| Submodule | Views |
|---|---|
| `state` | status, settings, backup |
| `history` | scan and backup runs |
| `saves` | character, character detail and stash, with the error as text |
| `archive` | `moved` |
| `of_snapshot` | owning envelopes of the views that borrow the snapshot; `BackupCharacters`, the characters of a backup with their error as text |

Every handler returns its typed struct, serialised once by the router.

**`api_error`.**

- The error bodies are `{ code, message, timestamp }`, the time added when answering (`ApiError::body`).
- `ApiError::logging_failure`: the single refusal of the routes of the buffer, the favourite lists and the item move. A failure of the server is logged once: the context of its route, followed by the technical detail of its error (`ErrorChain`).
- `HttpErrorCode`: the codes of the HTTP layer's own refusals: [`ROUTE_NOT_FOUND`](api.md#route-not-found), [`METHOD_NOT_ALLOWED`](api.md#method-not-allowed), [`MALFORMED_BODY`](api.md#malformed-body), [`UNSUPPORTED_MEDIA_TYPE`](api.md#unsupported-media-type), [`MISSING_PARAMETER`](api.md#missing-parameter), [`PAYLOAD_TOO_LARGE`](api.md#payload-too-large).
- `ErrorCode` of `d2r-app` and `HttpErrorCode` are declared through the macro `listed_codes!`. It adds `ALL` for the tests only. `ALL` is the list of their variants. It cannot forget a variant.

### d2r-server modules

Assembly and life cycle.

| Module or file | What it does |
|---|---|
| `config` | the configuration of the executable |
| `services` | `ServerPorts<C>`, `services`, `services_at`: the construction of the application facade, no logic (below) |
| `timer` | tokio tasks that run the `Job`s of a `Jobs` |
| `server` | axum + front-end files |
| `startup` | launch, `--open`. `Session` groups what the backend opens in the session of the user: the browser, the icon, the program of the overlay. `serve` leaves the overlay out when its program is not installed, or when `d2r.tray` is `false` |
| `single_instance` | a single backend per data folder |
| `stop_signal` | the console events that stop the backend cleanly |
| `quit` | `--quit` through a named pipe of the data folder |
| `overlay_link` | what the icon and the overlay share: the lock of the overlay, the name of its pipe, its orders (below) |
| `overlay_control` | starts the overlay, stops it, opens its settings and watches its end (below) |
| `game_follower` | makes the overlay follow the game (below) |
| `logging` | the logs: `dispatch`, `masked` (below) |
| `browser` | opens the interface in the default browser; `InExplorer`, the adapter of `FolderOpener`, creates a folder then opens it with the same program (`explorer.exe`) |
| `tray` | the menu of the icon. When the program of the overlay is not installed, `TrayTexts::overlay` is `None`. The menu then has nothing on the overlay |
| `tray_loop` | the winit event loop: `TrayLoop`, `ApplicationHandler` run by `run_app` |
| `notification_area` | the real icon, through tray-icon |
| `http_client` | a minimal HTTP client, tests only |
| `src/main.rs` | `d2r-server.exe` |
| `src/bin/d2r-save-manager.rs` | `d2r-save-manager.exe`, no console |
| `build.rs` + `resources.rc` | the icon embedded in both executables, through the crate `embed-resource` |
| `icons/d2r-save-manager.ico` | the icon of both executables and of `d2r-overlay.exe`, at 16, 24, 32, 48, 64 and 256 px. `installer/windows/make_icon.py` writes it |
| `icons/tray-32.rgba` | the icon of the notification area: the simplified drawing at 32 × 32, raw RGBA, rows top to bottom. `make_icon.py` writes it |

**`services`.**

- `ServerPorts<C>`: the real outbound adapters over the clock `C` (`SystemClock` by default). They include `JsonMoveBufferStore`, `JsonFavouritesStore`, `JsonCollectionStore` and `FsDataFolder` on the data folder.
- `services(config, probe, log_levels, folders, trash)` builds `Services = AppFacade<ServerPorts>`, with no logic:

  | Argument | What it is |
  |---|---|
  | `log_levels` | the `LevelSwitch` of the logs |
  | `folders` | the `FolderOpener` |
  | `trash` | the Recycle Bin (`RecycleBins`): `RecycleBin` in `startup`, a fake in the tests |

- `services_at(…, clock)` builds the same services over another clock. The replay of the golden files gives a stopped one, so that the dates the application records are always the same.

**`logging`.**

- `dispatch` builds the subscriber. It writes each event to the console and to the rolled file, in the format of `d2r_app::logs::log_line`.
- `LogFile` names the file. The backend writes `d2r-save-manager.log` (`NAME`). The overlay writes `d2r-overlay.log`.
- `dispatch` also gives the `LevelSwitch` that changes the level at once (the adapter of `LogLevelSwitch`).
- `masked` writes the folder of the user as `%USERPROFILE%` (`USER_PROFILE`) in every line. It does so only when the folder name ends there (`continues_a_name`).

**`overlay_link`.** This module is in `d2r-server` because `d2r-overlay` depends on `d2r-server`, never the reverse. It logs nothing. Each side logs what it does with the answers.

| Item | What it does |
|---|---|
| `TrayOrder` | the closed list of the orders. `TrayOrder::message` gives the text of an order. `TrayOrder::of_message` finds the order of a text. It accepts no other text |
| `pipe_name` | the name of the pipe of the overlay for a data folder. `quit::hash_of` gives the hash that both pipes share |
| `send` | writes an order in the pipe. It answers a `Delivery`: `Received` or `NotRunning`. When the overlay runs but does not take the order, `send` waits 2 s at most, then fails |
| `lock` | the lock of the overlay, on the file `d2r-overlay.lock`. The module `single_instance` has the code of this lock and of the lock of the backend |
| `STOPPED_FROM_PANEL` | the exit code of an overlay that the user stops from its panel |
| `running` | whether an overlay runs on a data folder. It looks at the lock without taking it (`single_instance::held_file`). It starts nothing and creates nothing |

**`overlay_control`.** `OverlayControl` holds the overlay of the data folder. The menu of the icon (`Tray`) and `GameFollower` share it. `OverlayControl` logs what it does, in the category `server`.

| Item | What it does |
|---|---|
| `OverlayProgram`, `StartedOverlay` | the port to the program. It says whether the program is installed. It starts the program, reads how it ended and ends it by force |
| `Time` | the port to the time. `now` gives the time. `pause` waits. `MachineTime` is the real time. The tests give a time that passes without waiting |
| `Executable` | the real program. `Executable::beside` gives `d2r-overlay.exe` in the folder of the executable of the application. `start` puts the program in a job (below) |
| `spawn_in_job` | starts a command in a Windows Job Object of its own, through the crate `process-wrap` |
| `OverlayControl::running` | whether the overlay runs: the process it started, or the lock of the overlay |
| `OverlayControl::start` | starts the program with `--d2r.address`, `--d2r.port` and `--d2r.settings-file`, unless an overlay already runs. The port is the one the server listens on |
| `OverlayControl::stop` | sends the order `stop`. When an overlay started by the application does not take the order, `stop` ends it by force |
| `OverlayControl::stop_and_wait` | the stop of Quit. It calls `stop`, then waits for the end of an overlay started by the application (limits below) |
| `OverlayControl::open_settings` | sends the order `open-settings` |
| `OverlayControl::watch` | looks at the process it started. It logs an end that the application did not ask for. The line is an information when the exit code is `STOPPED_FROM_PANEL`. Otherwise, it is a warning. It ends by force an overlay that takes too long to stop (below) |
| `StartedBy`, `StoppedBy` | who starts or stops the overlay, for the log |

- `serve` of `startup` asks `OverlayProgram::installed` once, at the start of the application. It only asks when [`d2r.tray`](configuration.md#notification-area-icon) is `true`. Without the program, `serve` creates no `OverlayControl` and no `GameFollower`. It writes one line in the log.
- `stop` and `open_settings` can wait 2 s.
- After its call to `stop`, `stop_and_wait` waits 5 s at most (`LONGEST_END`). It stops waiting then, even if an overlay still closes.
- `watch` and `stop_and_wait` end by force an overlay started by the application that still runs 5 s after its stop was asked.
- `TrayLoop` runs the actions of the menu on a blocking thread, never on its loop.
- `TrayLoop` calls `running` when the pointer is on the icon. This read is short. It only waits while `start` launches the program. This wait lasts the time Windows takes to create the process.
- When the overlay started by the application was already asked to stop, `stop` only writes a line in the log. For an overlay started without the application, `stop` sends the order again.
- An overlay started without the application is never ended by force. `OverlayControl` does not hold its process.

A Windows Job Object ends the overlay with the application, even when the application is killed:

1. `spawn_in_job` creates the overlay suspended, puts it in a new job, then resumes it. The processes that it starts belong to the job too.
2. `KillOnDrop` gives the job the limit `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. Windows ends the processes of the job when its last handle closes.
3. The application holds the only handle. It keeps it until its own end. The overlay does not inherit this handle.
4. When the application ends, Windows closes the handle. The overlay and its WebView2 processes end at once.

- Each start of the overlay has its own job. The handles of the former jobs stay open until the end of the application. A handle closed sooner would end WebView2 processes that are still closing.
- `StartedOverlay` only looks at the process of the overlay, not at its whole job. It also ends only this process by force.
- The application can itself be in a job, for example the one of `cargo`. Windows then nests the two jobs.
- When the job fails, `process-wrap` ends the suspended process before it runs. `Executable` then starts the program again without a job and logs a warning.

**`game_follower`.** `GameFollower::look` first calls `OverlayControl::watch`. It then compares the state of the game with that of the previous look. `follow` runs `look` every second on a blocking thread. The study gives [the rules](../design/overlay-study.md#when-the-overlay-runs).

`serve` of `startup` starts this task only when both conditions hold:

- [`d2r.tray`](configuration.md#notification-area-icon) is `true`;
- the program of the overlay is installed.

The task starts even if Windows refuses the icon.

### d2r-overlay modules

This crate builds `d2r-overlay.exe`, the overlay above the game. It reads nothing inside the game. It only asks Windows about the windows and the screens:

- which window is in the foreground;
- which window is the one of the game, and where it is;
- which screens exist.

The [study of the overlay](../design/overlay-study.md) gives the reasons for its choices.

```mermaid
flowchart LR
  main["main, desktop"] --> startup
  startup -->|"Launch"| native
  native -->|"what the event loop says"| session
  icon["overlay_link::send of d2r-server"] -->|"pipe of the overlay"| channel
  channel -->|"order of the icon"| native
  server["HTTP server of the backend"] -->|"answers, or not"| backend
  backend -->|"text of the answer"| answer["settings_answer"]
  backend -->|"shortcut and place of the settings, limit of the cards, loss of the backend"| native
  session -->|"click, closing"| event
  win32 -->|"window in the foreground"| native
  win32 -->|"windows of every program"| gamewindow["game_window"]
  probe["ProcessProbe of d2r-infra"] -->|"process of the game"| gamewindow
  gamewindow -->|"window of the game"| native
  gamewindow -->|"screen of the game"| session
  session -->|"Event"| shell
  shell --> overlay
  overlay -->|"Command"| shell
  shell -->|"trait OverlayWindows"| session
  shell -->|"closed card, closed list of copies, key for this list, state of the panel"| pageorder["page_order"]
  session -->|"WindowLook, PageLook"| look
  session -->|"shortcut of the settings"| shortcut
  session -->|"trait System"| native
  native -->|"message, address"| look
  look -->|"message"| event
  look -->|"address"| guard["page_guard"]
  native -->|"settings to read now"| backend
  native -->|"trait Desktop"| desktop["desktop: UserDesktop"]
  desktop -->|"shortcut"| event
  native -->|"new window"| guard
  native --> win32
  desktop --> win32
```

The logic, without any window:

| Module | Main types | What it does |
|---|---|---|
| `overlay` | `Overlay`, `Event`, `Window`, `CardId`, `Foreground`, `TrayOrder`, `Command`, `StopCause` | the state of the overlay, its cards and its list of the copies. The overlay has four states: place not known yet, folded, open, stopped. `CardId` is the number of a card. No number serves twice. The front end has another type `CardId`. It names a card by its row, and by its copy when there is one. `Overlay::handle` receives an event and returns the ordered commands to apply to the windows. Its open list of the copies decides [what Escape closes](#message-of-escape). It also decides whether a key of the panel goes to the list |
| `page_message` | `PageMessage`, `CopyKey`, `RefusedMessage` | the messages of the page. `PageMessage::parse` reads their JSON text and refuses any message outside the closed list. `CopyKey` is a key for the list of the copies: previous, next or choose. The messages `previousCopy`, `nextCopy` and `chooseCopy` give it |
| `page_order` | functions `card_closed`, `pair_closed`, `copies_closed`, `copy_key`, `panel`, `opacity` | writes the text of five orders for the pages (table below) |
| `placement` | `Screen`, `Place`, `Places` | the place of the windows. `Places::on` computes it in logical pixels. It takes the size and the scale factor of the screen of the overlay. It also takes the `OverlayPlace` of `d2r-app`: left, centre or right. The button is over the band. Otherwise, the band, the panel and the first card do not cover one another at their opening. Other functions give the place of a card and of the list of the copies (list below) |
| `game_window` | `Monitor`, `Chosen`, `Area`, trait `AllWindows`, `UserWindows`, functions `chosen`, `is_of_game`, `area_of_game` | recognises the window of the game and chooses the screen of the overlay (below) |
| `view` | `View`, `CardItem` | the views of the page. `View::address` gives the address of a view. The address of a card holds the encoded key of the row of the search results. The card of a copy adds `/copy/` and the encoded identifier of this copy. The address of a pair then adds `/with/` and the encoded `with` of `openCard`. The address of a pinned card ends with `/pinned`. The address of the list of the copies holds the encoded `itemId` of `openCopies`. `CardItem` says what a card shows: the key of the row, the copy if there is one, and the other copy of a pair |
| `event` | `About`, functions `on_shortcut`, `of_page`, `of_window` | turns what happens into an `Event` (list below). It logs a refused message |
| `shortcut` | `Shortcut`, function `hot_key` | holds the shortcut that the overlay listens to and the one refused. `hot_key` turns an `OverlayShortcut` of `d2r-app` into a `HotKey` of `global-hotkey`. `Shortcut::follow` takes the shortcut of the settings and logs the result. `Shortcut::order` writes the [order of the shortcut](#order-of-the-shortcut) |
| `settings_answer` | `Settings`, function `read` | reads the shortcut, the place and the limit of the cards in the answer of the backend. One reading gives the three. A setting that is missing or invalid gives no value. An error, or an answer that is not whole, gives no value either |
| `channel` | `Channel`, function `listen` | listens on the pipe of the overlay. It turns each order of the icon into an `Event`. It logs the orders received, the refusals and a pipe that cannot be created or that stops working |
| `backend` | `Pace`, `ReadNow`, functions `watch`, `until_lost`, `answer` | watches the backend on a thread of its own. `ReadNow::ask` asks this thread to read the settings at once. The thread gives `Event::ShortcutChosen` at each answer that holds a valid shortcut. It gives `Event::PlaceChosen` at each answer that holds a valid place. It gives `Event::CardLimit` when the limit of the cards changes. When the backend no longer answers, it logs the loss and gives `Event::BackendLost` (rule below) |
| `page_guard` | functions `may_load`, `refuse_new_window` | lets a window load only the addresses of the backend. It logs each refusal, without the path nor the query of the address |
| `shell` | `Shell`, trait `OverlayWindows` | gives each event to `Overlay`, then applies its commands to the windows through the trait. It logs a failure and goes on. Only a band that cannot be created stops the overlay |
| `look` | `WindowLook`, `PageLook`, `Gate` | describes each window and its page before their creation: place in physical pixels, size, properties, address. `Gate` says which messages a page may send and which addresses it may load |
| `session` | `Session`, `Happened`, trait `System` | creates the hidden panel, then does what each event of the loop asks. It looks at the foreground while the panel is open (below). It implements `OverlayWindows`. It acts on the windows through the trait `System` |
| `startup` | `run`, `Launch`, functions `arguments`, `variable` | starts the overlay (steps below) |

The functions of `page_order` write these orders:

| Function | Order |
|---|---|
| `card_closed` | the [order of a closed card](#order-of-a-closed-card), for a row |
| `pair_closed` | the [order of a closed card](#order-of-a-closed-card), for a pair |
| `copies_closed` | the [order of a closed list of the copies](#order-of-a-closed-list-of-the-copies) |
| `copy_key` | the [order of a key for the list of the copies](#order-of-a-key-for-the-list-of-the-copies) |
| `panel` | the [order of the panel](#order-of-the-panel) |
| `opacity` | the [order of the opacity](#order-of-the-opacity) |

These functions of `Places` give the place of the panel and of the windows beside it. The caller gives the width of the window: `card.width` for a card, `pair_width` for a [pair](../design/overlay-study.md#place-of-a-pair).

- `with_room`: the same places, with the panel moved when the list of the copies needs room. It gives the place of this list too;
- `Places::copies`: the list of the copies, when even a move of the panel gives no room. `with_room` calls it;
- `with_pairs`: the same places without a list, with the panel moved when a pair needs room;
- `next_place`: a new card or a new pair, or an open one that `Overlay::place_again` places again. It calls `next_card` for a window as wide as a card;
- `moved`: a card that the player moves;
- `resized`: a card whose height changes. `highest_card` gives its largest height. It is the height of the screen under the band.

`with_room` chooses among the places of `further_from`:

1. It takes the side that has room for the list and a card: the right first, then the left. When neither side has room, it tries both.
2. `further_from` gives the present place of the panel, then the places further and further from this side.
3. `list_with_room` says whether the side has room there for the list and every card.
4. `with_room` keeps the shortest move with this room. When no place gives this room, it asks again for the list and one card only.

`with_pairs` works in the same way, on both sides of the panel. It changes nothing without a pair two cards wide. It first looks for room for every window. It then looks for room for the pairs only, then without the pairs that the player has moved, then for one pair.

`with_room`, `copies`, `with_pairs` and `next_place` give the side of the panel too. The study gives [the rules](../design/overlay-study.md#side-of-the-list).

`Overlay` keeps two `Places`:

| Field | What it holds |
|---|---|
| `home` | the places given by the setting and the screen. `Overlay::fit` sets it |
| `places` | the same places, with the panel where it is now. It differs from `home` only while the list of the copies or a pair is open |

`Overlay::arrange` puts the windows where they go. Without an open list, it moves the panel to the place that `with_pairs` gives. It then calls `place_again` for the cards that are not pinned. While the list is open, it goes through these steps:

1. `make_room` calls `with_room` on `home`. It gives the place of the list. When the panel moves, it also gives the command `MovePanel`.
2. `arrange` gives the command `MoveCopies` when the list moves.
3. `place_beside` calls `place_again` for the cards.

The opening of the list goes through `make_room` and `place_beside` too. Its command is `ShowCopies` instead of `MoveCopies`. `close_copies_alone` and the fold bring the panel back to `home`, or to the place that `with_pairs` gives. `leave_room_of_closed` does the same when a card closes. A pinned pair that the panel still covers goes beside it, by `place_again`.

A pair is a card whose `CardItem` has a `with`. Its window takes its height by the command `ResizePair` instead of `ResizeCard`. `Session` then gives it the width of a pair.

`Overlay::place_again` moves open cards to the place where a new card would open now. It counts the other open cards and the list of the copies. The caller chooses the cards that move.

A card can be too high for its new place. `Places::moved` then puts it higher, so that it stays whole inside the screen. The field `top_beside_panel` of `Card` keeps the top of the new place until the next `contentHeight`. At this message, the card [comes down towards this top](../design/overlay-study.md#height-of-a-card), as far as its new height lets it. A card that is pinned, or that the player has moved, does not come down.

`place_again` never moves a card that the player has moved. The field `moved` of `Card` marks such a card. `Overlay` calls `place_again` in these cases:

| Case | Cards that move |
|---|---|
| `openCard` arrives | the card asked for, unless it is pinned. While the list of the copies is open, also a pinned card that the list would cover |
| the list of the copies opens | the pinned cards that stand on the place of the list, then the cards that are not pinned |
| the setting moves the overlay while the list of the copies is open | the same cards as at the opening of the list |
| the setting moves the overlay without an open list | the cards that are not pinned |
| the list of the copies closes, and the panel stays open | the cards that are not pinned |
| a card closes without an open list, and the panel moves because a pair no longer needs its room | the cards that are not pinned |
| the panel cannot avoid a pinned pair | this pair |

`event` makes an `Event` from each of these:

- a press of the shortcut;
- a message of a page;
- a click on the button of the band;
- a request to close a window. `About` says which window it is about.

Each function of the trait `System` makes a single gesture or asks a single question:

- the gestures on a window: create it, show it, hide it, resize it, move it, put it above the other ones, put it in the foreground, let the mouse go through it, give it the mouse back, make it refuse the activation by a click;
- the gestures on a page: create it, load an address, run a script, give it the keyboard, disable it, enable it again;
- the gesture on the backend: ask for a reading of the settings at once;
- the gesture on the keyboard: take a shortcut. This gesture returns a value. Dropping this value gives the shortcut back;
- the questions: the main screen, every screen, the place of the window of the game, the time, the identifier of a window, its handle, the handle of the window in the foreground, whether a window is one of the game.

**Look at the foreground.** `Session::follow` tells the event loop when to wake up.

1. The opening of the panel plans the first look 100 ms later (`LOOK_PAUSE`).
2. At each look, `Session` asks for the handle of the window in the foreground. It compares this handle with those of the band, of its button, of the panel, of the cards and of the list of the copies.
3. If the window is not one of these, `Session` asks whether it is one of the game. The field `last_asked` keeps this window and the answer. `Session` asks again only for another window. A window of the overlay does not count as another one. The next opening of the panel forgets the answer.
4. `Session` gives `Overlay` the event `Event::Foreground`, with `Overlay`, `Game`, `Other` or `None`.
5. While the panel is open, `Session` plans the next look. Once the panel is folded, it plans none. The loop then waits for the next event.

`Overlay` decides whether the panel folds. The study gives [the rules](../design/overlay-study.md#automatic-folding).

**Window and screen of the game.** `game_window` asks its questions through the trait `AllWindows`. `UserWindows` implements it with `win32` and with `ProcessProbe` of `d2r-infra`. `ProcessProbe` holds the only definition of the name of the game, `D2R.exe`.

1. `area_of_game` lists the windows of every program. It keeps those that are visible and not minimised.
2. It asks which of their processes are the game, in one question (`ProcessProbe::among`).
3. It gives the place of the first window of these processes. The list goes from the front to the back.
4. `chosen` compares this place with the screens. It gives the screen that holds the largest part of the window. Without such a screen, it gives the main one.

`Session` chooses the screen before it creates the panel. It chooses it again before the band shows for the first time, and at each opening of a folded panel:

1. `Shell` receives the command `ShowBand` or `ShowPanel`. It first calls `follow_game` of `OverlayWindows`.
2. When the screen changed, `follow_game` moves the panel. It also moves the band and its button when they exist. It gives these windows their size on the new screen. It then returns their new places.
3. `Overlay::fit` takes the places of the new screen. It gives the height of the panel there.
4. `Shell` resizes the panel.
5. `Overlay::bring_cards` gives the place of each open card on the new screen. It keeps the distances from the left side and from the top. It limits them with `Places::moved`, like a move of the player. It then chooses the place of the panel, away from a pinned pair.
6. `Shell` moves each card, then resizes it.
7. `Overlay::panel_away` gives the place of the panel when a pinned pair keeps it away. `Shell` then moves the panel.
8. `Shell` shows the band or the panel.

All the windows are on one screen. `Session` keeps one `Monitor` for all of them. `Overlay` keeps the places on this screen. `Overlay` also keeps the height of the content of each card. A card shortened on a low screen therefore takes its full height again on a higher one.

`Monitor` holds the place of a screen on the desktop. `Monitor::places` gives the places of the windows on this screen, for one `OverlayPlace`. `look::corner` adds this place to the place of a window. The study gives [the rules](../design/overlay-study.md#screen-of-the-overlay).

**Place on the top edge.** The setting [`overlayPlace`](configuration.md#overlayplace) goes through these steps:

1. `settings_answer::read` reads it with `OverlayPlace::from_key`. The field `place` of `Settings` holds it.
2. `until_lost` gives `Event::PlaceChosen` at each answer that holds a valid place.
3. `Overlay` answers with the command `TakePlace`. For the first place, it adds the command `ShowBand` (below).
4. `Shell` calls `take_place` of `OverlayWindows`.
5. `Session` compares the place with the present one. If they are the same, it does nothing. Otherwise, it logs the new place. It moves the panel. It also moves the band and its button when they exist. It then returns their new places.
6. `Overlay::fit` takes these places for the next cards.
7. `Overlay::arrange` gives the commands that put the open cards at their places. A card that is pinned or moved by the player stays where it is. When the list of the copies is open, `arrange` also puts the panel and the list at their places. It then moves a pinned card that the list would cover. `Shell` applies these commands after those that still wait.

`Session` holds the present place. It starts at `OverlayPlace::default()`, the centre. Only the hidden panel exists then. `follow_game` uses the present place on the new screen. `follow_game` and `take_place` both move the windows with `Windows::go_to`. This function resizes the windows only when the screen changes. The study gives [the rules](../design/overlay-study.md#place-on-the-top-edge).

**First show of the band.** The overlay stays unseen until it knows its place:

```mermaid
sequenceDiagram
  participant native
  participant backend
  participant Shell
  participant Overlay
  participant Session
  native->>Session: Session::start
  Session->>Session: create the hidden panel
  native->>backend: watch
  loop until an answer holds a valid place
    backend->>backend: GET /api/settings
  end
  backend->>Shell: PlaceChosen, through the event loop
  Shell->>Overlay: handle
  Overlay-->>Shell: TakePlace, ShowBand
  Shell->>Session: take_place
  Shell->>Session: follow_game
  Shell->>Session: show_band
  Session->>Session: create the band and its button, visible
```

- `Overlay` remembers that it knows its place. It therefore gives `ShowBand` only once.
- `show_band` creates the windows inside the event loop, like `show_card`. They are visible from their creation. No call shows them later.
- When `show_band` fails, `Shell` logs the failure and calls `Overlay::band_failed`. The event loop then ends.

`startup` starts the overlay in this order:

1. It reads the arguments and the environment variables.
2. It reads the configuration with `Config` of `d2r-server`.
3. It opens the log file.
4. It takes the lock of the data folder. It holds the lock until the windows stop. Two cases stop it here, without any window:
   - another overlay holds this lock: it ends with success;
   - the lock cannot be taken: it logs an `ERROR` line and ends with a failure.
5. It checks that WebView2 is there.
6. It calls `native::run`, which runs the windows until they stop.

`native::run` then does this:

1. It listens on the pipe of the overlay (`channel::listen`). The overlay goes on without the pipe if it cannot be opened. It also goes on if the pipe stops working later.
2. It creates the hidden panel (`Session::start`).
3. It watches the backend (`backend::watch`).
4. It runs the event loop.

**Loss of the backend.** `watch` starts a thread. This thread does not block the event loop. `until_lost` sends a first request with `answer`. It then waits and sends another request, again and again.

- The request is `GET /api/settings`. This route does not wait for a scan.
- The first byte of any answer is enough to know that the backend answers.
- `answer` reads the rest of the answer too, up to 65 536 bytes (`LONGEST_ANSWER`). `settings_answer::read` finds the shortcut, the place and the limit of the cards in it.
- The first request goes without a pause. Its failure does not count.
- `PACE` holds two times of 5 s: the pause before each of the next requests and the longest wait for an answer. The wait for an answer starts once the connection is made. The connection has no longest wait of its own.
- `LIMIT` is 3. The overlay stops after this number of failures in a row. An answer sets the count back to zero.

**Reading asked by the page.** The page sends `settingsSaved` when the settings of the overlay are saved. The overlay then reads them without waiting for the pause.

```mermaid
sequenceDiagram
  participant Page as Page of the panel
  participant Overlay
  participant ReadNow
  participant until_lost
  participant Backend
  Page->>Overlay: settingsSaved
  Overlay->>ReadNow: command ReadSettings, through Shell and Session
  ReadNow->>until_lost: ends its pause
  until_lost->>Backend: GET /api/settings
  Backend-->>until_lost: the new settings
  until_lost->>Overlay: ShortcutChosen, PlaceChosen, CardLimit
```

- `ReadNow` and `until_lost` share a channel that holds one request at most. Several saves before the next reading give one reading.
- The same thread makes every reading. Two readings therefore never run together.
- This reading does not move the next periodic one.
- Its failure does not count. The overlay therefore never stops sooner because of the saves.
- Its answer sets the count back to zero, like any answer.

The study gives [the reasons for these values](../design/overlay-study.md#when-the-overlay-runs).

**Limit of the cards.** The same answer gives the limit of the cards. `settings_answer::read` reads [`maxFloatingCards`](configuration.md#maxfloatingcards) in it.

- `until_lost` gives `Event::CardLimit` for the first value and for each new one.
- An answer without a readable value changes nothing.
- `Overlay` uses 10 (`CARD_LIMIT`) before the first value.

The windows:

| Module | Main types | What it does |
|---|---|---|
| `native` | `run`, trait `Desktop` | runs the event loop of `tao` and gives its events to `Session`. It implements `System`, with `tao` for the windows and `wry` for their pages. It decides nothing |
| `desktop` | `UserDesktop`, `launch` | implements `Desktop` on the Windows session of the user. It shows the panel, gives it the keyboard and takes the shortcuts with `global-hotkey` |
| `win32` | functions `take_foreground`, `foreground`, `top_level_windows`, `owner`, `is_shown`, `area`, `enable`, `pass_clicks`, `raise`, `never_activate` | the Win32 calls that `tao` and `wry` do not offer. It is the only module with `unsafe` code |
| `src/main.rs` | | `d2r-overlay.exe`, no console |
| `build.rs` + `resources.rc` | | the icon embedded in `d2r-overlay.exe`, through the crate `embed-resource`. It is the file `icons/d2r-save-manager.ico` of `d2r-server`, not a copy |

**What the tests run.**

| Code | Tests |
|---|---|
| every module of the first table | tests without any window. Those of `shell` and `session` use fakes written by hand. Those of `channel` use real named pipes, named after a temporary folder. Those of `backend` use a fake backend on a free port |
| `win32`, except `take_foreground` | tests on message-only windows. Windows never shows these windows. The test of `pass_clicks` uses a hidden window of the desktop, because Windows refuses the style `WS_EX_LAYERED` to a message-only one. The tests of `foreground`, `top_level_windows`, `is_shown` and `area` only read the windows of the desktop |
| `native` | one test, ignored by default. It keeps its windows hidden |
| `desktop`, `take_foreground`, `main` | no automatic test. Running this code would take the keyboard of the user |

The mutations leave out `native`, `desktop`, `main` and `take_foreground`. The [coverage ledger](../development/testing.md#the-ledgers) lists the files of this code.

**Windows created by `session`.**

- The panel is created hidden at the start, on the search.
- The band and its button are created visible, at the first `Event::PlaceChosen`. The mouse goes through the band. Its page is disabled.
- `show_panel` and `hide_panel` put the band, then its button, above the other windows (`Windows::raise_band`). The study gives [the reason](../design/overlay-study.md#window-properties).
- The button of the band is a transparent window without a page. A left click on it gives the same event as the message `toggle`.
- The window of a card is created with the card and destroyed with it. It refuses to be activated by a click.
- The window of the list of the copies follows the same rules as that of a card. `show_beside` creates both.

While the panel is shown, `session` looks at the foreground before each of these gestures:

- close a card;
- close the list of the copies;
- hide the panel.

When a card or the list of the copies is in the foreground, `session` first puts the panel there. The study gives [the reason](../design/overlay-study.md#the-keyboard-and-the-cards).

`session` takes no shortcut while it creates the panel. It takes the shortcut at the first `Event::ShortcutChosen`.

A request to close any window stops the overlay. This request comes from Alt + F4, from another program or from Windows. `of_window` gives `Event::PanelClosed` for the panel and the order "stop" for the other windows.

The panel, the cards and the list of the copies start at their height in `Places`. The panel and the list never exceed this height. A card can exceed it. `Places::highest_card` gives the limit of a card. The list has the width of a card. It also starts at the height of a card.

**Events and commands of `overlay`.** The table lists the events that give commands in each state. Any other event gives no command.

| State | Event | Commands, in their order |
|---|---|---|
| place not known yet | the first place of the settings (`PlaceChosen`) | take this place, then show the band. The overlay is then folded |
| place not known yet | the shortcut, or "open the settings" from the notification-area icon | none. `Overlay` logs that it ignores the opening |
| folded | the shortcut or `toggle` | unfreeze the pinned cards, then show the panel, on the last view it showed. Tell the pages that the panel is open |
| open | the shortcut, `toggle` or `fold` | close the list of the copies. Freeze each pinned card, then close each other card. Then hide the panel, and bring it back to its place. Tell the pages that the panel is folded |
| open | `escape` of the panel or of a card, when no list of the copies is open | freeze each pinned card, then close each other card. Then hide the panel. Tell the pages that the panel is folded |
| open | two looks in a row find the game in the foreground, after the overlay had it | close the list of the copies. Freeze each pinned card, then close each other card. Then hide the panel, and bring it back to its place. Tell the pages that the panel is folded |
| open | `openCard`, when this row or this copy already has its card | put this card above the others, and place it again. Then close each other card that is not pinned. Tell the panel which rows have no card any more |
| open | `openCard`, when at least one card is not pinned. The row or the copy has no card yet | keep the card not pinned that was opened last. Close the other cards that are not pinned, then the oldest cards beyond the limit. Put the card kept above the others, load the new address in it, then place it again. Tell the panel which rows have no card any more |
| open | `openCard`, when every card is pinned or no card is open | close the oldest cards beyond the limit. When the list of the copies is open and has no room for one more card, move the panel and the list. Then show a new card. Tell the panel which rows have no card any more |
| open | `openCopies`, when no list of the copies is open | move the panel if the list needs it. Then show this list. Then place again the pinned cards in its way and the cards that are not pinned |
| open | `openCopies`, when another list is open. Its `itemId` is different | put the window of the list above the other windows, then load the new address in it. Tell the panel that the former list has closed |
| open | `openCopies`, when this list is already open. Its `itemId` is the same | close the list and bring the panel back to its place. Then place again the cards that are not pinned |
| open | `closeCopies` or `escape`, when the list is open | close the list and bring the panel back to its place. Then place again the cards that are not pinned. The panel stays open |
| open | `previousCopy`, `nextCopy` or `chooseCopy`, when the list is open | give this key to the page of the list, as an [order](#order-of-a-key-for-the-list-of-the-copies) |
| folded | `openCopies` | tell the panel that this list has closed. No list opens |
| open | `pinCard`, `unpinCard` | load the new address of the card, unless nothing changes |
| open | `grabCard` | put the card above the others |
| open | `moveCard`, after `grabCard` | move the card, unless it is there already |
| folded or open | `closeCard` | close the card |
| open | `closeCards` | close each card that is not pinned, the oldest one first |
| folded | `unpinCard` | close the card |
| folded or open | `settingsSaved` | read the settings at once |
| folded or open | `opacity` | tell this opacity to the page of the band, then to the page of each open card. When the list of the copies is open, tell it to its page last |
| folded or open | `askPanel` | tell the page that sent it whether the panel is open |
| open | `openSettings`, `openSearch` | load this view in the panel, unless the panel already shows it |
| folded or open | `contentHeight` | give this height to the window that sent the message. For the panel and the list, the limit is their height in `Places`. For a card, it is `Places::highest_card`. A card that would pass the bottom of the screen first goes up. A card placed again can come down (see `place_again`). The list of the copies exists only while the panel is open |
| folded | "open the settings" from the notification-area icon | load the settings in the panel, unless the panel already shows them. Unfreeze the pinned cards, then show the panel. Tell the pages that the panel is open |
| open | "open the settings" from the notification-area icon | load the settings in the panel, unless the panel already shows them. Then show the panel |
| folded or open | the shortcut of the settings (`ShortcutChosen`) | take this shortcut |
| folded or open | the place of the settings (`PlaceChosen`) | take this place. When it is a new place, `Shell` then asks `Overlay::arrange` for the commands that place the list of the copies and the cards again. When the list is open, these commands can move the panel too |
| folded or open | `askShortcut` | tell the shortcut to the page of the panel |
| folded or open | `quit` | stop, asked in the panel |
| open | the panel is asked to close (`PanelClosed`) | stop, asked in the panel |
| folded | the panel is asked to close (`PanelClosed`) | stop, for another cause |
| folded or open | "stop" from the icon, or the backend no longer answers | stop, for another cause |

A row of the search results can have several cards, one for each of its copies. A [reference card](frontend.md#reference-card-of-the-overlay) is the only card of its key. Each time the last card of a row closes, the overlay also tells the panel. This holds for every row of the table.

Two cards or more can be without a pin at once. This happens when the user opens a card beside a pinned one, then unpins the first. The next `openCard` leaves at most one card without a pin. This card is the one it asks for.

Each time the list of the copies closes, the overlay also tells the panel.

Before the place is known, the overlay treats these events as when it is folded:

- the shortcut of the settings;
- `contentHeight`, `askShortcut`, `settingsSaved` and `opacity` of the panel. The page of the panel is loaded before the band shows. No page receives this opacity, because the band does not exist yet;
- every stop.

The looks at the foreground come from the module `session`.

The orders of the icon come from the module `channel`. The menu of the icon, the end of the game and Quit send them.

The shortcut and the place of the settings, the limit of the cards and the loss of the backend come from the module `backend`. A new limit gives no command. It counts at the next `openCard`.

A stopped overlay gives no more commands. A message of a card already closed gives none either.

A message of the list of the copies can arrive after the list has closed. The table supposes that no other list is open:

| Message | Commands |
|---|---|
| `closeCopies`, `escape`, `contentHeight` | none. This `escape` never folds the overlay |
| `openCard`, while the panel is open | those of any `openCard`. The overlay does not check that the list is still open |
| `openCard`, once the overlay is folded | none |

`previousCopy`, `nextCopy` and `chooseCopy` of the panel can also arrive after the list has closed. They give no command.

A frozen card receives neither the mouse nor the keyboard. The clicks on it go to the window under it. This window is the game. `freeze_card` of `OverlayWindows` makes two gestures:

| Gesture | On | To freeze | To unfreeze |
|---|---|---|---|
| `System::enable` | the page | disable it | enable it |
| `System::pass_clicks` | the window | let the mouse go through it | give it the mouse back |

When the window of a card cannot be created or cannot load its page, `Shell` closes this card. It then calls `Overlay::forget`. The same row can open the card again. The list of the copies has the same rule. `Shell` then applies the commands of `Overlay::close_copies_alone`. The panel therefore also comes back to its place.

**Messages of the page.** `Event::Page` carries the window that sent the message. The table gives the closed list of `PageMessage`. It also gives the windows that may send each message. A message from another window gives no command.

| Message | Field | Windows that may send it |
|---|---|---|
| `toggle` | none | band |
| `fold` | none | panel |
| `escape` | none | panel, card, list of the copies |
| `openCard` | `itemId`, the key of a row of the search results or of the card of an item without a copy to show. An optional `copy`, the identifier of one of its copies | panel, list of the copies |
| `openCopies` | `itemId`, the key of a row of the search results, then `?q=` and the text of the search. The overlay reads nothing in it. So two different texts are two different lists for it, even for the same row | panel |
| `closeCopies` | none | panel, list of the copies |
| `previousCopy`, `nextCopy`, `chooseCopy` | none | panel |
| `closeCard` | none | card |
| `closeCards` | none | panel |
| `pinCard` | none | card |
| `unpinCard` | none | card |
| `grabCard` | none | card |
| `moveCard` | `x` and `y`, the distances of the mouse from the point of `grabCard`, to the right and down, in logical pixels | card |
| `openSettings` | none | panel |
| `openSearch` | none | panel |
| `contentHeight` | `height`, the height of the content in logical pixels | panel, card, list of the copies |
| `opacity` | `percent`, the opacity in percent, from 10 to 100 | panel |
| `askShortcut` | none | panel |
| `askPanel` | none | band, card |
| `settingsSaved` | none | panel |
| `quit` | none | panel |

The search and the settings of the panel send `contentHeight`. The card and the list of the copies send it too. A card only acts for itself. The study gives [the rules for the page](../design/overlay-study.md#the-page).

<a id="message-of-escape"></a>**Message of Escape.** Every page sends `escape` when it receives the key Escape. A repeated Escape, from a key held down, sends nothing. A page does not know which other windows are open. So the overlay chooses what the key closes. It looks at four things:

- whether the panel is open;
- whether the list of the copies is open;
- which window sent the message;
- for a card, whether this card is still open.

The page of the band listens to Escape too. The overlay ignores its `escape`. The diagram shows the other windows.

```mermaid
flowchart TD
  key["escape"] --> open{"is the panel open?"}
  open -->|no| none["no command"]
  open -->|yes| list{"is the list of the copies open?"}
  list -->|yes| close["close the list, bring the panel back to its place, place the cards that are not pinned again"]
  list -->|no| from{"which window sent it?"}
  from -->|"the list, which has just closed"| none
  from -->|"the panel or an open card"| fold["fold the overlay"]
```

An `escape` of a card already closed gives no command, even when the list is open.

`PageMessage::parse` refuses these texts:

| Text refused | Refusal (`RefusedMessage`) |
|---|---|
| a text that is not JSON, or a `type` outside the list | `Unknown` |
| a field that no message has, or a field written twice | `Unknown` |
| an `itemId` or a `copy` that is not a text | `Unknown` |
| a `height` that is not an integer from 1 to 4294967295 | `Unknown` |
| an `x`, a `y` or a `percent` that is not an integer from -2147483648 to 2147483647 | `Unknown` |
| `openCard` or `openCopies` when its `itemId` is missing, empty or `null` | `Field` |
| `openCard` when its `copy` is empty | `Field` |
| `contentHeight` when its `height` is missing or `null` | `Field` |
| `moveCard` when its `x` or its `y` is missing or `null` | `Field` |
| `opacity` when its `percent` is missing or `null` | `Field` |
| `opacity` when its `percent` is outside `MIN_OVERLAY_OPACITY` to `MAX_OVERLAY_OPACITY` of `d2r_app::settings`, 10 to 100 | `Field` |
| an `itemId` outside `openCard` and `openCopies` | `Field` |
| a `copy` outside `openCard` | `Field` |
| a `height` outside `contentHeight` | `Field` |
| an `x` or a `y` outside `moveCard` | `Field` |
| a `percent` outside `opacity` | `Field` |

A reference card is the card of an item without a copy to show. Its key looks like `reference:unique:7`. The overlay reads nothing in an `itemId`. So its tables hold this card as the card of a row. Only the page [tells it apart](frontend.md#reference-card-of-the-overlay).

An `openCard` whose `copy` is `null` opens a card without a copy, like an `openCard` without a `copy`. The page opens a card without a copy for a reference card only. For the key of a row, it would show no card.

`quit` stops the overlay. `Shell` logs who asked for it.

<a id="exit-code-of-a-stop"></a>**Exit code of a stop.** The command `Stop` carries a `StopCause`. `StopCause::exit_code` gives the exit code of the process:

| `StopCause` | Exit code |
|---|---|
| `AskedInPanel` | 10, the constant `STOPPED_FROM_PANEL` of `overlay_link` |
| `BandFailed` | 1 |
| `Other` | 0 |

1. `Session::follow` ends the event loop with this code.
2. `native::run` returns it.
3. `startup::run` ends the process with it.
4. `OverlayControl` reads it and chooses the line of its log.

<a id="order-of-the-shortcut"></a>**Order of the shortcut.** The overlay tells the page of the panel which shortcut works. It runs this script in the page:

```js
window.overlayShell?.receive({"listened":"Ctrl+Space","refused":"Ctrl+Alt+F5","type":"shortcut"})
```

| Field | Type | Value |
|---|---|---|
| `type` | text | always `shortcut` |
| `listened` | text or `null` | the shortcut that opens the overlay now. `null` when none works |
| `refused` | text or `null` | the shortcut of the settings, when Windows refused it. `null` when nothing is refused |

`listened` and `refused` are always there. Their text has the [form of the setting](configuration.md#shortcut-of-the-overlay).

| `listened` | `refused` | Meaning |
|---|---|---|
| `null` | `null` | the overlay has not read its settings yet |
| X | `null` | the overlay listens to X |
| Y | X | X was refused. The overlay still listens to Y |
| `null` | X | X was refused. The overlay has no shortcut. Windows has granted it none since its start |

The order goes to the page of the panel only. It goes in two cases:

- one of the two fields has changed;
- the page has sent `askShortcut`.

An order sent before the page is loaded is lost. A view that shows the shortcut therefore sends `askShortcut` when it appears.

After a change of the setting, the order comes at the next reading of the settings. `settingsSaved` asks for this reading at once. Without this message, the reading comes within about 5 s. Until then, the change is waiting. The shortcut of the setting is neither `listened` nor `refused`. No order comes when nothing changed for the overlay. This happens when the user saves the same value again.

<a id="order-of-a-closed-card"></a>**Order of a closed card.** The overlay tells the page of the panel which key has no card any more. It is the key of a row or of a reference card. The panel can then unselect its row or its line.

```js
window.overlayShell?.receive({"itemId":"item:/Eikar#0","type":"cardClosed"})
```

| Field | Type | Value |
|---|---|---|
| `type` | text | always `cardClosed` |
| `itemId` | text | the key of the row or of the reference card, as `openCard` gave it |
| `copy` | text | only for a pair: the `copy` that `openCard` gave |
| `with` | text | only for a pair: the `with` that `openCard` gave |

The order of a closed pair holds these four fields:

```js
window.overlayShell?.receive({"copy":"/Eikar#0","itemId":"unique:7","type":"cardClosed","with":"spare:/Toto#3"})
```

- The order goes to the page of the panel only.
- It goes each time a [pair](../design/overlay-study.md#place-of-a-pair) closes, or leaves its window to another card. The other cards of its row do not matter.
- A pair does not count among the cards of its row. An order without `with` therefore says nothing about the pairs.
- For a row, it goes when the last card of this row closes. The card of each of its copies counts.
- It also goes when a [reference card](frontend.md#reference-card-of-the-overlay) closes. This card has no row. `itemId` is then its own key, such as `reference:unique:7`. The panel unselects the line that opened it.
- A card closes in these cases:
  - the user closes it with the ✕;
  - the page sends `closeCards`;
  - `openCard` arrives for another card, and this one is not pinned;
  - the overlay folds and the card is not pinned;
  - `unpinCard` arrives after a fold;
  - the limit of the cards is passed;
  - the card cannot be shown, or cannot load its new address.
- The order also goes when an open card takes an item that has another key. `itemId` is then the former key. It is the key of a row or of a reference card.
- It does not go while another card shows the same row or one of its copies. A card can thus go from a row to one of its copies without this order.
- It goes to the hidden panel too, after a fold.
- It does not go when the overlay stops.

<a id="order-of-a-closed-list-of-the-copies"></a>**Order of a closed list of the copies.** The overlay tells the page of the panel that a list of copies is no longer open. The panel can then unmark the number that opened it.

```js
window.overlayShell?.receive({"itemId":"unique:7?q=shako","type":"copiesClosed"})
```

| Field | Type | Value |
|---|---|---|
| `type` | text | always `copiesClosed` |
| `itemId` | text | the `itemId` that `openCopies` gave |

- The order goes to the page of the panel only.
- It goes each time the list closes:
  - the panel sends `openCopies` for the open list;
  - the panel or the list sends `closeCopies`;
  - the panel, a card or the list sends `escape`;
  - the overlay folds;
  - the list cannot be shown, or cannot load its new address.
- It also goes when the window takes another list. This list can be the one of the same row with another text. `itemId` is then the one that `openCopies` gave for the former list.
- It also goes when `openCopies` arrives once the overlay is folded. No list opens then. The panel sent this message just before the fold. It had already marked the list as open. Without this order, it would give its next arrows to a list that is not there.
- At a fold, it goes before the panel is hidden.
- It does not go when the overlay stops.

<a id="order-of-a-key-for-the-list-of-the-copies"></a>**Order of a key for the list of the copies.** The panel keeps the keyboard while the list is open. A click on the list does not take it. So the panel sends the key to the overlay. The overlay gives it to the page of the list. The order has the same text as the message.

The list can still get the foreground, if its page takes it. Its page then receives the keys itself. Escape makes it send [`escape`](#message-of-escape). The arrows no longer move the highlight.

```js
window.overlayShell?.receive({"type":"nextCopy"})
```

| Key typed in the panel | Message of the panel, then order to the list | What the page of the list does |
|---|---|---|
| ↑ | `{"type":"previousCopy"}` | highlights the previous copy. On the first copy, nothing changes |
| ↓ | `{"type":"nextCopy"}` | highlights the next copy. On the last copy, nothing changes |
| Enter | `{"type":"chooseCopy"}` | sends `openCard` with the highlighted copy, like a click on it |

```mermaid
sequenceDiagram
  participant Panel as Page of the panel
  participant Overlay
  participant List as Page of the list
  Panel->>Overlay: nextCopy
  Overlay->>List: nextCopy
  Panel->>Overlay: chooseCopy
  Overlay->>List: chooseCopy
  List->>Overlay: openCard, with itemId and copy
```

- `type` is the only field of the order.
- The order goes to the page of the list only. It goes once per message.
- It goes only while the list is open.
- The overlay keeps nothing for it. The page of the list knows which copy is highlighted.
- An order sent before the page of the list is loaded is lost. The key then does nothing.
- The key does nothing either while the page shows no copy. The page has not read the copies yet, its reading failed, or it found none.
- Enter held down sends `chooseCopy` once at most. The panel ignores the repeats of Enter while the list is open. The Enter that opens the list therefore does not choose its first copy. An arrow held down sends its message at each repeat.

<a id="order-of-the-panel"></a>**Order of the panel.** The overlay tells the pages of the band and of the cards whether the panel is open.

```js
window.overlayShell?.receive({"open":true,"type":"panel"})
```

| Field | Type | Value |
|---|---|---|
| `type` | text | always `panel` |
| `open` | boolean | `true` when the panel is open, `false` when it is folded |

| When | Pages that receive it |
|---|---|
| the panel opens | the band, then each open card |
| the panel folds | the band, then each pinned card |
| the page of the band or of a card has sent `askPanel` | this page only |

An order sent before the page is loaded is lost. A page therefore sends `askPanel` once, when it is ready. The page of the panel never receives this order. The list of the copies never receives it either. This list closes when the panel folds.

<a id="order-of-the-opacity"></a>**Order of the opacity.** The player moves the slider of the opacity in the settings. The overlay tells the new opacity to the other pages. They show it at once.

```js
window.overlayShell?.receive({"percent":35,"type":"opacity"})
```

| Field | Type | Value |
|---|---|---|
| `type` | text | always `opacity` |
| `percent` | integer | the opacity in percent, from 10 to 100 |

```mermaid
sequenceDiagram
  participant Panel as Page of the panel
  participant Overlay
  participant Others as Pages of the band, of the cards and of the list
  participant Backend
  loop while the slider moves
    Panel->>Overlay: opacity, with percent
    Overlay->>Others: opacity, with the same percent
  end
  alt the slider is released
    Panel->>Backend: saves the setting overlayOpacity
  else the save is refused, or the settings close before
    Panel->>Overlay: opacity, with the saved percent
    Overlay->>Others: opacity, with the saved percent
  end
```

- The order goes to the band, then to each open card or pair. When the list of the copies is open, the order goes to it last.
- The order goes once per message.
- The save can be refused, or the settings can close before the slider is released. The panel then sends the saved opacity, and the other pages take it again.
- The page of the panel never receives it. The button of the band has no page.
- The overlay keeps nothing for it and saves nothing. The page of the panel saves [`overlayOpacity`](configuration.md#overlayopacity) itself.
- An order sent before a page is loaded is lost. This page shows the saved opacity.
- The message and the order are not logged, because many come each second. Only a refused message or an order that cannot be given [is logged](configuration.md#what-the-logs-record).

**Rules on the keyboard.** The tests of `overlay` check these rules over every sequence of three events. The looks at the foreground are among these events. The sequences start from seven states:

- the start of the overlay, whose place is not known yet;
- the folded overlay, without any card;
- one card;
- one card, with the list of the copies;
- two cards, one of them pinned;
- the same, folded;
- two cards, none of them pinned.

The rules:

- `Command::ShowPanel` is the only command that gives the keyboard to a window. That window is the panel.
- Only the shortcut, a click on the band and the order "open the settings" of the icon produce this command.
- Neither the panel, nor the list of the copies, nor a card opens before the band shows.
- The list of the copies is never open while the panel is hidden.
- A key goes to the list of the copies only while this list is open. It goes as an [order](#order-of-a-key-for-the-list-of-the-copies). The panel keeps the keyboard.
- Folding always hides the panel. Hiding it gives the keyboard back to the game.
- The folded overlay shows no card but the pinned ones. All of them are frozen.

These rules cover the commands. They do not prove what Windows does with them.

### d2r-replay and xtask

| Crate | Module or command | What it does |
|---|---|---|
| `d2r-replay` | (crate) | test bench of the API golden files: replay against a `Router`, normalisations; also used by `cargo xtask compare` |
| `d2r-replay` | `index` | the golden requests, in their order |
| `d2r-test-tag` | (crate) | attribute `tag`: adds the type of a test at the end of its compiled name. See [Types of the tests](../development/testing.md#types-of-the-tests) |
| `xtask` | `verify` | the gates: layers of the modules of `d2r-app`, types of the tests, fmt, clippy, tests, coverage, ledgers, mutations, cargo deny |
| `xtask` | `layers` | reads the layers file (`Layers`) and the `crate::` paths of the sources of `d2r-app`. `judge` finds the links that do not go to a strictly lower layer |
| `xtask` | `tags` | reads the tags of the tests. `check` counts the tests of each type. It also finds the tests with no tag, several tags or an unknown type. The command `test-types` prints the counts |
| `xtask` | `mutants` / `mutants-check` | the CI shards of the mutation run |
| `xtask` | `measure` | start-up, scans, memory |
| `xtask` | `compare` | two servers compared; `--writes`, `--exhaustive` |

### Front-end components

The views of `frontend/src/components/`. Their detail: [frontend.md](frontend.md). The column Folder gives the folder of each component in `components/`. The rule that chooses this folder: [frontend.md, Folders of the components](frontend.md#folders-of-the-components).

| Area | Component | Folder | What it is |
|---|---|---|---|
| Characters tab | `CharactersView` | `characters/` | the tab |
| Characters tab | `CharacterCard` | `characters/` | a character card, while no character sheet is open |
| Characters tab | `CharacterRow` | `common/owner/` | a character as one row of a narrow list, on two lines: small portrait, name, then class, level and alert marks. Used by CharactersView beside an open character sheet, and by BackupRestore for the characters of a backup |
| Characters tab | `FolderSidebar` | `characters/` | the folders: active characters and archive folders |
| Characters tab | `MoveMenu` | `common/owner/` | "Move to…" list of the character moves |
| Characters tab | `SizeSelect` | `characters/` | "Free space" list of the room search on mules |
| Sheets | `CharacterDetail` | `character-sheet/` | sheet of a character: header, tab bar, bar under the tabs, side window, floating cards. It keeps the state shared by the tabs |
| Sheets | `SheetOverview` | `character-sheet/` | Overview tab: free-space strip of a mule, legend of the marks, whole layout, summary |
| Sheets | `OverviewSummary` | `character-sheet/` | summary of the key values of a character, under the grids of the Overview: survival, resistances in Hell, skills of the buttons, speeds and luck |
| Sheets | `SheetCharacter` | `character-sheet/` | Character tab: legend of the colours, doll, skills of the buttons, three blocks of statistics: main, resistances, advanced. The main block also shows the defense, the attack rating and the damage. Each block also shows the values with the skills |
| Sheets | `WeaponExchange` | `character-sheet/` | button of the Character tab that simulates the exchange of the two weapons in hand. It stands on the doll |
| Sheets | `SheetMercenary` | `character-sheet/` | Mercenary tab: card of the mercenary, doll, its skills, the same three blocks of statistics |
| Sheets | `SheetItems` | `common/item-list/` | Items tab of a character or of a shared stash: filter, list of the items by location, docked card of the chosen item |
| Sheets | `LayoutLegend` | `common/item-layout/` | legend of the marks of a tile, on LegendRow. SheetOverview and StashOverview mount it |
| Sheets | `StashDetail` | `stash/` | sheet of a shared stash: header, tab bar, floating cards. It keeps the state shared by the tabs |
| Sheets | `StashOverview` | `stash/` | Overview tab of a shared stash: filter, legend of the marks, grids of the normal tabs |
| Sheets | `StashStacks` | `stash/` | Runes, Gems and Materials tabs of a shared stash: filter, stacks by sub-group |
| Sheets | `CharacterLayout` | `common/item-layout/` | layout of a character: grids, doll, mercenary |
| Sheets | `EquipmentDoll` | `common/item-layout/` | equipment doll, weapon sets I / II |
| Sheets | `ItemGrid` | `common/item-layout/` | a grid of items |
| Sheets | `FreeSpacePanel` | `common/item-layout/` | free-space strip of a character: the sheet of a mule, and the owners of the Transfer tab |
| Sheets | `MercenaryCard` | `character-sheet/` | card of the mercenary |
| Sheets | `GoldLine` | `common/owner/` | gold of a character or of a shared stash, on one line: picture of the gold, place, amount |
| Sheets | `PickMark` | `common/item-layout/` | tick of an item picked for a move, on its tile in ItemGrid and EquipmentDoll, and of a ticked favourite in FavouriteTick |
| Items | `ItemsView` | `items/` | Items tab: the query, the results with their active filters and their foot, the card of the chosen item |
| Items | `ItemFilters` | `items/` | "Search" window of the Items tab: text, help, examples, filters, export. It keeps no value and emits each change |
| Items | `ItemResultRow` | `items/` | a result of the Items tab: its row, then the column of its buttons |
| Items | `ExportMenu` | `items/` | button and menu of the inventory export, at the bottom of the "Search" window |
| Items | `ItemCardColumn` | `common/item-card/` | card of an item, wherever one is shown. It is a column of blocks: description, favourite lists, then the open tab. The tabs are its copies, its rolls and its set. A band above the description gives the portrait of the owner, the item, the owner, the place and the size. The card is docked in its page, or it floats and its band moves it. The band can hold a fold button, a pin and a ✕. A folded card keeps its band and its buttons. Under them, it shows only the picture, the name, the runes of a runeword, the base name when it differs from the name, and the meta line (quality, type, tier, item level) |
| Items | `CardTabs` | `common/item-card/` | the tab bar of the card: Copies, Rolls, Set. The card of the overlay has no tab Copies. A single tab has no bar. Shared by ItemCardColumn and OverlayCard |
| Items | `CardTools` | `common/item-card/` | the buttons in the corner of a card: the fold button, the pin and the ✕. Shared by ItemCardColumn, ItemPairCard, CollectionEntryDetail, CollectionReferenceCard and OverlayCard. Only ItemCardColumn and ItemPairCard have the fold button |
| Items | `CardPlace` | `common/item-card/` | the band above the description of an item: the portrait of its owner, its name, its owner, its place, its size and its archive folder. Shared by ItemCardColumn and ItemPairCard |
| Items | `ItemPairCard` | `common/item-card/` | floating card of two copies of an item: one dialog, moved by either band, with one set of buttons. Used by SpareView |
| Items | `ComparedCards` | `common/item-card/` | the two cards side by side, aligned line by line. The page gives the buttons, the place and the favourite lists. ItemPairCard and OverlayPair use it |
| Items | `CardBand` | `common/item-card/` | the coloured band above one of the two cards |
| Items | `ComparedLine` | `common/item-card/` | a line of the description. When it differs from the other card, it has a colour and a gap |
| Items | `ItemTooltip` | `common/item-card/` | description of an item, first block of its card |
| Items | `ItemPicture` | `common/item-card/` | picture above the name of an item. Shared by ItemTooltip and ReferenceItemText |
| Items | `ReferenceItemText` | `common/item-card/` | text of a unique or of a set item described from the game tables, with the range of each value that varies. Used by CollectionReferenceCard and OverlayReferenceCard |
| Items | `RollsPanel` | `common/item-card/` | block of the rolls of an item, on its card |
| Items | `RollsList` | `common/item-card/` | the rolls of an item, one line each: its text, a bar, its value and its range. Shared by RollsPanel and OverlayCard |
| Items | `SetPanel`, `UniquePanel` and `RunewordPanel` | `common/item-card/` | a set, a unique, a runeword and their owners |
| Items | `BandCount` | `common/item-card/` | the count on the right of the header of a block of an item card: the number alone, the whole text for a screen reader |
| Items | `CopiesPanel` | `common/item-card/` | block of the copies of a unique, of a runeword or of a piece of a set |
| Items | `CopyList` | `common/item-card/` | the copies of an item, one line each: owner, place, badge of a mule, folder of an archived owner. Shared by CopiesPanel, SetPanel and OverlayCardSet |
| Items | `OwnerPortrait` | `common/owner/` | portrait of the owner of an item, in the band of its card: image of the class, its two letters, or a chest for a shared stash |
| Items | `OwnerLink` | `common/owner/` | name of an owner, link to its sheet |
| Items | `ItemBadges` | `common/item-list/` | status icons of an item |
| Items | `ItemTypeIcon` | `common/item-list/` | icon of an item type |
| Items | `ItemSize` | `common/item-card/` | inventory size of an item |
| Collection tab | `CollectionView` | `collection/` | Collection tab: three windows, the collections, the wall and the statistics. A click on a category or on a last find leads to the wall |
| Collection tab | `CollectionSelector` | `collection/` | top of the left window: the list of the collections (global, dated, each trophy), the start and the deletion of the dated collection after a confirmation, the lines of its state, the button of the restore. A line says why a button is disabled |
| Collection tab | `CollectionSummary` | `collection/` | summary of a started collection, in the left window: the count found, then a row with a bar per category |
| Collection tab | `CollectionStats` | `collection/` | window "Statistics" of a started collection: progress chart, then the last finds in whole rows |
| Collection tab | `CollectionBar` | `collection/` | bar of a percentage found, green when complete |
| Collection tab | `CollectionProgressChart` | `collection/` | SVG step chart of the cumulative finds over time, with its numbers as text. Under it, the pace of the finds over a period chosen by the user |
| Collection tab | `CollectionWall` | `collection/` | wall of a started collection: filter, search by name, legend, groups at any depth, floating cards of the entries |
| Collection tab | `CollectionTile` | `collection/` | one entry of the wall: picture (the runes of a runeword), name, state, novelty |
| Collection tab | `CollectionEntryDetail` | `collection/` | card of a found entry: its picture, its find and where its copies are, each opening its owner on the item |
| Collection tab | `CollectionReferenceCard` | `collection/` | card of a missing unique or set item: the item described from the game tables, read when the card opens |
| Collection tab | `CollectionPicture` | `common/item-list/` | picture of an entry, on its tile and in its card; the runes of a runeword side by side |
| Collection tab | `NotOwnedMark` | `collection/` | crossed circle of an entry no longer owned, on its tile and in the legend |
| Collection tab | `CollectionRestoreDialog` | `collection/` | window "Restore a backup…", on PopWindow. It lists the backups of the collection, newest first. It restores one of them after a confirmation |
| Badges and marks | `FolderBadge` and `FolderIcon` | `common/owner/` | badge of an archive folder, folder pictogram |
| Badges and marks | `BinIcon` | `common/` | drawn bin of a button that deletes something. Used by FavouriteLists and BackupRestore |
| Badges and marks | `ExternalIcon` | `common/` | arrow after the text of a link that opens another site. Used by AboutDialog and UpdateBanner |
| Badges and marks | `HomonymBadge` | `common/owner/` | character in several folders |
| Badges and marks | `DuplicateMark` | `common/item-list/` | mark of a duplicated identifier |
| Badges and marks | `CarryConflicts` | `common/item-move/` | carry-limit warnings, CharacterDetail and OwnerPanel |
| Statistics and skills of the wearer tabs | `StatsPanel` | `character-sheet/statistics/` | statistics of a wearer (character or mercenary): base, with its items and with its skills. Each use shows one part: the main statistics or the resistances. The main part also shows the defense, the attack rating and the damage. With two weapons in hand, each weapon has its attack rating and its damage |
| Statistics and skills of the wearer tabs | `AdvancedStats` | `character-sheet/statistics/` | advanced statistics of a wearer, one text per line. They are the lines of the Advanced Stats screen of the game and those that the application adds. The lines that the skills change or add come next. The passive skills of a character whose effect no other value shows come last |
| Statistics and skills of the wearer tabs | `SourcedValue` | `character-sheet/statistics/` | value with its detail by source. The value is underlined when it has a detail. The pointer shows the detail (StatSources), a click pins it. Shared by StatsPanel, AdvancedStats, MercenaryCard and SelectedSkillCard |
| Statistics and skills of the wearer tabs | `StatSources` | `character-sheet/statistics/` | detail by source |
| Statistics and skills of the wearer tabs | `SkillsSummary` | `character-sheet/skills/` | side window of the Skills tab when no skill is chosen. It shows the points invested per tree and the skill bonuses of the items |
| Statistics and skills of the wearer tabs | `AuraChoice` | `character-sheet/statistics/` | choice of the auras that count in the values with the skills: each aura of the items and of the mercenary, on or off. Used by CharacterDetail |
| Statistics and skills of the wearer tabs | `TimedSkillChoice` | `character-sheet/statistics/` | choice of the skills with a duration that are active, such as Battle Orders. Used by CharacterDetail, on the Character and Mercenary tabs |
| Statistics and skills of the wearer tabs | `ChoiceList` | `character-sheet/statistics/` | list of checkboxes under the statistics, with the groups of radio buttons of the lines that exclude each other. Used by AuraChoice and TimedSkillChoice |
| Statistics and skills of the wearer tabs | `ChoiceLine` | `character-sheet/statistics/` | line of this list: a checkbox or a radio button, then its text. Used by ChoiceList |
| Statistics and skills of the wearer tabs | `SelectedSkills` | `character-sheet/statistics/` | Skills block: one card per selected skill, and the link back to the first skills. Used by CharacterDetail, on the Character and Mercenary tabs |
| Statistics and skills of the wearer tabs | `SelectedSkillCard` | `character-sheet/statistics/` | card of a selected skill: its level, its values, and what they count of the active skills. It opens SkillMenu |
| Statistics and skills of the wearer tabs | `SkillMenu` | `character-sheet/statistics/` | menu of the skills that can take the place of the one of a card, in groups |
| Statistics and skills of the wearer tabs | `SkillPicture` | `character-sheet/statistics/` | picture of a skill: its image, its pictogram or its name. Used by SelectedSkillCard and SkillMenu |
| Statistics and skills of the wearer tabs | `MercenaryAuras` | `character-sheet/` | Auras panel, in the side window of the Mercenary tab. It shows the auras that the items of the mercenary give. Each aura names its items |
| Skills and Quests tabs | `SkillTreesPanel` | `character-sheet/skills/` | Skills tab: the three trees with the name of each skill, the skills from items |
| Skills and Quests tabs | `SkillArrows` | `character-sheet/skills/` | arrows of a tree, from each prerequisite to its skill. It measures the grid to place them |
| Skills and Quests tabs | `SkillLevel` | `character-sheet/skills/` | level of a skill on the corner of its icon. The pointer on it shows its composition (`StatSources`). A click chooses the skill |
| Skills and Quests tabs | `SkillDetails` | `character-sheet/skills/` | side window: detail of a chosen skill, or of a chosen aura of the mercenary |
| Skills and Quests tabs | `QuestDetails` | `character-sheet/` | side window of the Quests tab: summary or chosen quest, then the legend of the view shown |
| Skills and Quests tabs | `QuestsPanel` | `character-sheet/` | Quests tab: the quests or the waypoints, one block per act |
| Skills and Quests tabs | `ExperienceBar` | `character-sheet/` | level and experience bar. Shared by MercenaryCard and CharacterDetail (bar under the tabs, on the Character tab) |
| Item move | `MoveSelectionBar` | `common/item-move/` | bar of the picked items |
| Item move | `ItemMoveDialog` | `common/item-move/` | "Move to…" window, on PopWindow |
| Item move | `MoveView` | `transfer/move/` | Move sub-tab: the two owners, the buffer between them, the favourites under them, the drops and their undo, the floating cards |
| Item move | `OwnerPanel` | `transfer/move/` | window of an owner: its choice, its title, its messages, its free room, its grids |
| Item move | `OwnerPicker` | `transfer/move/` | choice of the owner of a side: active characters, mules, shared stashes |
| Item move | `OwnerTitle` | `transfer/move/` | title strip of the owner shown |
| Item move | `StashTabs` | `transfer/move/` | tabs of a shared stash: the overview, then each normal tab with its free cells |
| Item move | `StashGrids` | `common/item-layout/` | grids of the normal tabs of a shared stash: all of them together (overview), or one alone |
| Item move | `RefusedDrop` | `transfer/move/` | message of the last drop that moved nothing, with its ✕ |
| Item move | `RefusedHere` | `common/item-layout/` | "refused here", next to the title of the grid, the doll or the tab |
| Item move | `BufferPanel` | `transfer/move/` | panel of the move buffer |
| Item move | `BufferToggle` | `common/item-list/` | buffer button of a row |
| Item move | `BufferMark` | `common/item-list/` | mark of an item in the buffer |
| Item move | `ItemTile` | `common/item-move/` | content of an item tile, shared by BufferPanel, ItemMoveDialog and FavouritesPanel |
| Transfer tab | `TransferView` | `transfer/` | Transfer tab: its strip (sub-tabs, help, bar of the picked items), then Move (MoveView), Favourites (FavouritesView) or Sort out (SpareView) |
| Favourite lists | `FavouritesView` | `transfer/favourites/` | Favourites sub-tab: its three windows. It keeps what they share: the chosen list, the filter on an item, the floating cards |
| Favourite lists | `FavouriteLists` | `transfer/favourites/` | window of the lists: choose, create, rename, delete. Filtered on an item, it names this item and offers to show every list |
| Favourite lists | `ListRename` | `transfer/favourites/` | renaming of a list, in its row |
| Favourite lists | `FavouriteEntries` | `transfer/favourites/` | window of the open list: its items, their ticks, "Put in the buffer" and its outcome. It removes an item found at once, with "Undo". It removes an item not found after a confirmation, without "Undo" |
| Favourite lists | `FavouriteTick` | `transfer/` | button that ticks an item of a list, stretched over its entry. Shared by FavouriteEntries and FavouritesPanel |
| Favourite lists | `FavouriteAddItems` | `transfer/favourites/` | window "Add items". It searches items and adds them to the open list |
| Favourite lists | `FavouritesPanel` | `transfer/move/` | collapsible favourites panel at the bottom of Transfer › Move: the items of a list, their ticks and "Put in the buffer" |
| Favourite lists | `FavouriteButtons` | `common/item-list/` | star of an item row, pure. It opens the menu of the lists |
| Favourite lists | `FavouriteListMenu` | `common/item-list/` | menu of the lists, pure. It holds the field of a new list. It opens under the star of a row or under "Add to a list…" of the pick bar. Under a star, it also leads to the Favourites sub-tab |
| Favourite lists | `ItemFavourites` | `common/item-list/` | FavouriteButtons wired to favourites.ts, on the rows of the sheets and of the Items tab |
| Favourite lists | `ItemSearchPicker` | `transfer/favourites/` | search of items to add to lists, with the engine of the Items tab. A click on a row or on its "Add" emits `pick`. A row marked ✓ by its parent does nothing |
| Favourite lists | `ItemFavouriteLists` | `common/item-card/` | block of the lists that hold an item, second block of its card. A click on a name opens that list in the Favourites sub-tab, among the lists of the item |
| Favourite lists | `FavouriteMark` | `common/item-list/` | gold ★ of an item in a list, next to BufferMark on rows and tiles |
| Spare copies | `SpareView` | `transfer/spare/` | Sort out sub-tab: the copies better than a worn one, the copies that you do not need, "Put all in the buffer", the two cards of the hovered row |
| Spare copies | `SpareRow` | `transfer/spare/` | row of the Sort out sub-tab: a copy, its comparison, its cells, its buffer button |
| Spare copies | `SpareValues` | `common/item-list/` | comparison of two copies: the values that differ, one line per copy, the better one last |
| Spare copies | `GrowingRows` | `common/item-list/` | rows of a long list: the first ones, then more as the user goes down. The three sub-tabs of Transfer and the views Mules and Lists of the overlay use it |
| Spare copies | `SpareOutcome` | `common/item-list/` | result of "Put all in the buffer", with its ✕ |
| Backups and Scans tabs | `BackupView` | `backups/` | Backups tab: one page of four windows. It reads the state and the history for them (backups.ts), and shows BackupSheet |
| Backups and Scans tabs | `BackupState` | `backups/` | State window: last and next backups, "Back up now" with its result, "Open the backup folder" |
| Backups and Scans tabs | `BackupRestore` | `backups/` | Restore window: the dated backups, then the characters of a backup as rows (CharacterRow) |
| Backups and Scans tabs | `BackupHistory` | `backups/` | History window: the runs, every cause of a failure under its row, HistoryPager in the foot |
| Backups and Scans tabs | `BackupSettings` | `backups/` | Settings window: the backup and git settings, "Save" in the foot |
| Backups and Scans tabs | `BackupSheet` | `backups/` | read-only sheet of a character of a backup (CharacterDetail), in a window over the tab, on PopWindow. It restores the character after a confirmation |
| Backups and Scans tabs | `ScansView` | `scans/` | Scans tab: one page of two windows. It reads the history and the owners for its parts (scans.ts) |
| Backups and Scans tabs | `ScanState` | `scans/` | head of the main window: last and next scans, "Scan now" |
| Backups and Scans tabs | `ScanHistory` | `scans/` | history of the scans in the main window: the box that hides the unchanged scans, the scans grouped by day, their detail with links to the sheets, HistoryPager in the foot |
| Backups and Scans tabs | `ScanSettings` | `scans/` | Settings window: the scan interval and the live scan, "Save" in the foot |
| Backups and Scans tabs | `HistoryPager` | `common/` | pagination of a history, in the foot of its window |
| Windows and banners | `PopWindow` | `common/` | the window that opens over the page: veil, frame, title strip, content that scrolls, foot with the buttons. It keeps the focus and gives it back when it closes. Every dialog is built on it |
| Windows and banners | `SettingsDialog` | `settings/` | ⚙ settings, in three tabs: General, Log and Data. It keeps the changes not saved. Its foot names them |
| Windows and banners | `LogPanel` | `settings/` | the Log tab of SettingsDialog: a sub-tab for the log of the application, and one for the log of the overlay |
| Windows and banners | `LogList` | `settings/` | the last events of one log, by day, with their filters and their counts. LogPanel shows one per sub-tab |
| Windows and banners | `DataPanel` | `settings/` | the Data tab of SettingsDialog: the export of the data of the application, the choice of a zip to import, and the place of the files. The backend inspects the zip before anything is written |
| Windows and banners | `ImportRule` | `settings/` | the framed rule of an import: what it replaces and what it keeps. DataPanel and DataImportDialog show it |
| Windows and banners | `DataImportDialog` | `settings/` | window "Import data", on PopWindow, inside the Settings window. It shows what the chosen zip holds and what it replaces. It imports the zip after an explicit confirmation |
| Windows and banners | `AboutDialog` | `shell/` | About, on PopWindow: the version and its state, the links to the guide, the licences and the repository |
| Windows and banners | `DialogHost` | `common/` | window of a question, on PopWindow. It shows the confirm / alert / prompt dialogs of dialogs.ts |
| Shared controls | `ViewLoading` | `common/` | "Loading…", in place of a view whose file loads |
| Shared controls | `ViewFailed` | `common/` | error in place of a view whose file could not be loaded. Its button reloads the page |
| Overlay | `OverlayApp` | `overlay/` | root of the page of the overlay: the view of its window, Escape, the language, the opacity |
| Overlay | `OverlayStage` | `overlay/` | the overlay in an ordinary browser, in one page: the band, then only what is open |
| Overlay | `OverlayBand` | `overlay/` | the band: the dot of the game, the arrow that opens or folds, the place of a count |
| Overlay | `OverlayPanel` | `overlay/` | the panel of the overlay: the field of the search, the tabs, the view of the open tab, the time of the data |
| Overlay | `OverlayTabs` | `overlay/` | the tab bar of the panel, and the keys that change the tab |
| Overlay | `OverlayMules` | `overlay/` | the view Mules. The user chooses its part: the free room, the spare copies or the copies better than a worn one |
| Overlay | `OverlayParts` | `overlay/` | the buttons of the parts of a view, then the part chosen. Used by OverlayMules and OverlayLists |
| Overlay | `OverlaySpare` | `overlay/` | the spare copies in the overlay, with "Put all in the buffer" |
| Overlay | `OverlayBetter` | `overlay/` | the stored copies better than a worn one, in the overlay |
| Overlay | `OverlaySpareList` | `overlay/` | frame of OverlaySpare and OverlayBetter: the sentence that says what the list is, the messages, then the list once it is read |
| Overlay | `OverlayRooms` | `overlay/` | the free room of the mules: the choice of a size, then the mules. The mule with the most room comes first |
| Overlay | `OverlayRoomRow` | `overlay/` | row of a mule: how many items of the size it takes, its free cells, its two grids |
| Overlay | `OverlayRoomGrid` | `overlay/` | small drawing of a grid: the taken cells, and the spots of the size in green |
| Overlay | `OverlayLists` | `overlay/` | the view Lists. The user chooses its part: the favourites or the buffer |
| Overlay | `OverlayFavourites` | `overlay/` | the favourite lists in the overlay. The user can remove an item from its list |
| Overlay | `OverlayBuffer` | `overlay/` | the move buffer in the overlay. The user can remove an item |
| Overlay | `OverlayListRow` | `overlay/` | row of an item of the view Lists, of a spare copy or of a copy better than a worn one, with the place of each copy. It has a ✕ in the view Lists. A click opens its card |
| Overlay | `OverlayNotice` | `overlay/` | message about an item of the buffer, with a ✕ |
| Overlay | `OverlaySearch` | `overlay/` | the search of the overlay: quick filters, rows, lines "do I own it?", recent searches, commands, messages. What the player owns comes first |
| Overlay | `OverlayResult` | `overlay/` | row of a result of the overlay. When it is the only row of an entry of the catalogue, it also says "do I own it?" |
| Overlay | `OverlayAnswer` | `overlay/` | line "do I own it?" of an entry of the catalogue with no row in the results, or with several rows |
| Overlay | `OverlayCopies` | `overlay/` | the answer to "do I own it?": the number of copies of an entry, then "already found" or "never found" for the Collection. An entry without a state shows nothing about the Collection. OverlayAnswer and OverlayResult both use it |
| Overlay | `OverlayCopyCount` | `overlay/` | the number of copies at the end of a line. On a row with several copies, it is a button. A click on it does the same as a click on the row. It opens or closes the list of these copies |
| Overlay | `OverlayCopiesList` | `overlay/` | the list of the copies of a row, in its own window. It opens the card of its first copy once it has read the copies. A click on a copy opens its card. The arrows and Enter of the panel act on its highlighted copy |
| Overlay | `OverlayEntry` | `overlay/` | picture, name and base of an entry of the catalogue, in the line of OverlayAnswer |
| Overlay | `OverlaySettings` | `overlay/` | the settings of the overlay: its opacity, its place, its shortcut, its start with the game |
| Overlay | `OverlayShortcut` | `overlay/` | the shortcut in the settings of the overlay, captured from the keys pressed |
| Overlay | `OverlayCard` | `overlay/` | the card of an item in the overlay: its description (`ItemTooltip`), its buttons, its tabs, then its rolls or the pieces of its set. `CardTools` draws its pin and its ✕. It shows OverlayPair in place of all this while two copies are compared |
| Overlay | `OverlayPair` | `overlay/` | the two cards of a row of the spare copies, side by side in one window (`ComparedCards`), with one pin and one ✕ |
| Overlay | `OverlayReferenceCard` | `overlay/` | the card of a unique or of a set item without a copy to show, described from the game tables (`ReferenceItemText`). `CardTools` draws its pin and its ✕ |
| Overlay | `OverlayCardActions` | `overlay/` | the buttons of the card: the buffer and the menu of the favourite lists, with their refusals |
| Overlay | `OverlayCardSet` | `overlay/` | the tab "Set" of the card: the pieces of the set of the item and their owners |
| Overlay | `OverlayPlace` | `overlay/` | owner and place of a copy, in the head of the card, in the list of the copies and in the views Lists and Mules |
| Overlay | `OverlaySurface` | `overlay/` | frame, head and content of the panel, of the settings, of the card and of the list of the copies |
| Overlay | `OverlayTexture` | `overlay/` | texture of a surface, on the layer that takes the opacity |
| Overlay | `OverlayButton` | `overlay/` | icon button of the head of a surface |
| Shared controls | `ViewSelector` | `common/` | choice among a few views, as joined buttons with their counts. It serves the choice of the saves in the Items tab, the filter of the collection wall, the period of the pace of the finds, the weapon set, and the quests or the waypoints of a character |
| Shared controls | `BackButton` | `common/` | button that goes back to what was shown before: an arrow, then its text. Used by FavouriteLists, BackupRestore, QuestDetails and SkillDetails |
| Shared controls | `ButtonIcon` | `common/` | icon of an action, before the text of a button: one drawing per name. Used by BackButton, MoveSelectionBar, CollectionWall, CollectionSelector, CollectionRestoreDialog, FavouritesPanel, FavouriteEntries, FavouriteLists, FavouriteListMenu, SpareView, ItemSearchPicker, BufferPanel, FolderSidebar, CharacterDetail, ExportMenu, ItemsView, BackupState, BackupSettings, BackupSheet, ScanState, LogList, DataPanel and ViewFailed |
| Shared controls | `SelectAllButton` | `common/` | button "Select all" or "Unselect all", with its box. Used by CharactersView, FavouriteEntries, FavouritesPanel and MoveSelectionBar |
| Shared controls | `LegendRow` | `common/` | row of samples that starts with the word "Legend". Shared by CollectionWall, LayoutLegend and SheetCharacter |
| Shared controls | `SlottedText` | `common/` | a text of the dictionaries with elements inside it, such as a link. Used by SettingsDialog, LogList, DataPanel, ImportRule and FavouriteLists |
| Windows and banners | `HardcoreBanner` | `common/owner/` | banner of a hardcore character. Shared by CharacterCard and CharacterDetail |
| Windows and banners | `GameModePicker` | `shell/` | choice of the game mode, in the header of App |
| Windows and banners | `UpdateBanner` | `shell/` | turquoise new version banner, under the red and yellow banners of App. It starts the check of the version |

## Scan cycle

```mermaid
flowchart LR
  trigger["trigger: STARTUP, SCHEDULED, MANUAL, CHANGE, LIVE"] --> recorded["RecordedScans"]
  recorded --> library["SaveLibrary: scan_saves"]
  library --> read["cached_read: ParseCache or read_d2s / read_d2i"]
  read --> describe["mode shown: character_scan / stash_scan: describe with the tables of the kind of each save"]
  read --> identities["every mode: item_identities: identity of each complete item"]
  read --> others["modes not shown: mode_entries: catalogue keys and Chronicles"]
  describe --> snapshot["immutable Snapshot"]
  identities --> snapshot
  others --> snapshot
  snapshot --> history["ScanHistory::record: history/scans.json"]
  history --> after["step after the scans: refresh of the favourite lists, then finds of the collection and of the dated collection of every mode"]
  snapshot --> front["front end: polls /api/status, reloads on a new revision"]
```

1. **Walk.** `scan::snapshot::scan_saves` walks the saves folder through the `SaveStore` port.
   - It reads the root, then its direct subfolders that are archive folders.
   - It sorts these subfolders by lower-case name, in code-point order. The sort reads [a ligature as its two letters](../functional/business-rules.md#ligatures-in-the-sorted-names).
   - An archive folder (`save_files::is_archive_folder`) is a folder, not hidden, not named like a save file (`d2r_core::save_files::may_be_archive_folder`).
   - Only the `.d2s` and `.d2i` are read.
2. **Read through the cache** ([`EF-SCAN-06`](../functional/functional-specification.md#ef-scan-06)). Each save goes through `scan::cached_read`.
   - The in-memory `ParseCache` gives back the parsed file as long as its date and size are unchanged. A file moved between two scans is found again by its name, date and size.
   - Otherwise the bytes are read and parsed by `d2r_save::character::read_d2s` or `d2r_save::stash::read_d2i`.
   - Each re-read save gives a log line: INFO, DEBUG during a cold scan, WARN if unreadable.
   - Each scan ends with a summary: files re-read, taken from the cache.
3. **Describe.** `character_scan` and `stash_scan` describe each item with `d2r_core::describe`, in the **item language**. Locations, tabs and class names are in the **interface language**.
   - **Tables of each kind.** Each save is described with the tables of its kind of game (`ItemDescriber::game(kind)`). A character takes the kind of its game version (`GameKind::describing`). A shared stash takes the kind of its file name. The kind comes from the save itself, so the parse cache and the fingerprint do not depend on it ([rules-implementation.md](rules-implementation.md#tables-of-each-kind-of-game)).
   - **Hidden items.** While the [`showMiscItems`](configuration.md#showmiscitems) setting is false (`ScanSettings.misc_items` `MiscItems::Hidden`):
     - the miscellaneous items (`scan::is_hidden`) are removed from the lists, the search index and the counts;
     - the hidden items of a character (inventory, personal stash, cube, equipment) and of the normal tabs of a shared stash stay as records, for the layouts only. They go into `CharacterDetail.hiddenItems` / `StashDetail.hiddenItems` (`Snapshot.hidden_items`, by owner);
     - the cells that the hidden items of the grids and tabs take are kept in `hiddenCells` (`Snapshot.hidden_cells`).

     With the setting true, nothing is hidden.
   - **Ignored items.** The scan ignores an item when the tables of the kind of its save do not know its base (`scan::is_ignored`). This is the case of the Crafted Sunder Charm in a save of the Expansion. It is also the case of an item that holds such an item in a socket (`known_items::knows` checks the socketed items too). The scan describes the item with the tables of Reign of the Warlock (`scan::describer_of`). Then it leaves the item out of the lists, the counts and `hiddenItems`. Its cells go to `hiddenCells`. The read of its save logs it (`Analysis::ignored_items` of `scan::cached_read`, [rules-implementation.md](rules-implementation.md#item-of-a-base-unknown-to-its-kind-of-game)).
   - A stack of the materials tab takes its size as quantity.
   - **Item keys** (TASK-49). Before describing the items, the walk reads every save (through the cache) and builds `scan::item_keys::ItemKeys` from every top-level item of every readable save:
     - the game identifiers held by several items;
     - those held twice by one save;
     - the map from each `ItemKey` to its `ItemId`.

     `ItemKeys::key` names each record (`ItemRecord.id`, `compact`, `duplicateId`). The facade resolves an `ItemKey` received by the move and the buffer through `ItemKeys::item`.
   - **Homonyms** ([`RG-ARC-06`](../functional/functional-specification.md#rg-arc-06)). Once every character of the saves is known, `SaveLibrary` marks the homonyms (`scan::homonyms::mark_homonyms`) before publishing the snapshot.
   - **Modes not shown.** Only the saves of the mode shown, and the characters whose mode is unknown, are described. The saves of each other mode are already read. Without describing their items, they give a `scan::mode_entries::ModeEntries` for the collection of that mode:
     - the keys of the collection catalogue their items hold (`Catalogue::key_of_saved`), with how many of each;
     - the Chronicles of their shared stashes;
     - whether every save of the mode was read;
     - the identities of their items (`ItemIdentities`, below).

     Details: [rules-implementation.md](rules-implementation.md#the-modes-not-shown).
   - **Identities of the items** (TASK-86). Each save of every mode gives the identities of its complete items, for the dated collection of its mode. `scan::item_identities::ItemIdentities` holds them:
     - `all`: the identity of every complete item, socketed items included at every depth. Hidden and ignored items are included. A compact item, such as a rune, has none;
     - `held`: each entry of the collection catalogue held by a complete listed item, with the identity of that item (`SeenItem`).

     The scan takes them from the saves as read, without describing the items. `add_character` and `add_stash` walk the items in the order of `character_items` and `stash_items`. The content hash is computed only for an item of identifier 0. The mode shown keeps them in `Snapshot.identities`, each other mode in its `ModeEntries.identities`. `Snapshot::identities_of(mode)` gives those of any mode. The items of the move buffer stay in their saves until they are dropped: the scan sees them like any item.
4. **Snapshot.** The scan produces an immutable `Snapshot`, shared behind an `Arc` by `SaveLibrary`.
   - It holds:
     - the item keys, folders, characters, stashes, indexed items, signatures of the saves;
     - the Chronicle of each shared stash of the mode shown that has one (`chronicles`), read from the parse cache, for the collection;
     - for each mode not shown, its `ModeEntries` (`other_modes`), for the collection of that mode;
     - the identities of the items of the mode shown (`identities`), for its dated collection;
     - by owner, the hidden items and cells;
     - by character, the carry conflicts, the statistics, the quests, the skill trees and the auras to choose from;
     - by character, the character as read (`read_characters`), to compute its values for another choice of auras. It is the `Arc` of the parse cache. So the snapshot only adds a pointer.
   - Its fingerprint is used as `revision`. It is computed from the folder, the languages, `MiscItems` and each save.
   - `SaveLibrary` has two locks. It always takes `scanning` first, and never takes `scanning` while it holds `published`:

     | Lock | Kind | Held |
     |---|---|---|
     | `scanning` | `Mutex` over the parse cache | for the whole scan: one scan at a time |
     | `published` | `RwLock` over the snapshot and the last trigger | only to read or swap the `Arc` |

   - A read whose snapshot is still valid gets it at once, even while a scan runs.
   - A read without a valid snapshot waits for the scan in progress and shares it (concurrent accesses share a single scan).
   - `invalidate` waits for the scan in progress, so a scan started before an archiving cannot publish a stale snapshot over the invalidation.
5. **Triggers** ([`EF-SCAN-04`](../functional/functional-specification.md#ef-scan-04), [`EF-SCAN-05`](../functional/functional-specification.md#ef-scan-05), [`RG-LANG-01`](../functional/functional-specification.md#rg-lang-01)):

   | Trigger | When |
   |---|---|
   | `STARTUP` | at start |
   | `SCHEDULED` | every `scanIntervalMinutes` (10 by default, 0 = disabled); the next run one interval after the end of the previous one |
   | `MANUAL` | `POST /api/rescan`, icon menu |
   | `CHANGE` | see "Scan after a change" below |
   | `LIVE` | game running: every [`liveScanSeconds`](configuration.md#livescanseconds) s, `SaveLibrary::refresh_if_changed` compares the quick fingerprint, without parsing, and only scans if it changed |

   - **Scan after a change** (`CHANGE`):

     | Cause | When the scan runs |
     |---|---|
     | the saves folder, a language, [`showMiscItems`](configuration.md#showmiscitems) or the game mode changed: the snapshot no longer matches its `ScanSettings` | at the next access |
     | an archiving, a change of the archive folders, an item move or a restore called `invalidate` | at the next access |
     | the setting of the dated collections changed, or data were imported | at once |

   - **Quick fingerprint** (`scan::snapshot::quick_fingerprint`): the fingerprint a scan would give the saves folder, computed without opening any save.
     - It lists the root and its archive folders, as the walk of step 1 does.
     - Each `.d2s` and `.d2i` adds its path, its date of last change and its size, read from the metadata of the file.
     - A save added, modified, moved or deleted therefore changes it.
     - `refresh_if_changed` compares it with the fingerprint of the published snapshot:

       | Fingerprints | Result |
       |---|---|
       | equal | nothing is scanned |
       | different | a scan runs. Its read through the cache (step 2) only re-reads the saves whose date or size changed |
   - `ScanScheduler` decides when. `d2r-server` `timer` runs each job on a blocking thread.
   - The game is detected by `GameProcess` (port `GameProbe`, adapter `ProcessProbe` on `sysinfo`). Its answer is reused for 3 s.
6. **Recording.** `SaveLibrary` returns each scan (`ScanRun`: trigger, start, snapshot, statistics) to its caller.
   - The use case `RecordedScans` (`scan/recorded_scans.rs`) composes the library and `ScanHistory`.
   - It holds its `recording` lock from the start of a scan to the end of its recording.
   - The recording is `ScanHistory::record`. It compares the signatures with the previous scan and writes `history/scans.json` (see [storage.md](storage.md)).
   - This keeps the order of the scans. A scan is in the history when the call that took it returns, hence before the HTTP answer.
   - A fresh snapshot is served without any lock. The locks are taken in the order `recording`, `scanning`, `published`.
   - A history that cannot be written is logged and does not fail the scan.
   - Every path that scans goes through it: the facade (`snapshot`, `rescan`) and the scheduler (`LibraryScans`).
   - **Step after the scans** (`after_each_scan`). `recorded_scans` of `facade.rs` sets this step. Once a scan is recorded, still under `recording`, `RecordedScans` runs, one after the other:
     1. the refresh of the favourite lists (TASK-26). `refresh_favourite_lists` calls `FavouritesService::refresh` with `favourite_items::refreshed`. The snapshot and `lastSeen` of each entry are taken from its first copy. Only the changed lists are written. A failure is logged;
     2. the finds of the collection of every mode (TASK-25, TASK-84). `record_collections` calls `CollectionService::record_scan`. The service comes from the `SharedCollections` the facade creates. `record_scan` reads the mode shown from the described items, each other mode from its `ModeEntries`. A mode whose saves the scan found (`Snapshot.game_modes`) and that has no collection gets its global collection by take-over. Only a changed collection is written. Nothing is written for an unreadable collection, nor for a mode without saves nor collection. A failure is logged and written again at the next scan (see [rules-implementation.md](rules-implementation.md#finds-after-a-scan)).

        Right after the global collection of a mode, `record_dated` records its dated collection (Backlog task TASK-86). When the [`datedCollections`](configuration.md#datedcollections) setting is off, it pauses the dated collection in progress instead. When the setting is on again, it resumes a paused one. A change of the setting from the interface scans at once (`ScanTrigger::Change`). A collection that becomes complete is kept as a trophy (see [rules-implementation.md](rules-implementation.md#finds-of-a-dated-collection-after-a-scan)).

     Neither part returns an error, so neither stops the other.
   - The library knows neither the history, nor the favourites, nor the collections.
   - The step takes the `writing` lock of the lists. The favourites commands take it only after they got their snapshot, so the two never wait for each other in reverse order.
7. **Front end** ([`EF-SCAN-07`](../functional/functional-specification.md#ef-scan-07), [`ENF-03`](../functional/functional-specification.md#enf-03)). It polls `/api/status` every 10 s, or every 2 s if `gameRunning`, and reloads the views when `revision` changes.

## Backup of the saves

1. **Scheduling.** `BackupScheduler` decides:

   | Trigger | When |
   |---|---|
   | `STARTUP` | at start, if [`backupOnStartup`](configuration.md#backuponstartup) |
   | `GAME_START`, `GAME` (every N minutes), `GAME_STOP` | while the game interval is > 0: the game is checked every 15 s after the end of the previous check |
   | daily | at [`backupDailyTime`](configuration.md#backupdailytime) (local time); the next date computed after each run, and rescheduled on each `PUT /api/backup` |
   | `MANUAL` | button, icon menu: runs even when disabled, but needs a folder |

   Nothing automatic runs while the backup is not active (enabled and a folder set).
2. **Backup.** `BackupService` runs one backup at a time.
   1. `backup::mode_files::files_by_mode` lists the saves folder and its archive folders through the `SaveStore` port. It gives the files of each game mode:
      - the files of each readable character. `d2r_save::read_d2s_without_items` reads its mode and stops before the items;
      - the shared stashes of the root. Their mode comes from their name.

      It leaves out:
      - hidden folders;
      - Classic characters;
      - characters of an unknown game version;
      - saves that cannot be read: the file does not open, its date cannot be read, or its content cannot be read;
      - every other file.

      A save that cannot be read is a failure of the backup. A folder that cannot be listed is one too.
   2. For each mode that has files, `BackupTarget::copy_files` (`FsBackupTarget`) compares the size and date of each file with its copy in `<backupDir>/YYYYMMDD-<suffix>` (one-second tolerance).
   3. It copies what is missing or has changed: `.d2rtmp` then rename, date kept. The temporary file is deleted after a failure.
   4. `backup::older_copies::remove_older_copies` removes from the dated folder of the day the older copy of each character copied. It is not called when a save could not be opened, when the date of a save could not be read, or when a folder could not be listed. It skips the names of `SelectedFiles.undecoded`, the characters whose content cannot be read (see [business-rules.md](../functional/business-rules.md#one-copy-of-a-character-per-backup-of-the-day)).
   5. For each game mode, `backup::collection_copies::copy_collection` writes its started collection, as the application holds it, into `collection.json` of the dated folder of the mode through the port `CollectionCopyStore` (`JsonCollectionStore`), unless that backup already holds the collection. `copy_dated_collections` then writes its dated collection and its trophies, when there are some, into `collection-dated.json` and `collection-trophies.json`. An empty collection, dated or not, is left out when the mode has no character. The `BackupRun` always holds the dated folder of a mode with files. It holds the dated folder of a mode without files when `CollectionCopy::fills_folder` is true for one of these three files. That is the case of a file copied, already up to date, or whose copy failed (see [business-rules.md](../functional/business-rules.md#backups-of-a-collection)).
   6. When the backup ended without error, or when its only failures are saves whose content cannot be read, `backup::kept_copies::remove_old_copies` deletes the dated folders beyond the number of backups kept in each group. It goes through `BackupTarget::delete_folder`, and never deletes a folder just written (see [business-rules.md](../functional/business-rules.md#backups-kept)).
   7. It returns a `BackupRun`.

   **Recording.** The use case `RecordedBackups` (`backup/recorded_backups.rs`) wraps a `Backups`.
   - It records each run in `BackupHistory` (500 kept) before its call returns, under its `recording` lock.
   - A refused backup is not recorded. A history that cannot be written is logged and does not fail the backup.
   - The scheduler and the commands both run through it.
   - A backup stays "running" (`RecordedBackups::is_running`) until it is recorded. So a backup seen finished by `GET /api/backup` is already its `lastRun`.
3. **Git.** With the git option, `BackupService` then calls `GitSync` (port `CommitSaves`). It runs git through the `GitClient` port.
   - `ProcessGit` runs `<git> -c safe.directory=* -c core.autocrlf=false -C <folder> …`:
     - no terminal;
     - input closed;
     - process detached from the console: it does not receive the console's stop events;
     - 8,000 bytes of output kept.
   - git runs in a Windows Job Object of its own: a group of processes that Windows ends together. The crate `process-wrap` creates it (`spawn_in_job`):
     1. git is created suspended, put in the job, then resumed, so that every process it starts belongs to the job from its start;
     2. a process started by one of them stays in the job, even when its parent has ended since (a background command of a shell script of Git for Windows);
     3. the backend itself and the other processes of the machine are never in the job.
   - On a timeout, `stop` ends every process of the job at once (`TerminateJobObject`), waits for their end, and the call answers `NoAnswer`.
   - When git ends in time, nothing is stopped:
     - the call waits for the end of git alone, not for the end of its job;
     - an output kept open by a process that git started is abandoned after 5 s;
     - the job is then closed without stopping what is left in it.
   - The repository shown in the tab (`GET /api/backup`) is detected by `GitSync` and cached for 30 s per folder.
   - Rules: [business-rules.md](../functional/business-rules.md).
4. **Settings.** They live in `AppSettings` (`settings.rs`). They are kept in a `VersionedSettings { settings, version, saves_dir_imposed }`, under one lock:
   - `versioned` reads the three fields together;
   - `version` is the version number of the settings;
   - `saves_dir_imposed` says that the saves folder was given at the start;
   - `check_version` refuses a change sent on another number than the current one (`SettingsError::SettingsChanged`);
   - each change of a value adds 1 to the number (see [api.md](api.md#version-of-the-settings));
   - `Backup::active`, `git_active`;
   - `daily_time`: an `Option<TimeOfDay>` parsed once, when the settings are built, loaded and updated. `daily_time_text` writes it back as `HH:MM`;
   - `update_backup`, with its refusals.

## HTTP

- **Listening.** `d2r-server` `server` listens with axum on `d2r.address:d2r.port`.
- **API.** The API router of `d2r-http` runs on blocking threads. Routes: [api.md](api.md).
- **Front end.** The other paths serve the compiled front end (`tower-http` `ServeDir`) when `d2r.web-dir` is set.
- **Caching.** A file served (200, or 304 on a revalidation) carries a `Cache-Control`:

  | Files | `Cache-Control` |
  |---|---|
  | the files of `/assets/` (named by Vite after a hash of their content) | `public, max-age=31536000, immutable` |
  | all the others (`/`, `index.html`, `favicon.svg`…) | `no-cache` |

  So the browser revalidates the entry page at each opening. It sends back the `ETag` of its copy. `ServeDir` computes this `ETag` from the size and the date of the file. The answer is a 304 when the file did not change. After a new build, the server sends the new page, even when its file has an older date. The browser never shows a new version with the assets of an old one. Otherwise an update would show a blank page until a Ctrl+F5.

  A path that names no file of the front end goes to the API router. Its answer is the one of an unknown route: a 404 [`ROUTE_NOT_FOUND`](api.md#route-not-found). That answer and every other answer of the API carry no `Cache-Control`.
- **Facade.** The router only depends on the `Application` facade (plus the command traits). Two types implement it:
  - `d2r_app::facade::AppFacade`, built by `d2r-server` `services` over the real outbound adapters;
  - a hand-written fake, `FakeApp`, in the router tests.
