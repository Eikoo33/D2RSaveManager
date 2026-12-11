# Refactoring backlog of the Rust backend

[← Index](../../llm.md)

> Refactorings of the Rust code (`backend/`), identified after step 9 of the migration. They are code-quality work with no user-visible change, so they are kept here rather than in the [roadmap](../functional/roadmap.md) (user decision, 2026-12-10). **Started on 2026-12-11 with the architecture batches (A, B, I, F4, F5), see [Decisions](#decisions-user-2026-12-11) and [Progress](#progress).** The findings (§ 1 to 9) are turned into an [implementation plan](#implementation-plan) of 9 batches and 34 increments (batch I, added on 2026-12-11 after a review against the hexagonal architecture, replaces batch C), whose scope and decisions were settled by the user on 2026-12-11. Each one follows the usual rules when it is taken up: strict TDD, one increment at a time, `cargo xtask verify`, documents of its category updated, then the item is removed from this list.

## 1. Game tables duplicated between `d2r-save` and `d2r-core`

`d2r-core/src/codec_tables.rs` copies part of `d2r-save/src/codec_tables.rs`:
- **Duplicated code**:
  - `descendants` is identical in both files;
  - so are the loop of `parse_items`, the `*ID` / `ID` resolution and `STAT_COUNT`.
- **Dead fields**: these are read by no production code; only `charm` is used.
  - on the `d2r-core` side, `ItemBase` carries 9 family flags (`armor`, `weapon`, `gold`…);
  - `StatDef` carries about ten fields (`csv_*`, `save_*`…).

**Proposal**: `d2r-save` exposes the tree of item types (`descendants`), and the `ItemBase` of `d2r-core` keeps only what the description needs.

## 2. Remove `Shared<T>`

`d2r-server/src/shared.rs` only exists to work around the orphan rule. It is enough to write `impl<T: Port + ?Sized> Port for Arc<T>` in `d2r-app`, where the traits are defined; this is already done for `&T` on `Invalidate`. The file disappears and the aliases of `services.rs` (lines 42 to 56) become simpler.

## 3. Histories fed by a channel drained by hand

`SaveLibrary` sends each scan into an `mpsc` channel. `Services` must call `record_received()` after each operation: there are seven calls for the scans and the backups in `services.rs`. Forgetting one makes the history late, without any error.

**First proposal (2026-12-10), set aside**: a `ScanObserver` port, or a closure, called directly by the library at the end of the scan. The same for the backups.

**Review of 2026-12-11**: `ScanObserver` would not be a port, since `ScanHistory`, which would implement it, is in `d2r-app` and not an adapter; and it would write the history file under the lock of the scan, so the scan would depend on the history. The real gap is that the sequence "scan, then record" is application logic held by the assembly crate: see [§ 9](#9-application-logic-and-inbound-ports-outside-d2r-app) and batch I, which replaces batch C.

## 4. Raw item model: sentinel values and bare integers

In `d2r-save/src/item.rs` (lines 88 to 157):
- `page`, `file_index`, `runeword_id`, `quest_difficulty` and `graphic` are `-1` for "absent": they should be `Option`s.
- `quality: i32`, with 9 constants, should be an enum `Quality`. Today `described_item.rs` indexes an array with this integer.
- `mode: i32` is compared with `1` and `3` written in place, `scan.rs` included.
- `compact` duplicates a bit of `flags`.
- `StashTab.kind` is a `u8` with three constants.

Ideally, the data specific to the quality becomes an enum: magic prefixes, rare names, file index. A magic item then can no longer carry `rare_prefixes`. This is the largest piece of work: it touches the describer, and maybe the reference files of the parser, which have not been reviewed yet.

## 5. Strings where the type is known

- `Owner.kind: &'static str` becomes `owner_type: String` in `ItemRecord`, and `location` is a `String` too: they are serialized enums.
- `SettingsUpdate.language` is an `Option<String>` parsed in the use case: the use case should receive a `Language`. The rule "a blank changes nothing" must not move into the route with the parsing (review of 2026-12-11): another inbound adapter would have to copy it. It stays in `d2r-app` or `d2r-core`, and the route only calls it.
- `Backup.daily_time` is a `String` parsed again by a regex at each call of `daily()`: storing the `TimeOfDay` is enough.
- The intervals are `i32` values where `0` means disabled, and `page` / `size` are signed `i32` values.
- ~~`ScanTrigger`, `GitStatus` and `BackupTrigger` have a `name()` method that repeats by hand the `rename_all` of serde.~~ Dropped: a test already compares each `name()` with its serde form, so the duplication is guarded and kept.

## 6. Concurrency inconsistencies

- `AppSettings` calls `.lock().expect("settings")`, so it panics on a poisoned lock (`settings.rs`). Every other service uses `unwrap_or_else(PoisonError::into_inner)`.
- `ArchiveService` takes `&mut self` without mutating anything, only to force an external `Mutex` (`archive.rs`, line 124). `BackupService` meets the same need with an internal `exclusive: Mutex<()>`.

**Proposal**: `&self` and an internal lock everywhere.

## 7. Errors outside the `std::error::Error` ecosystem

`ReadError`, `SaveStoreError`, `ArchiveError`, `SettingsError` and `GitCallError` implement neither `Display` nor `Error`. So the logs format `reason: String` values by hand, and there are 48 `map_err` calls. `thiserror`, with an English text for the logs and `#[from]` conversions, would remove a good part of them, without touching the localized messages of `ToErrorReport`.

In the same file, `InvalidParameter`, a request parameter, lives in `d2r-app` although it is a notion of `d2r-http`. Moving the type is not enough (review of 2026-12-11): no error of `d2r-app` or `d2r-core` may name an HTTP parameter. The domain returns a typed error that carries the refused value, and the route names the parameter. The inventory export follows this rule from its first release (`ExportFormat::parse`, feature `inventory export`).

## 8. Minor

- **Code bent for the mutants**:
  - `+` instead of `|` on bits, in four places;
  - `descendants` without an early exit.

  The idiom is `|`: exclude these mutants in the configuration of cargo-mutants instead.
- **`TempDir` twice**: `d2r-infra` and `d2r-server` each have their own, identical but for the prefix, although `tempfile` is already a test dependency. The single copy must not go into `d2r-app` (review of 2026-12-11): the application crate does no input / output, its fakes are in memory.
- **Lints**: only `clippy::all` is enabled. `cast_possible_truncation` would be useful (40 `as` casts in `d2r-save`), and so would `unreachable_pub`.
- **Memory**: `ItemRecord` copies `owner_name`, `owner_class` and `folder` for each item; an `Arc<str>` would do if memory matters.

## 9. Application logic and inbound ports outside `d2r-app`

Found on 2026-12-11, when the backlog was reviewed against the [hexagonal architecture](architecture.md#hexagonal-architecture). These are the two clearest gaps, and § 1 to 8 did not list them.

- **`Services` holds application logic.** `d2r-server/src/services.rs` (969 lines) is the assembly, yet it sequences the use cases: "scan, then record the history" (the seven `record_received()` calls of § 3), and its tests check behaviours (`each_scan_is_written_to_the_history_file_before_its_call_returns`). The rule "no logic in the inbound adapters" should hold for the assembly too: any other assembly (the Tauri client of the [roadmap](../functional/roadmap.md#long-term-not-decided)) would have to copy this sequence.
- **The inbound ports are defined by the adapters.** `Application` (`d2r-http/src/ports.rs`), `TrayFacade` (the icon) and `Jobs` (the timers) are three facades, each defined by its inbound adapter and all implemented by `Services`. In a hexagonal architecture the inbound ports belong to the application.
- **A little logic in the routes**: `status` counts the active and archived characters and formats the revision. Minor.

**Proposal**: an application facade in `d2r-app`, which composes the use cases (scan and its history, backup and its history) and is tested with the fakes of the ports. `Services` only builds it and hands it to the inbound adapters.

## Implementation plan

Proposed on 2026-12-10: 8 batches, 34 increments, plus 2 optional increments advised against for now (E9, F6). **Started on 2026-12-11** with batches A, B, I, F4 and F5 (decisions and progress at the end of this section).

Each increment follows the usual cycle: red, green, refactor, runner report, commit. None changes the API: `git diff testdata/golden` stays empty unless stated otherwise.

### Batch A: remove `Shared<T>`

| # | Increment | Red test | Files |
|---|---|---|---|
| A1 | `impl<T: GameProbe + ?Sized> GameProbe for Arc<T>` | a fake behind an `Arc` is accepted as a port | `d2r-app/src/backup/game_process.rs` |
| A2 | the same for `CommitSaves`, `Backups`, `Invalidate` | the same, one test per trait | `backup.rs`, `backup_scheduler.rs`, `archive.rs` |
| A3 | `Services` passes the `Arc`s directly, `shared.rs` removed | none: the tests of `services.rs` are the safety net | `d2r-server/src/services.rs`, `lib.rs` |

### Batch B: uniform concurrency

| # | Increment | Red test | Files |
|---|---|---|---|
| B1 | `AppSettings` survives a poisoned lock | a fake `SettingsStore` panics during `save`; `current()` answers afterwards | `d2r-app/src/settings.rs` |
| B2 | `ArchiveService` takes `&self`, with an internal `Mutex<()>` | two moves started from two threads do not interleave (blocking fake store) | `d2r-app/src/archive.rs` |
| B3 | `Services` drops its `Mutex<ArchiveService>` and `archive()` | none | `services.rs` |

In B1, the in-memory settings keep the modified value if the write panics. This is already the case when the write fails without panicking.

### Batch C: histories without a channel (replaced by batch I)

Kept for the record. The observer called under the lock of the scan is set aside (see § 3); batch I removes the channel and the seven calls in another way.

| # | Increment | Red test | Files |
|---|---|---|---|
| C1 | `ScanObserver` port, implemented by `ScanHistory` (`record` public) | a scan recorded directly appears in `page()` | `history/scan_history.rs` |
| C2 | `SaveLibrary` calls the observer instead of sending into the `Sender` | a fake observer receives the scans in order | `scan/library.rs` |
| C3 | the same for `BackupService` and `BackupHistory` | the same | `backup.rs`, `history/backup_history.rs` |
| C4 | `Services`: no more `mpsc`; the 7 `record_received()` calls and the `Receiver`s disappear | none | `services.rs`, the two histories |

The observer is called under the `scanning` lock, which keeps the order of the scans:
- writing the history file therefore makes this lock a little longer, but not the reads of a snapshot already published;
- the history never calls the library, so there is no deadlock.

### Batch D: game tables in a single copy

| # | Increment | Red test | Files |
|---|---|---|---|
| D1 | `d2r-save` exposes `ItemTypes` (`parse`, `descendants`) | the current tests of `descendants` moved onto the public type | `d2r-save/src/codec_tables.rs` |
| D2 | `d2r-core` uses it; its copy of `descendants` removed | none | `d2r-core/src/codec_tables.rs` |
| D3 | resolution of a stat identifier (`*ID`, `ID`, rank) and `STAT_COUNT` shared | test of the public function | both `codec_tables.rs` |
| D4 | dead fields removed from `ItemBase` and `StatDef` on the `d2r-core` side | none: the compiler points out the fields in use | `d2r-core/src/codec_tables.rs`, `tests/codec_tables_stack.rs` |

D4: the list of dead fields comes from an approximate grep. A field is removed; if production code breaks, it is kept. The tests that only read these fields go with them.

### Batch E: raw item model

One field at a time. The test `golden_parse.rs` writes its own JSON: it keeps writing `-1` for `None` and the integer of the quality, so its reference files do not move.

| # | Increment | Red test | Files touched besides `item.rs` |
|---|---|---|---|
| E1 | enum `Quality` (9 values + `Unknown(u8)`) | reading an item of each quality, and an out-of-game value | `described_item.rs` (table `QUALITIES` replaced by a `match`), `name.rs`, `item_search.rs` |
| E2 | enum `Mode` (`Stored`, `Equipped`, `Ground`, `Other(u8)`) | an equipped, a stored and a ground item | `d2r-app/src/scan.rs`, `scan_labels.rs` |
| E3 | `page: Option<u8>` | a ground item without a page | `scan_labels.rs` |
| E4 | `file_index` and `runeword_id` as `Option<u16>` | a magic item without an index, a runeword | `name.rs`, `described_item.rs`, `uniques_and_sets.rs`, `runewords.rs` |
| E5 | `quest_difficulty: Option<i32>`, `graphic: Option<u8>` | a charm with and without a variant | `described_item.rs` |
| E6 | the `compact` field replaced by a method | none | `golden_parse.rs` |
| E7 | `ItemFlags`: wrapper type with `is_ethereal()`, `is_runeword()`… | one test per flag | `described_item.rs`, `name.rs`, `item_search.rs` |
| E8 | enum `TabKind` for `StashTab.kind` | normal, materials, chronicle and unknown tabs | `stash.rs`, `stash_scan.rs` |
| E9 (optional) | enum `QualityData` grouping prefixes, rare names and index | — | the whole describer |

E9 is the most elegant but the most expensive: kept for later, once E1 to E8 are stable.

### Batch F: domain types in `d2r-app`

| # | Increment | Red test | Files |
|---|---|---|---|
| F1 | enum `OwnerKind`, serialized `character` / `stash` | the JSON of an `ItemRecord` is unchanged | `scan.rs`, `models/items.rs`, `models/sets_and_uniques.rs`, the two scans |
| F2 | `ItemRecord.location: Location` (the enum already exists in `scan_labels.rs`) | the same; `character_scan.rs:133` compares the enum | `models/items.rs`, `models/saves.rs`, `character_scan.rs` |
| F3 | `Backup.daily_time: TimeOfDay`, parsed when loading and when updating | an invalid time refused on update, ignored on load, served again as `HH:MM` | `settings.rs`, `backup_scheduler.rs`, `json_settings_store.rs`, HTTP views |
| F4 | `SettingsUpdate.language: Option<Language>`; the route calls a parsing function of `d2r-core` / `d2r-app` that holds the rule "a blank changes nothing" | the function accepts `fr`, ignores a blank; the route only passes its result | `d2r-http/src/router/settings_update.rs`, `settings.rs` |
| F5 | `InvalidParameter` and `ParameterType` moved into `d2r-http`; the parsers of `d2r-app` / `d2r-core` return typed errors that carry the refused value, and the routes name the parameter | each route still answers the same `BAD_REQUEST` text (golden files unchanged) | `error_messages.rs`, `d2r-http/src/params.rs`, the parsers that return `InvalidParameter` today |
| F6 (optional) | intervals as a non-zero type instead of `0` = disabled | — | settings, schedulers, views |

Notes on batch F:
- **F3**: the format of `settings.json` must not change, since the installer re-reads it line by line.
- **F6**: advised against. The API and the file serve `0` anyway, so the gain is small.
- **Pagination**: moving `page` / `size` to unsigned types was left out of this batch. What `page_of` does with a negative value has not been read, and that behaviour may be frozen by the golden files.

### Batch G: standard errors

| # | Increment | Red test | Files |
|---|---|---|---|
| G1 | `ReadError` and `Section`: English `Display`, `Error`, `source()` for `UnreadableItem` | text of each variant | `d2r-save/src/error.rs` |
| G2 | the same for `SaveStoreError`, `FolderNameError`, `GitCallError` | the same | `save_store.rs`, `d2r-core/src/save_files.rs`, `git_sync.rs` |
| G3 | the same for `ArchiveError`, `SettingsError`, `BackupError`, with `From` for `FolderNameError` and the `Store` case | the same, plus a `?` that converts | `archive.rs`, `settings.rs`, `backup.rs` |
| G4 | logs with `{error}` instead of `{error:?}` and `.reason()` | `log_capture` tests updated | `d2r-app`, `d2r-server/src/timer.rs` |

Constraints on batch G:
- **Serialization**: `ReadError` and `SaveStoreError` are written in the scan history file. Their serialized form must not move: only `Display` is added.
- **`ArchiveError`**: three variants wrap `SaveStoreError`, so `From` covers only one of them. The `map_err` calls to `CannotCreateFolder` and `MoveInterrupted` stay.

### Batch H: finishing touches

| # | Increment | Red test | Files |
|---|---|---|---|
| ~~H1~~ (dropped, user decision of 2026-12-11) | `\|` instead of `+` on bits (4 places); mutants `\|` → `^` excluded by `exclude_re` | none | `item.rs`, `bit_reader.rs`, `huffman.rs`, `.cargo/mutants.toml` |
| H2 | a single `TempDir`: `tempfile` used directly, or the one of `d2r-infra` exposed to the tests of `d2r-server`; never in `d2r-app`, which does no input / output | none | `d2r-infra/src/temp_dir.rs`, `d2r-server/src/temp_dir.rs` |
| H3 | lint `unreachable_pub` on the whole workspace | none: the clippy gate | `Cargo.toml`, fixes crate by crate |
| H4 | lint `cast_possible_truncation`, crate by crate starting with `d2r-save` | typed readers (`read_bits` returning a checked `u8` or `u16`) | `bit_reader.rs`, `item.rs`, `character.rs` |

H4 comes last because batch E already removes part of the 40 casts of `d2r-save`.

### Batch I: application facade in `d2r-app`

Added on 2026-12-11 (§ 9). It replaces batch C. The increments are to be detailed when the batch is taken up.

| # | Increment | Red test | Files |
|---|---|---|---|
| I1 | a use case of `d2r-app` takes the snapshot and records the scan in the history before it returns: it composes `SaveLibrary` and `ScanHistory`, without a channel | with the fakes of the ports, a scan is in `page()` when the call returns; a failing history store does not fail the scan | `d2r-app/src/scan/`, `history/scan_history.rs` |
| I2 | the same for `BackupService` and `BackupHistory` | the same | `backup.rs`, `history/backup_history.rs` |
| I3 | the inbound ports (`Application`, `Jobs`, `TrayFacade` and the command traits) are defined in `d2r-app` and implemented by one facade there; `d2r-http` and `d2r-server` import them | the facade answers each port with the fakes; the tests of behaviour of `services.rs` move with it | `d2r-app` (new module), `d2r-http/src/ports.rs`, `d2r-server/src/services.rs`, timers, icon |
| I4 | `Services` only builds the adapters and the facade: no `mpsc`, no `record_received()`, no `Receiver` | none: the tests left in `services.rs` check the wiring only | `services.rs`, the two histories |
| I5 | the counts and the revision of `status` are built in `d2r-app` | the read model of the status with a fake snapshot | `d2r-app/src/scan/read_queries.rs`, `d2r-http/src/router.rs` |

Open points of batch I: whether the history is written under the lock of the scan (order of the scans kept, lock held a little longer) or after it; whether the three inbound ports stay three traits or become one.

### Order and dependencies

- **A, B, I in series**: they all touch `services.rs`. I comes last of the three, or first if `Shared<T>` and the `Mutex<ArchiveService>` are to disappear with the move of the facade.
- **D**: independent, it can be slotted in anywhere.
- **E before F1 and F2**: they use the same scan files.
- **G after E and F**: so as not to rewrite the same signatures twice.
- **H last.**

Documents to update along the way:
- `architecture.md`: batches A, D and I;
- `data-model.md`: batches E and F;
- `testing.md`: every batch;
- `development.md`: H1, H3 and H4.

### Decisions (user, 2026-12-11)

- **Scope**: the architecture first, on `main`: batches A, B and I, then F4 and F5, in this order, one increment at a time. Batches D, E, G, H and the rest of F stay in this backlog.
- **Batch I**: the facade of `d2r-app` sequences "scan, then record the history" under its own lock, which keeps the order of the scans; `SaveLibrary` does not know the history. Whether the three inbound ports stay three traits or become one is settled when I3 is taken up.
- **Batch G**: `thiserror`.
- **H1**: dropped. No mutant is excluded by pattern in `mutants.toml`; the `+` on bits stays (§ 8).
- **E9 and F6**: out of scope.

### Progress

| Batch | State |
|---|---|
| A | in progress |
| B | to do |
| I | to do |
| F4, F5 | to do |
