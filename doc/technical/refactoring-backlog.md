# Refactoring backlog of the Rust backend

[← Index](../../llm.md)

> Refactorings of the Rust code (`backend/`), identified after step 9 of the migration. They are code-quality work with no user-visible change, so they are kept here rather than in the [roadmap](../functional/roadmap.md) (user decision, 2026-12-10). **Started on 2026-12-11 with the architecture batches (A, B, I, F4, F5), see [Decisions](#decisions-user-2026-12-11) and [Progress](#progress).** The findings (§ 1 to 9) are turned into an [implementation plan](#implementation-plan) of 9 batches and 34 increments (batch I, added on 2026-12-11 after a review against the hexagonal architecture, replaces batch C), whose scope and decisions were settled by the user on 2026-12-11. Each one follows the usual rules when it is taken up: strict TDD, one increment at a time, `cargo xtask verify`, documents of its category updated, then the item is removed from this list.

## 1. Game tables duplicated between `d2r-save` and `d2r-core`

`d2r-core/src/codec_tables.rs` copies part of `d2r-save/src/codec_tables.rs`:
- **Duplicated code**:
  - ~~`descendants` is identical in both files;~~ done (D1, D2, 2026-12-11): `d2r_save::codec_tables::ItemTypes`, used by both;
  - ~~the `*ID` / `ID` resolution and `STAT_COUNT`~~: done (D3, 2026-12-11), `stat_id` and `STAT_COUNT` of `d2r-save`;
  - left duplicated, out of batch D: the loop of `parse_items` (`weapons`, `armor`, `misc`, first code wins) and the frame of `parse_stats`, which read different columns into different containers.
- ~~**Dead fields**~~: done (D4, 2026-12-11). 8 fields removed from the `ItemBase` of `d2r-core` and 11 from its `StatDef`; `charm`, `missile` and `scroll_or_book` stay (read by the describer and by the inventory export). `ItemBase.type_code` / `type2_code` and `TxtTable::get_bool` of `d2r-save`, noticed during D4 with no reader left, were removed afterwards (user decision, 2026-12-11); the column `type` is still read, to compute the category.

**Proposal**: `d2r-save` exposes the tree of item types (`descendants`), and the `ItemBase` of `d2r-core` keeps only what the description needs.

## 2. Remove `Shared<T>`

Done (batch A, 2026-12-11): the four ports are implemented for `Arc<T>` in `d2r-app`, `d2r-server/src/shared.rs` is removed and `Services` passes its `Arc`s directly.

## 3. Histories fed by a channel drained by hand

Done (batch I, 2026-12-11): the channels and `record_received()` are removed. `RecordedScans` and `RecordedBackups` record each run before the call that made it returns, and the facade of `d2r-app` goes through them. The first proposal (a `ScanObserver` called by the library) was set aside: the scan would have depended on the history.

## 4. Raw item model: sentinel values and bare integers

In `d2r-save/src/item.rs` (lines 88 to 157):
- ~~`page`, `file_index`, `runeword_id`, `quest_difficulty` and `graphic` are `-1` for "absent".~~ Done (E3 to E5, 2026-12-11): `page: Option<u8>`, `file_index` and `runeword_id: Option<u16>`, `quest_difficulty: Option<i32>` (the value read minus `Save Add` may be negative), `graphic: Option<u8>`. The lookups `unique`, `set_item` and `runeword` of `d2r-core` take a `u16`. Left aside: indexing these tables by `u16` instead of `i32`.
- ~~`quality: i32`, with 9 constants, should be an enum `Quality`.~~ Done (E1, 2026-12-11): the describer matches the enum.
- ~~`mode: i32` is compared with `1` and `3` written in place, `scan.rs` included.~~ Done (E2, 2026-12-11): enum `Mode` (`Stored`, `Equipped`, `Belt`, `Ground`, `Cursor`, `Other(u8)`; `Belt` and `Cursor` were added to the four values planned, since the game writes them).
- ~~`flags: u32` read bit by bit by its users.~~ Done (E7, 2026-12-11): `ItemFlags` wraps the saved bits, with one method per flag read (`is_identified`, `is_ethereal`, `is_runeword`, `is_compact`, `is_ear`, `is_socketed`, `is_personalized`, `has_chronicle`, `has_compact_chronicle`) and `bits()` for `golden_parse.rs`. `Item::new` still takes the `u32` and wraps it; the `FLAG_*` constants stay, they give the layout of the bits.
- ~~`compact` duplicates a bit of `flags`.~~ Done (E6, 2026-12-11): method `Item::is_compact()`.
- ~~`StashTab.kind` is a `u8` with three constants.~~ Done (E8, 2026-12-11): enum `TabKind`.

Ideally, the data specific to the quality becomes an enum: magic prefixes, rare names, file index. A magic item then can no longer carry `rare_prefixes`. This is the largest piece of work: it touches the describer, and maybe the reference files of the parser, which have not been reviewed yet.

## 5. Strings where the type is known

- ~~`Owner.kind: &'static str` becomes `owner_type: String` in `ItemRecord`, and `location` is a `String` too: they are serialized enums.~~ Done (F1 and F2, 2026-12-11): enum `OwnerKind` (`d2r-app` `models/items.rs`, written `character` / `stash`) and `Location` of `d2r-core`, serialized by its key, in `ItemRecord`, `OccupiedCells` and `SetOwner` (the last one was not planned: it copies the location of a record). The JSON is unchanged.
- ~~`Backup.daily_time` is a `String` parsed again by a regex at each call of `daily()`.~~ Done (F3, 2026-12-11): `Option<TimeOfDay>`, parsed once.
- The intervals are `i32` values where `0` means disabled, and `page` / `size` are signed `i32` values.
- ~~`ScanTrigger`, `GitStatus` and `BackupTrigger` have a `name()` method that repeats by hand the `rename_all` of serde.~~ Dropped: a test already compares each `name()` with its serde form, so the duplication is guarded and kept.

## 6. Concurrency inconsistencies

Done in `d2r-app` (B1 and B2, 2026-12-11): `AppSettings` recovers a poisoned lock, and `ArchiveService` takes `&self` with an internal `exclusive: Mutex<()>`, like `BackupService`. `Services` no longer wraps `ArchiveService` in a `Mutex` (B3).

## 7. Errors outside the `std::error::Error` ecosystem

~~`ArchiveError`, `SettingsError` and `BackupError` implement neither `Display` nor `Error`~~ (done, G3, 2026-12-11; `ReadError`, `SaveStoreError`, `FolderNameError` and `GitCallError` do since G1 and G2). So the logs format `reason: String` values by hand, and there are 48 `map_err` calls. `thiserror`, with an English text for the logs and `#[from]` conversions, would remove a good part of them, without touching the localized messages of `ToErrorReport`.

`InvalidParameter` and `ParameterType`, notions of `d2r-http`, moved there (F5, 2026-12-11, `d2r-http/src/params.rs`). The rule stays (review of 2026-12-11): no error of `d2r-app` or `d2r-core` may name an HTTP parameter; the domain returns a typed error that carries the refused value, and the route names the parameter (`ExportFormat::parse` is the only parser concerned today).

## 8. Minor

- **Code bent for the mutants**:
  - `+` instead of `|` on bits, in four places;
  - `descendants` without an early exit.

  The idiom is `|`: exclude these mutants in the configuration of cargo-mutants instead.
- ~~**`TempDir` twice**~~: done (H2, 2026-12-11). The two hand-written copies are removed; the tests of `d2r-infra` and `d2r-server` use `tempfile::TempDir`, already a test dependency of the workspace.
- ~~**Lints**: only `clippy::all` is enabled.~~ Done (H3 and H4, 2026-12-11): `unreachable_pub` and `clippy::cast_possible_truncation` are workspace lints.
- **Required level computed twice** (found on 2026-12-14, unusable items): `d2r-app` `item_move::move_service::required_level` describes the whole item to read its required level; it could call `ItemDescriber::item_required_level` (`d2r-core` `describe::required_level`), which the statistics use.
- **Memory**: `ItemRecord` copies `owner_name`, `owner_class` and `folder` for each item; an `Arc<str>` would do if memory matters.
- **Git children that escape the stop** (found on 2026-12-11): `git_process::stop_with_children` finds the descendants of git by their parent PID and kills them one `taskkill /F` at a time (sysinfo), from the top down. A process started by fork then exec in the shell of Git for Windows (`sleep 3` in `sleep 3; echo …`) has for parent an intermediate process that no longer exists: it escapes the tree and is never killed. A single command (`sh -c 'ssh …'`, the case of `GIT_SSH_COMMAND`) stays reachable. The clean fix is a Windows Job Object, which needs `unsafe` (forbidden) or a new dependency (`win32job`, `command-group`: licence to check, user's decision); `taskkill /F /T` in one command would stop the tree faster without reaching these orphans.

## 9. Application logic and inbound ports outside `d2r-app`

Found on 2026-12-11, when the backlog was reviewed against the [hexagonal architecture](architecture.md#hexagonal-architecture). These are the two clearest gaps, and § 1 to 8 did not list them.

Done (batch I, 2026-12-11). `Services` held application logic (it sequenced "scan, then record the history" and its tests checked behaviours), the inbound ports were defined by their adapters, and the `status` route counted the characters itself. The application now has a facade in `d2r-app` (`AppFacade`), which implements the inbound ports of `d2r_app::inbound`, composes the use cases and is tested with the fakes of the ports; the assembly only builds it.

## 10. Histories repeating the same mechanics

Done (2026-12-15, user request after `groma lint` reported the duplicates). `ScanHistory` and `BackupHistory` each loaded their content from the store (an unreadable history logged and started empty), kept it in a `Mutex` and recovered a poisoned lock. This is now `history::guarded::Guarded<D>` (`loaded(read, name)`, `lock()`), private to `d2r-app`; the public API of the two histories is unchanged.

- Left in each history, on purpose: `page` (one line, `page_of` over its own `runs`; sharing it would need a trait over the two contents, heavier than the line it removes), the records, the numbering, the retention and the store calls.
- Not shared (judged not worth it): `is_directory` of the two file adapters of `d2r-infra`, and `decimal` / `unsigned_integer` across crates.

## Implementation plan

Proposed on 2026-12-10: 8 batches, 34 increments, plus 2 optional increments advised against at first (E9, done since at the user's request; F6). **Started on 2026-12-11** with batches A, B, I, F4 and F5 (decisions and progress at the end of this section).

Each increment follows the usual cycle: red, green, refactor, runner report, commit. None changes the API: `git diff testdata/golden` stays empty unless stated otherwise.

### Batch A: remove `Shared<T>`

Done (2026-12-11): A1 and A2 (the ports implemented for `Arc<T>` in `d2r-app`), A3 (`shared.rs` removed).

### Batch B: uniform concurrency

Done (2026-12-11): B1 (`AppSettings` survives a poisoned lock; the in-memory settings keep the modified value if the write panics, as when it fails without panicking), B2 (`ArchiveService` takes `&self` and locks itself), B3 (`Services` holds the `ArchiveService` without a `Mutex`).

### Batch D: game tables in a single copy

| # | Increment | Red test | Files |
|---|---|---|---|

D4: the list of dead fields comes from an approximate grep. A field is removed; if production code breaks, it is kept. The tests that only read these fields go with them.

### Batch E: raw item model

One field at a time. The test `golden_parse.rs` writes its own JSON: it keeps writing `-1` for `None` and the integer of the quality, so its reference files do not move.

| # | Increment | Red test | Files touched besides `item.rs` |
|---|---|---|---|

E9 is done (2026-12-11, at the user's request once E1 to E8 were merged): `Item.quality` is a `QualityData`, an enum whose variants carry what the file holds for that quality: `Inferior { row: Option<u8> }` (no row for an item bought from the player), `Normal { charm_affix: Option<CharmAffix> }`, `Superior { row: u8 }`, `Magic { prefix: u16, suffix: u16 }`, `Set { row: u16 }`, `Rare(RareAffixes)`, `Unique { row: u16 }`, `Crafted(RareAffixes)`, `Tempered(RareName)`, `Unknown(u8)`. An absence is an `Option` only where the file tells it apart (the presence bit of each rare affix); elsewhere 0 keeps meaning "none", as in the game tables. The fields `file_index`, `magic_prefix`, `magic_suffix`, `rare_name_1`, `rare_name_2`, `rare_prefixes` and `rare_suffixes` left `Item`; `QualityData::kind()` gives the `Quality` without data. The affix keys of `d2r-core` `affixes.rs` take a `u8` or a `u16`.

### Batch F: domain types in `d2r-app`

| # | Increment | Red test | Files |
|---|---|---|---|
| F6 (optional) | intervals as a non-zero type instead of `0` = disabled | — | settings, schedulers, views |

Notes on batch F:
- **F3**: the format of `settings.json` must not change, since the installer re-reads it line by line. Decision of the user (2026-12-11): a valid time read from `settings.json` or from the configuration is normalized to `HH:MM` like a time received by the API (`7:05`, typed by hand, is served and written back as `07:05`); today it is only trimmed. Nothing else changes: an invalid stored time is still ignored, an empty one still disables the daily backup.
- **F6**: advised against. The API and the file serve `0` anyway, so the gain is small.
- **Pagination**: moving `page` / `size` to unsigned types was left out of this batch. What `page_of` does with a negative value has not been read, and that behaviour may be frozen by the golden files.

### Batch G: standard errors

G1 is done (2026-12-11): `ReadError` derives `thiserror::Error` (2.0.21, declared crate by crate, already in the graph through `tray-icon`). Its text does not repeat its cause, given by `source()`: a log that writes `{error}` must walk the chain of sources (done in G4).

G2 is done (2026-12-11): `SaveStoreError`, `FolderNameError` and `GitCallError` derive `thiserror::Error`; they have no source (their `reason` is a text), so their text holds it. `GitCallError::NotStarted` keeps its raw `reason` for the user (`error_text`): that text is not the `Display`.

G3 is done (2026-12-11): `ArchiveError`, `SettingsError` and `BackupError` derive `thiserror::Error`, with an English text for the logs (the texts shown to the user still come from `error_messages.rs`). `ArchiveError` converts from `FolderNameError` and from `SaveStoreError` (`Store`) with `?`: eight `map_err` left `archive.rs`. Kept: the `map_err` of `CannotCreateFolder` and of the three `Store` results held in a variable while the library is invalidated.

G4 is done (2026-12-11): `d2r_app::error_chain::ErrorChain` writes an error followed by its sources (`text: source: source`), and the logs that wrote an error with `{error:?}` or `.reason()` use it: the refused backup of the scheduler, the failed put-back of the archive, the folder that cannot be listed (`warn_unlistable` no longer takes the folder, named by the error) and the unreadable save of `cached_read.rs`, which now reads `unreadable (save signature 0xaa55aa55 expected, found 0x00000000)` instead of the `Debug` form. `timer.rs` had nothing to change (its only error, tokio's `JoinError`, has no source). Left as it is: `startup.rs` writes `Server stopped ({served:?})`, a `Result` in `Debug` that no test reads. `SaveStoreError::reason()` is still used by `error_messages.rs`, for the text shown to the user.

| # | Increment | Red test | Files |
|---|---|---|---|

Constraints on batch G:
- **Serialization**: `ReadError` and `SaveStoreError` are written in the scan history file. Their serialized form must not move: only `Display` is added.
- **`ArchiveError`**: three variants wrap `SaveStoreError`, so `From` covers only one of them. The `map_err` calls to `CannotCreateFolder` and `MoveInterrupted` stay.

### Batch H: finishing touches

| # | Increment | Red test | Files |
|---|---|---|---|
| ~~H1~~ (dropped, user decision of 2026-12-11) | `\|` instead of `+` on bits (4 places); mutants `\|` → `^` excluded by `exclude_re` | none | `item.rs`, `bit_reader.rs`, `huffman.rs`, `.cargo/mutants.toml` |

H3 is done (2026-12-11): `unreachable_pub = "warn"` in `[workspace.lints.rust]`; 68 items narrowed to `pub(crate)` or `pub(super)` (`d2r-save` 9, `d2r-http` 24, `d2r-server` 2, `xtask` 33), nothing became dead, no `allow`.

H4 is done (2026-12-11), for the whole workspace: `cast_possible_truncation = "warn"` in `[workspace.lints.clippy]`. `d2r-save` had 18 truncating casts (not 40: the others widen, or change the sign): `BitReader::read_bits_u8::<COUNT>` and `read_bits_u16::<COUNT>` read at most 8 or 16 bits, the bound being checked at compile time, and return the value without a cast. The 8 casts of the other crates are replaced by conversions (`poison` of the describer computes in integers, the same result for every value a save can hold). One `#[expect]` remains, on `truncated_i32` of `json_settings_store.rs`: Rust has no safe conversion from a float to an integer. Not enabled: `cast_possible_wrap` and `cast_lossless` (the `read_bits(n)? as i32` of `item.rs`).

### Batch I: application facade in `d2r-app`

Done (2026-12-11). Added after the review against the hexagonal architecture (§ 9), it replaced batch C (histories without a channel).

- I1, I2: `RecordedScans` (`scan/recorded_scans.rs`) and `RecordedBackups` (`backup/recorded_backups.rs`) compose a use case and its history under their own `recording` lock: a run is in the history when the call that made it returns. A backup stays running until it is recorded, so a read never sees "not running" with the previous `lastRun`.
- I3a: the inbound ports are defined in `d2r_app::inbound` and stay separate traits, one per inbound adapter (`Application` with its command traits, `Jobs`, `TrayFacade`), so that each adapter only sees what it calls (choice of the orchestrator; the point was left open). `d2r-http/src/ports.rs` only keeps `ApiState`.
- I3b: `d2r_app::facade::AppFacade` implements every inbound port and composes the use cases; `d2r-server/src/services.rs` only chooses the real adapters (`ServerPorts`) and builds it.
- I4: the `mpsc` channels between the use cases and the histories, `record_received()` and `BackupService::is_running` are removed.
- I5: the counts and the revision of the status are built by `read_queries::snapshot_status`.

### Order and dependencies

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
- **Second scope** (user, 2026-12-11, once the first was done): the rest of the backlog, on `main`: batches D, E (E1 to E8), F1 to F3, G and H2 to H4, with up to five agents in parallel on independent increments, each in its own worktree.
- **Batch I**: the facade of `d2r-app` sequences "scan, then record the history" under its own lock, which keeps the order of the scans; `SaveLibrary` does not know the history. The inbound ports stay separate traits, one per inbound adapter (settled with I3a).
- **Batch G**: `thiserror`.
- **H1**: dropped. No mutant is excluded by pattern in `mutants.toml`; the `+` on bits stays (§ 8).
- **F6**: out of scope. **E9**: out of scope at first, then asked by the user on 2026-12-11 and done.

### Progress

| Batch | State |
|---|---|
| A | done (2026-12-11) |
| B | done (2026-12-11) |
| I | done (2026-12-11) |
| D | done (2026-12-11) |
| E | done (2026-12-11), E9 included |
| F1 to F3 | done (2026-12-11) |
| G | done (2026-12-11) |
| H | H2 to H4 done (2026-12-11); H1 dropped |
| F4, F5 | done (2026-12-11) |
