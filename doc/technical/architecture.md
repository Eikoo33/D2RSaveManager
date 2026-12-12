# Architecture

[← Index](../../llm.md)

How the code is organised, what each crate and module is responsible for, and the scan and backup cycles. The refactorings identified but not started are listed in the [refactoring backlog](refactoring-backlog.md).

## Hexagonal architecture

The Rust backend (`backend/`, Cargo workspace) separates three zones; dependencies always point inwards:
- **the domain** (`d2r-save`, `d2r-core`): computations, no input / output;
- **the application** (`d2r-app`): the use cases, and the **ports** (traits) through which they reach the outside world;
- **the adapters**: inbound (`d2r-http`, the timers and the notification-area icon of `d2r-server`) and outbound (`d2r-infra`), assembled in `d2r-server` by constructor injection. The inbound ports they call (`Application` and its command traits for HTTP, `Jobs` for the timers, `TrayFacade` for the icon: one trait per inbound adapter) are defined by the application, in `d2r_app::inbound`, and implemented by its facade, `d2r_app::facade::AppFacade`, which composes the use cases; the assembly only chooses the outbound adapters and builds the facade.

The domain knows neither HTTP, nor the files, nor the system.

```
                       inbound adapters (requests from outside)
        ┌───────────────────────┬──────────────────────┬───────────────────────┐
        │ d2r-http (axum)       │ d2r-server: timers   │ d2r-server: icon of   │
        │ /api routes, JSON,    │ scan, live scan,     │ the notification area │
        │ { code, message, … }  │ backups              │ (open, rescan, back   │
        │ errors                │                      │ up, quit)             │
        └───────────┬───────────┴──────────┬───────────┴───────────┬───────────┘
                    ▼                      ▼                       ▼
        ┌──────────────────────────────────────────────────────────────────────┐
        │ d2r-app: use cases (scan, list, search, archive, back up, configure, │
        │ histories) + ports (traits) + API DTOs + typed errors                │
        └───────────┬──────────────────────────────────────────────┬───────────┘
                    ▼                                              ▼
        ┌──────────────────────────┐            ┌──────────────────────────────┐
        │ d2r-core: pure domain    │            │ d2r-infra: outbound adapters │
        │ game tables, item        │            │ (implement the ports): files,│
        │ description, search,     │            │ settings and histories JSON, │
        │ labels, name rules       │            │ git process, D2R process,    │
        └───────────┬──────────────┘            │ clock, log file              │
                    ▼                           └──────────────────────────────┘
        ┌──────────────────────────┐
        │ d2r-save: format of the  │     d2r-server assembles everything: configuration,
        │ .d2s / .d2i saves        │     single instance, clean stop, --quit / --open,
        │ (reading; writing        │     two executables (d2r-server.exe, d2r-save-manager.exe)
        │ designed, not written)   │
        └──────────────────────────┘     tooling: d2r-replay (golden files), xtask (gates, measure, compare)
```

### Crates

| Crate | Zone | Role | Depends on (workspace) | Main external crates |
|---|---|---|---|---|
| `d2r-save` | domain | save format without input / output (bytes in, model out): `BitReader`, Huffman, coding tables, reading of the `.d2s` v97 to v105 and of the `.d2i` (materials tab included), each item read keeping the range of bytes it occupies in its file (`Item.byte_range`, its socketed items included) and, for a complete item, its 32-bit identifier (`Item.identifier`), and each item list where it lies (`ItemListSpan`: count and items; `Character.item_list`, `merc_item_list`, and for each `StashTab` its version, its range and its list), the type and the experience of the mercenary (`Character.mercenary_type`, `mercenary_experience`) and the base strength and dexterity (`Character.strength`, `dexterity`) for the equipment checks of the item move, and the graft of the bytes of an item into a `.d2s` (`graft`) or a tab of a `.d2i` (`stash_graft`); writing of a whole file designed, not implemented | — | `serde`, `thiserror` |
| `d2r-core` | domain | embedded game tables, en / fr strings, item description (`DescribedItem`), search (normalisation, query syntax, matching), scan labels, name rules (mules, Windows folder names), placement rules of the item move (free space, equipment) | `d2r-save` | `thiserror`, `serde`, `serde_json`, `unicode-normalization` |
| `d2r-app` | application | use cases (scan and `SaveLibrary`, reads and search index, inventory export, archive, backup and git, settings, histories) and their ports (`SaveStore`, `SaveWriter`, `SaveRewriter`, `SettingsStore`, `HistoryStore`, `Clock`, `GameProbe`, `GitClient`, `BackupTarget`, `CommitSaves`, `TableWriter`); API DTOs (`models`); typed errors and their en / fr texts; `testing` module (hand-written fakes and `log_capture`, `testing` feature) for the tests | `d2r-core`, `d2r-save` | `regex`, `thiserror`, `serde`, `tracing` |
| `d2r-infra` | outbound adapters | file system (`FsSaveStore`, `FsBackupTarget`: temporary file then rename), `settings.json` and histories in JSON, git process, D2R process detection, system clock, rolling log file, writers of the inventory export (zip of CSV files, `.xlsx`) | `d2r-app` | `jiff`, `serde`, `serde_json`, `sysinfo`, `zip`, `rust_xlsxwriter` |
| `d2r-http` | inbound adapter | axum router of `/api/*`: parameters, strict JSON bodies, views, HTTP status of each error code, `{ code, message, timestamp }` errors, those of the HTTP layer included (unknown route, method not allowed, refused body, missing parameter); OpenAPI validator (test-only feature) | `d2r-app`, `d2r-core` | `axum`, `serde`, `serde_json`, `regex`, `serde-saphyr` |
| `d2r-server` | assembly, inbound adapters | configuration, choice of the real outbound adapters and construction of the application facade (`services`), timers of the schedulers, HTTP server and front-end files, single instance, clean stop, `--quit` (named pipe) and `--open`, notification-area icon, logs; the two executables | `d2r-app`, `d2r-core`, `d2r-http`, `d2r-infra` | `tokio`, `axum`, `tower-http`, `tracing-subscriber`, `tray-icon`, `winit` |
| `d2r-replay` | tooling | test bench of the API golden files: replay against a router, normalisations, update mode (`Replay::update`, `D2R_GOLDEN_UPDATE=1`) that rewrites them; also used by `cargo xtask compare` | `d2r-http` | `axum`, `tower` |
| `xtask` | tooling | development tasks: `verify` (gates), `mutants` / `mutants-check` (CI shards), `measure`, `compare` | `d2r-replay` | `clap`, `serde_json` |

### Architecture rules

- **No logic in the inbound adapters.** A route, a timer or a menu item of the icon calls a use case of `d2r-app` through its inbound port (`d2r_app::inbound`); any other inbound adapter would call the same use cases. The assembly holds no logic either: sequencing the use cases (a scan, then its history) is the work of the facade of `d2r-app`, tested there with the fakes of the ports.
- **The API DTOs live in `d2r-app`** (`models`); `d2r-http` only adds the views specific to HTTP (status, whose counts and revision are built by `read_queries::snapshot_status`, settings, backup, histories, and the character and stash views whose error becomes a text in the interface language) and the HTTP status of the errors; every body is a typed `Serialize` struct, no hand-built `serde_json::Value`.
- **The language is a parameter, not a global state**: each use case receives the languages (`Languages { ui, items }`) as an argument.
- **The texts written for the user live in one file per language** (`d2r-core/translations/<language>.json`, embedded with `include_str!`): a flat JSON object from a dotted camelCase key (`location.stashTab`) to a whole sentence whose named parameters are written `{number}`, keys sorted. The code looks a text up with `d2r_core::translations::text(language, key)` or `text_with(language, key, &[("number", &n)])` (single-pass substitution: a value is never read again for parameters), the key written as a literal. There is no fallback: a missing key or parameter value panics, a bug caught by the tests (every language has the keys and the parameters of English, every key is used by `crates/*/src`) and the 100% coverage. Adding a language: a `Language` variant listed in `Language::ALL`, its file registered in `translations::file`. Not in these files: the game's own texts (`string_table` and the tables), the logs and the startup errors of `config.rs` (English, in the code). Every text of the backend is there (increment 12 of step 9): `scan_labels`, the categories, qualities and monster name of `describe`, the notification-area menu (`tray`), the root folder label (`snapshot`), the backup triggers and errors (`backup`), the git messages and the default commit message (`git_sync`, `settings::default_git_message`), the typed errors and the save reading errors (`error_messages`). Composed messages put the English spacing (`{file}: {reason}`) in `en.json` and the French one (`{file} : {reason}`) in `fr.json`; texts without words stay in the code (`{path}: {reason}` of a store failure, `HC` / `SC`, `?`).
- **The snapshot is immutable** and replaced as a whole (`Arc<Snapshot>` held by `SaveLibrary`): reads never block a scan, and concurrent accesses share a single scan.
- **Errors are typed** in the domain and the application (`enum`s carrying their data). Their own `Display` is an English text for the logs, which does not repeat the cause given by `source()`: a log writes an error through `d2r_app::error_chain::ErrorChain`, which follows the chain of sources. `d2r-app` gives each one its error code and its text in the interface language (`error_messages`, `ToErrorReport`), so that every inbound adapter reports it the same way; the inbound adapters only choose the transport form: the HTTP status and `{ code, message, timestamp }` for HTTP. The only errors an inbound adapter defines are those of its own transport (for HTTP, a wrongly typed query parameter: `d2r-http` `params`); no error of `d2r-app` or `d2r-core` names an HTTP parameter.
- **Input / output stays behind the ports.** The tests of the domain and of the use cases use only hand-written fakes of the ports (no mocking library).
- **Asynchronous code (tokio) is only for the adapters** (HTTP, timers, processes); the domain and the use cases stay synchronous, the server runs them on blocking threads.
- **The save format is a separate library** (`d2r-save`): it knows neither the application, nor the item description, nor the disk; it receives bytes, and reading or moving files stays in `d2r-infra`.
- **No `unsafe`** (`unsafe_code = forbid` for the whole workspace): system access goes through crates (`sysinfo`, `tray-icon`, `winit`, `tokio`) or the standard library.

## Tree

```
backend/
  Cargo.toml                workspace: version, edition 2024, licence, unsafe_code = forbid, profile `mutants`
  rust-toolchain.toml       stable toolchain; rust-toolchain-coverage.toml: pinned nightly for the coverage only
  deny.toml, about.toml, about.hbs   allowed licences (cargo deny), licence notice of the installer (cargo about)
  quality/                  ledgers of the gates (coverage-ledger.txt, mutants-survivors.txt), see testing.md
  .cargo/mutants.toml       mutation scope of cargo-mutants
  testdata/                 reference saves, golden files (golden/README.md: format, update mode) and copy of the OpenAPI contract read by the tests
  crates/
    d2r-save/     save format, without I/O (bytes in, model out): bit_reader, huffman, codec_tables (stat widths,
                  item families per version 97 / 99 / 105; `ItemTypes`, the tree of item types, `stat_id` and `STAT_COUNT`, also used by `d2r-core`), txt_table, item, character (read_d2s, v97 to v105),
                  stash (read_d2i, materials tab included), item_position (place_item: the position of an item rewritten in its bytes, bits 35 to 52, for the item move; read_one_item),
                  graft (item move: remove_item, insert_item, move_item graft the bytes of an item into an item list of a `.d2s`, then rewrite the count, the size and the checksum, d2s_checksum),
                  stash_graft (the same for a normal tab of a `.d2i`: count and 16-bit size of the tab rewritten, moves inside a tab or between two tabs),
                  error (ReadError); donnees/codec/ (embedded tables).
                  Writing is designed, not implemented; bit_writer only serves the tests
    d2r-core/     pure domain: codec_tables (description side; families and categories from the `ItemTypes` of `d2r-save`), string_table (en / fr strings), affixes, runewords,
                  uniques_and_sets, skills_and_classes (`class_name`: the name of a class in a language, read by the describer and by `d2r-app`), language, describe/ (text_format, name, stat, stats,
                  described_item: DescribedItem (with `RequiredClass`), item_describer, required_level: the complete required level of the game, `RG-OBJ-02`;
                  required_attributes: the required strength and dexterity of the game, `RG-OBJ-03`;
                  `affixes` reads the `levelreq` of the magic affixes and of `automagic.txt`), search (normalisation, query syntax, matching),
                  scan_labels (locations, serialized by their API key, and labels; `slot_name`, the name of an equipment slot), save_files (name rules, Windows folder names),
                  text (lengths counted in UTF-16, like Windows and the `maxlength` of the front end),
                  placement (free space of the item move: `Grid` and its sizes, inventory 10×4, personal stash and shared stash tab 10×10, cube 3×4; `check_cell` refuses an item outside the grid before an occupied cell; `first_free_cell` searches column by column, top to bottom; `place_all` places several items, all or nothing; occupancy: the grid and the taken rectangles of a location of a character (inventory, personal stash, cube: the items that `scan_labels::character_location` puts there, potions and items on the ground included, socketed items excluded) or of a normal tab of a shared stash (numbered among the normal tabs), `item_size` from `inv_width` / `inv_height` of the tables, `is_cube`: the item is a Horadric Cube (`box`); `has_cube`: a Horadric Cube in the inventory or the personal stash, the single rule of the `hasCube` field of the scan and of the `NO_CUBE` refusal of the move; limited_charms: `inventory_already_holds`, the uniques an inventory holds one of per `carry1` group of `uniqueitems.txt` (`UniqueDef.carry_group`: Gheed's Fortune, Annihilus, Hellfire Torch, the six renewed sunder charms as one group), giving the row of the unique already held, the rule of the `UNIQUE_CHARM_ALREADY_IN_INVENTORY` refusal, and `inventory_conflicts`, the groups an inventory already holds more than once (indexes in the items of the character), read by `character_scan` into `CharacterDetail.inventory_carry_conflicts`; equipment: `first_free_slot` finds the first slot, in the order of the numbers, that `check_equip` accepts (otherwise the refusal of the first slot that takes the type of the item); `required_class_id`: the class a type is restricted to, read by `check_equip` and by the describer (`DescribedItem.requiredClass`); `check_equip` checks that a `Slot` accepts the item for a `Wearer` (body locations of the item types, free slot, rules of the hands, expansion-only slots 11 and 12; refusals `EquipRefusal`, class restriction as `EquipWarning::Class`, a character level below the complete required level (given by the caller, `describe_item(...).level_req`) as `EquipWarning::Level` (for the mercenary, against its level from `Mercenaries::level`, none if its experience is unknown), effective strength and dexterity (from `attributes`) below `reqstr` / `reqdex` as `EquipWarning::Strength` / `Dexterity` with the effective (`actual`) and `base` values, for the character and for the mercenary; the mercenary checked by the rule of its kind (`mercenaries`), class items refused for it); attributes: `character_attributes` and `mercenary_attributes`, the base and effective strength and dexterity of a wearer (`Attributes`), its base values raised by the stats of its active items (character: worn on slots 1 to 10 and charms of its inventory; mercenary: base values of `Mercenaries::attributes` and the items it wears; own, runeword and socketed item stats, per level variants, the own set bonus lists of a set item unlocked by the active pieces of its set, by `SetItemDef.add_func` and `Item.set_bonus_mask`, the properties of the runes and gems in sockets (`gems`, by the kind of the item) and the bonuses of the whole sets (`UniquesAndSets::set_bonuses`), properties turned into stats by `properties`), read by `check_equip`, with `type_code`, `two_handed`, `one_or_two_handed`, `required_strength` and `required_dexterity` of the `ItemBase` of codec_tables),
                  move_buffer (references of the items to move: `ItemReference`, `resolve` in the candidate files: found, modified or missing; `content_hash`, FNV-1a of the bytes without the position bits; `MoveBuffer`),
                  gems (`gems.txt`: `Gems::properties(code, Socketed)`, the properties a rune or a gem gives in a weapon, an armour or a shield), properties (`properties.txt`: `Properties::stats(tables, property)`, the stats of a `Property` (code, parameter, value), the stat found by `CodecTables::stat_id`); `gems.txt` and `properties.txt` converted from blizzhackers/d2data (MIT, `donnees/LICENSE-d2data.txt`),
                  mercenaries (the kinds of mercenary, from `hireling.txt`: `Mercenaries::mercenary(mercenary_type)` gives `MercenaryKind` and the equivalent class; `Mercenaries::level(mercenary_type, experience)` the level of a mercenary by the game's rule, `Exp/Lvl` of the row of its level, capped at 98; `Mercenaries::attributes(mercenary_type, level)` its base strength and dexterity, `Str` / `Dex` of the row of its level raised by `Str/Lvl` / `Dex/Lvl` eighths per level; expansion rows only),
                  translations (texts the backend writes for the user, looked up by key: text, text_with);
                  donnees/excel/ and donnees/strings/ (embedded tables); translations/en.json and fr.json
                  (one embedded file per language, see below)
    d2r-app/      use cases and ports, one folder per domain (a parent file such as scan.rs holds the use case
                  and declares the submodules of its folder):
                    root: facade.rs + facade/tests.rs (AppFacade: builds the use cases from its outbound adapters (`Ports`, `Adapters`, `Setup`; the move buffer store included) and implements every inbound port), inbound.rs + inbound/ (the inbound ports: Application, ArchiveCommands, BackupCommands, SettingsCommands for HTTP, BufferCommands (add, list, remove and clear the move buffer, on the saves folder and in the item language of the settings) and MoveCommands (preview and execute a move, the execution under the write lock; part of Application, served by the routes of the move; BufferCommands too, served by the buffer routes), Jobs and its `Job`s for the timers, TrayFacade and its `LastCopy` for the icon), save_store (ports SaveStore, SaveWriter, SaveRewriter: copy, write, replace and delete a file, overwriting, for the item move only), archive (ArchiveService), models.rs + models/ (API DTOs: saves, items, sets_and_uniques, archive, export: `ExportSheet`, a sheet of the JSON export, which borrows its items; item_move: `MovePreview` and its warnings in the interface language; buffer: `BufferView` and its entries),
                          saves_write_lock (`SavesWriteLock`: one in-memory lock, created by the facade and shared by clones with every service that writes the saves, so that two writes never cross; a second write waits; the copy of the saves (`BackupService`, around `copy_new_files`) and the git commit (`GitSync`, from `git add` to the commit read back, the push and the detection of the repository without it) hold it while they read the saves),
                          error_messages + error_messages/item_move.rs, error_messages/buffer.rs (codes and en / fr texts of the typed errors; those of the item move give the reason only, never the name of the item, which the interface gives), error_chain (`ErrorChain`: an error followed by the chain of its sources, for the logs),
                          testing.rs + testing/ (tests and `testing` feature only): clock, disk, save_store, save_rewriter, move_buffer_store, settings_store, history_store, table_writer (hand-written fakes of the ports), log_capture;
                    scan.rs + scan/: scan (`item_hash`: the `contentHash` of a record), character_scan, stash_scan, cached_read, parse_cache (in memory; `ReadFile` keeps the bytes read with their analysis, for the fingerprints),
                          snapshot (walk, fingerprint, signatures), library (SaveLibrary: shared snapshot, triggers; each scan is returned to its caller), recorded_scans (RecordedScans: the use case "scan, then record the history", under its own `recording` lock),
                          scan_scheduler, save_files, read_queries (with `snapshot_status`: the counts and the revision of the status), search_index (`ItemQuery`: its filters, `ids` keeping only the items named), item_search (facets, groups,
                          sort, pages);
                    backup.rs + backup/: backup (BackupService; ports BackupTarget, CommitSaves), recorded_backups (RecordedBackups: the use case "back up, then record the history", under its own `recording` lock; it is a `Backups` itself, and a backup stays running until it is recorded),
                          backup_scheduler, git_sync (GitSync; port GitClient), game_process (GameProcess;
                          port GameProbe);
                    history.rs + history/: history_store (port), scan_history, backup_history;
                    item_move.rs + item_move/ (item move, in progress): save_rewrite (`rewrite_saves`: one or more saves rewritten all or nothing; the original copied to `<file>.bak`, the new content written to `<file>.tmp` then renamed over the file, the files already replaced put back from their `.bak` if a rename fails; `RewriteError`), item_id (`ItemId`, `OwnerId`: the API identifier `<folder>/<name>#<n>`, read by `parse` and written by `Display`), reference_key (the key of a buffer reference in the API, `<folder>/<file>|<list>|<start>-<end>|<identifier>|<hash>`, and its reading), move_request (a move as the API asks it: destination read from `owner`, `place`, `slot`, `cell` (`parse_destination`; `parse_series_destination` for an item of a series, whose equipment without a slot becomes `Target::FreeSlot`), content hash read from its text, refusals of the request before any save is read), buffer_store (port `MoveBufferStore`: load and save the references of the move buffer), save_items (`owner_file`: the file of an owner, case ignored; `character_items` / `stash_items`: the items numbered as by the scan, with their `Origin`; `NumberedItem::movable`, the check of an allowed source, and `listed`, the place in the format of `ItemRecord`; shared by the move and the buffer), buffer (`BufferService`: add by the API identifier, refusing what the move refuses; list with the references checked again in their candidate files, each entry with its `itemId`, its place and its item described as the scan describes it (in the language given, at the level of its owner), `BufferListing::item_ids`: the `itemId`s of the entries, the filter `ids` of an `ItemQuery` for `GET /api/items?buffered=true`; remove, clear), move_service + move_service/tests.rs, tests/stash.rs, tests/series.rs, tests/limited_charms.rs (`MoveService::preview`: the checks of a move between characters and shared stashes (`Save`: a character or the tabs of a stash; `MoveGraft`: the list left, `ItemList`, and the one receiving, `Receiving`, a character list or a tab), the Horadric Cube kept to its own save and out of the cube (`check_cube`, before the checks of the place: `CubeLeavesCharacter`, `CubeIntoItself`), files read again, cell or equipment (in an inventory, a second unique charm of the same unique refused before the cells: `UniqueCharmAlreadyInInventory`), warnings, fingerprint of the item; `MoveService::execute`: the same checks, the graft, the control reading of the rewritten files, `rewrite_saves`, then the library invalidated; `ItemMoveError`);
                    export.rs + export/: sheet (`Sheet`: the sheets of the inventory export, in their order,
                          with a stable key and a label in the interface language; `Sheet::of` sorts a
                          `DescribedItem` into its sheet, `None` for potions, scrolls, tomes, arrows, bolts, the
                          Horadric Cube and the Key), table (`ExportTable`: a sheet as text, name, headers and rows; port
                          `TableWriter`: the sheets become the bytes of a file, in memory, one adapter per format;
                          `ExportWriteError`), rows (`headers`: the 14 column headers in the interface language;
                          `row`: the cells of an `ItemRecord`, in the same order, socketed gems and jewels included), grouping (`group`: the indexed
                          items sorted into the sheets, in their order, exclusions dropped, empty sheets absent;
                          `json_sheets`: the sheets of the JSON export), format (`ExportFormat`: key, extension,
                          media type, `parse`, whose refusal `UnknownExportFormat` only carries the value; the
                          route names the `format` parameter), inventory (`InventoryExport<Z, X, C>`: the two writers and the
                          clock; `export` gives the `ExportFile` of a format: dated name, media type, bytes of
                          the writer or sheets of the JSON; `tables`, `file_name`);
                    settings.rs + settings/: settings (AppSettings, detect_saves_dir, `language_update`: a typed language, a blank one changes nothing), settings_store (port);
                    time.rs + time/: clock (port `Clock`: `now`, `utc_offset_seconds`, `local_date_time`), timestamp (`Timestamp`: an instant in milliseconds since 1970, serialised as such), millis (a `Duration` as milliseconds, serde; a negative value read as 0), local_time; instants and durations are `Timestamp` / `Duration` inside, milliseconds only at the edges (`d2r-http` `json_time` and views, the history files, `d2r-infra` `system_clock` `timestamp_of`)
    d2r-infra/    outbound adapters: fs_save_store (FsSaveStore: read, safe move, folders; `SaveRewriter` of the item move: copy and write overwrite then `sync_all`, so that a file is on the disk before the rename that follows, replace by a single rename, which Windows refuses onto a read-only file), fs_backup_target,
                  json_settings_store, json_history_store, git_process (ProcessGit), game_probe (ProcessProbe,
                  sysinfo), system_clock (time zone through jiff), rolling_file (log file rolled by size),
                  csv_zip_writer (CsvZipWriter) and xlsx_writer (XlsxWriter<C: Clock>, which dates the workbook with
                  the instant of the clock): the two adapters of the port
                  `TableWriter` of the inventory export, bytes built in memory
    d2r-http/     inbound HTTP adapter (axum Router): router (route table, 404 / 405 answers `ROUTE_NOT_FOUND` /
                  `METHOD_NOT_ALLOWED`, refused bodies `MALFORMED_BODY` / `UNSUPPORTED_MEDIA_TYPE` / `PAYLOAD_TOO_LARGE`), router/body.rs (strict JSON bodies:
                  missing, malformed with the text of serde_json, not JSON, or larger than axum's 2 MiB limit), router/settings_update.rs, router/archive.rs, router/export.rs (`GET /api/items/export`: the file of the inventory export as a download, through the `download` handler of the router, for an answer that is not JSON),
                  router/backup_writes.rs, router/buffer.rs + router/buffer/tests.rs (`GET`, `POST`, `DELETE /api/buffer`, `POST /api/buffer/remove`: the whole buffer view after each command, even while D2R runs), router/item_move.rs + router/item_move/tests.rs (`POST /api/items/move/preview` and `/api/items/move`: missing fields of the body answered `MISSING_PARAMETER` with their JSON path, a single log line per 500, through `ApiError::unlogged`), params (typed query extractor `Query<T>`: serde reading of a struct, repeated texts joined by commas, refusal answered before the handler: `MISSING_PARAMETER` naming the parameter, `BAD_REQUEST` for a wrongly typed value, whose error `InvalidParameter` / `ParameterType` and en / fr text are defined here), ports (`ApiState`: the application through `d2r_app::inbound::Application`, and the describer), views.rs + views/ (typed `Serialize` DTOs, fields in the served order: state (status, settings, backup), history (scan and backup runs), saves (character, character detail and stash with the error as text), archive (`moved`), of_snapshot (owning envelopes of the views that borrow the snapshot); every handler returns its typed struct, serialised once by the router),
                  api_error (HTTP status of each code, error bodies `{ code, message, timestamp }` (the time added when answering, `ApiError::body`), `HttpErrorCode` (codes of the HTTP layer's own refusals: `ROUTE_NOT_FOUND`, `METHOD_NOT_ALLOWED`, `MALFORMED_BODY`, `UNSUPPORTED_MEDIA_TYPE`, `MISSING_PARAMETER`, `PAYLOAD_TOO_LARGE`)), json_time (`rfc3339_millis`: the single date format of the API, `2026-01-01T10:15:30.120Z`); contract (OpenAPI validator, test-only feature);
                  fakes (FakeApp and fakes of the command traits, tests only)
    d2r-server/   assembly and life cycle: config, services (`ServerPorts`: the real outbound adapters, `JsonMoveBufferStore` on the data folder included; `services(config, probe)` builds
                  `Services = AppFacade<ServerPorts>`, no logic), timer (tokio tasks that run the `Job`s of a `Jobs`), server (axum + front-end files),
                  startup (launch, --open), single_instance, stop_signal, quit (--quit through a named pipe of
                  the data folder), logging, browser, tray (menu) / tray_loop (winit event loop: TrayLoop,
                  ApplicationHandler run by run_app) / notification_area (the real icon, tray-icon);
                  http_client (tests only); src/main.rs (d2r-server.exe) and
                  src/bin/d2r-save-manager.rs (no console); build.rs + resources.rc (icon embedded in both
                  executables, embed-resource); icons/ (d2r-save-manager.ico, tray-32.rgba)
    d2r-replay/   test bench of the API golden files (replay against a Router, normalisations; index: the
                  golden requests in their order), also used by `cargo xtask compare`
  xtask/          development tasks: verify (gates: fmt, clippy, tests, coverage, ledgers, mutations, cargo deny),
                  mutants / mutants-check (CI shards), measure (start-up, scans, memory), compare (two servers,
                  --writes, --exhaustive)

frontend/src/
  api.ts            TypeScript types of the DTOs + REST client
  store.ts          global state: status, revision, toasts, navigate/openOwner, muleRegex()/isMule()
  i18n.ts           LANGUAGES (single list of the languages, Lang type), t(), tItem(), formatNumber, formatDate…
  locales/          one file per language (en.ts: reference of the keys, fr.ts): name, locale, dictionary, search
                    examples, size units
  itemIcons.ts      real images by item code: runes, gems, materials (assets/items), charms, rings, amulets and
                    jewels by image variant or by unique (assets/charms, assets/jewelry + index.json), own image
                    of uniques and set pieces (assets/uniques + index.json), base items (assets/bases + index.json)
  itemTypeIcons.ts  icon of an item type: real image (itemIcons.ts) or SVG category pictogram
  itemBadges.ts     status icons (ethereal, sockets, skill of a grand charm with the icon of its class, resistances, min and max damage, enhanced damage, attack speed, cast speed, mana per kill, life and mana steal, life, mana, run speed, poison damage, hit recovery, gold found and magic find of charms, jewels, rings and amulets): a list of rules; one rule can give several badges
  classIcons.ts     images, tints, abbreviations of the classes; classIndexFromName() recognises a class by its name (en / fr)
  freeSpace.ts      free cells and number of storable items per size (inventory + personal stash)
  components/       CharactersView, FolderSidebar, CharacterDetail, CharacterLayout, EquipmentDoll, ItemGrid, FreeSpacePanel, SizeSelect, ExportMenu,
                    StashDetail, ItemsView, ItemTooltip, SetPanel, UniquePanel, OwnerLink, ItemBadges,
                    ItemTypeIcon, ItemSize, MoveMenu, SettingsDialog, BackupView, ScansView, HistoryPager, DialogHost,
                    MoveSelectionBar, ItemMoveDialog, MoveView, OwnerPanel, BufferPanel, BufferToggle, BufferMark,
                    ItemTile (content of an item tile, shared by BufferPanel and ItemMoveDialog) (item move)
  selection.ts      items picked for the item move (ordered, kept across sheets)
  itemDrag.ts       start of the drag of an item (its id as text/plain, effect move)
  moveBuffer.ts     state and actions of the move buffer (entries, accumulated messages)
  dollSlots.ts      slots and sizes of the equipment dolls (character 8×7, mercenary 6×5), shared by CharacterLayout and ItemMoveDialog
  *.test.ts         Vitest tests next to the module under test (freeSpace.test.ts, store.test.ts…)
frontend/vitest.config.ts        Vitest (happy-dom, V8 coverage of all of src/)
frontend/scripts/coverage-gate.mjs  coverage gate, ledger frontend/coverage-ledger.txt (see testing.md)

installer/windows/  Windows installer of the Rust binary (Inno Setup, build.sh, make_icon.py; see windows-installer.md)
```

## Scan cycle

1. `scan::snapshot::scan_saves` walks the saves folder through the `SaveStore` port: the root, then its direct subfolders that may be archive folders (not hidden, not named like a save file), sorted by lower-case name (code-point order). Only the `.d2s` and `.d2i` are read.
2. Each save goes through `scan::cached_read`: the in-memory `ParseCache` gives back the parsed file as long as its date and size are unchanged (a file moved between two scans is found again by its name, date and size); otherwise the bytes are read and parsed by `d2r_save::character::read_d2s` or `d2r_save::stash::read_d2i` (`EF-SCAN-06`). Each re-read save gives a log line (INFO, DEBUG during a cold scan, WARN if unreadable), and each scan ends with a summary (files re-read, taken from the cache).
3. `character_scan` and `stash_scan` describe each item with `d2r_core::describe` in the **item language**; locations, tabs and class names are in the **interface language**. Potions are removed from the lists and their cells kept in `hiddenCells`; a stack of the materials tab takes its size as quantity.
4. The scan produces an immutable `Snapshot` (folders, characters, stashes, indexed items, hidden cells, signatures of the saves, fingerprint used as `revision`), shared behind an `Arc` by `SaveLibrary`, which has two locks: `published` (`RwLock`: the snapshot and the last trigger, held only to read or swap the `Arc`) and `scanning` (`Mutex` over the parse cache, held for the whole scan: one scan at a time), always taken in that order (`scanning` first, never `published` held while taking `scanning`). A read whose snapshot is still valid gets it at once, even while a scan runs; a read without a valid snapshot waits for the scan in progress and shares it (concurrent accesses share a single scan); `invalidate` waits for the scan in progress, so a scan started before an archiving cannot publish a stale snapshot over the invalidation.
5. Triggers (`EF-SCAN-04`, `EF-SCAN-05`, `RG-LANG-01`): `STARTUP`, `SCHEDULED` (every `scanIntervalMinutes`, 10 by default, 0 = disabled; next run one interval after the end of the previous one), `MANUAL` (`POST /api/rescan`, icon menu), `CHANGE` (archiving, change of folder or of language: the snapshot is invalidated and scanned again at the next access), `LIVE` (game running: every `liveScanSeconds` s, `SaveLibrary::refresh_if_changed` compares the quick fingerprint, without parsing, and only scans if it changed). `ScanScheduler` decides when; `d2r-server` `timer` runs each job on a blocking thread. The game is detected by `GameProcess` (port `GameProbe`, adapter `ProcessProbe` on `sysinfo`), its answer reused for 3 s.
6. `SaveLibrary` returns each scan (`ScanRun`: trigger, start, snapshot, statistics) to its caller. The use case `RecordedScans` (`scan/recorded_scans.rs`) composes the library and `ScanHistory`: it holds its `recording` lock from the start of a scan to the end of its recording (`ScanHistory::record`, which compares the signatures with the previous scan and writes `history/scans.json`, see [storage.md](storage.md)), which keeps the order of the scans, so a scan is in the history when the call that took it returns, hence before the HTTP answer. A fresh snapshot is served without any lock, and the locks are taken in the order `recording`, `scanning`, `published`. A history that cannot be written is logged and does not fail the scan. Every path that scans goes through it: the facade (`snapshot`, `rescan`) and the scheduler (`LibraryScans`).
7. The front end polls `/api/status` every 10 s, or every 2 s if `gameRunning`, and reloads the views when `revision` changes (`EF-SCAN-07`, `ENF-03`).

## Backup of the saves

1. `BackupScheduler` decides: a `STARTUP` backup at start if `backupOnStartup`; while the game interval is > 0, the game is checked every 15 s after the end of the previous check, giving `GAME_START`, `GAME` (every N minutes) and `GAME_STOP`; the daily backup at `backupDailyTime` (local time, next date computed after each run and rescheduled on each `PUT /api/backup`). Nothing automatic while the backup is not active (enabled and a folder set). `MANUAL` (button, icon menu) runs even when disabled, but needs a folder.
2. `BackupService` (one backup at a time) walks the saves folder through the `BackupTarget` port (`FsBackupTarget`: hidden folders, links and the files left out by `backup::is_left_out`, `*.bak` and `*.tmp`, skipped), compares the size and date of each file with its copy in `<backupDir>/YYYYMMDD` (one-second tolerance), copies what is missing or has changed (`.d2rtmp` then rename, date kept; the temporary file deleted after a failure) and returns a `BackupRun`. The use case `RecordedBackups` (`backup/recorded_backups.rs`) wraps a `Backups` and records each run in `BackupHistory` (500 kept) before its call returns, under its `recording` lock (a refused backup is not recorded, a history that cannot be written is logged and does not fail the backup). The scheduler and the commands both run through it. A backup stays "running" (`RecordedBackups::is_running`) until it is recorded, so a backup seen finished by `GET /api/backup` is already its `lastRun`.
3. With the git option, `BackupService` then calls `GitSync` (port `CommitSaves`), which runs git through the `GitClient` port (`ProcessGit`: `<git> -c safe.directory=* -c core.autocrlf=false -C <folder> …`, no terminal, input closed, process detached from the console, 8,000 bytes of output kept, timeout then the process and its children killed). The repository shown in the tab (`GET /api/backup`) is detected by `GitSync` and cached for 30 s per folder. Rules: [business-rules.md](../functional/business-rules.md).
4. The settings are in `AppSettings` (`settings.rs`): `Backup::active`, `git_active`, `daily_time` (an `Option<TimeOfDay>` parsed once, when the settings are built, loaded and updated; `daily_time_text` writes it back as `HH:MM`), and `update_backup` with its refusals.

## HTTP

`d2r-server` `server` listens with axum on `d2r.address:d2r.port`; the API router of `d2r-http` runs on blocking threads, and the other paths serve the compiled front end (`tower-http` `ServeDir`) when `d2r.web-dir` is set. A file served (200, or 304 on a revalidation) carries a `Cache-Control`: `public, max-age=31536000, immutable` for the files of `/assets/` (named by Vite after a hash of their content), `no-cache` for all the others (`/`, `index.html`, `favicon.svg`…), so that the browser revalidates the entry page at each opening (with `last-modified`) and never shows a new version with the assets of an old one (blank page after the update to 1.0, until a Ctrl+F5). A missing file (the 404 of the API) and the answers of the API carry no `Cache-Control`. The router only depends on the `Application` facade (plus the command traits), implemented in `d2r-server` `services` over the real services and by a hand-written fake (`FakeApp`) in the router tests. Routes: [api.md](api.md).
