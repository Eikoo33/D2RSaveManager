# Refactoring backlog of the Rust backend

[← Index](../../llm.md)

> Refactorings of the Rust code (`backend/`), identified after step 9 of the [migration plan](../migration/migration-plan.md). They are code-quality work with no user-visible change, so they are kept here rather than in the [roadmap](../functional/roadmap.md) (user decision, 2026-12-10). **None is started.** Each one follows the usual rules when it is taken up: strict TDD, one increment at a time, `cargo xtask verify`, documents of its category updated, then the item is removed from this list.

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

**Proposal**: a `ScanObserver` port, or a closure, called directly by the library at the end of the scan. The same for the backups.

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
- `SettingsUpdate.language` is an `Option<String>` parsed in the use case: it is better parsed at the HTTP boundary.
- `Backup.daily_time` is a `String` parsed again by a regex at each call of `daily()`: storing the `TimeOfDay` is enough.
- The intervals are `i32` values where `0` means disabled, and `page` / `size` are signed `i32` values.
- `ScanTrigger`, `GitStatus` and `BackupTrigger` have a `name()` method that repeats by hand the `rename_all` of serde: two sources to keep in step.

## 6. Concurrency inconsistencies

- `AppSettings` calls `.lock().expect("settings")`, so it panics on a poisoned lock (`settings.rs`). Every other service uses `unwrap_or_else(PoisonError::into_inner)`.
- `ArchiveService` takes `&mut self` without mutating anything, only to force an external `Mutex` (`archive.rs`, line 124). `BackupService` meets the same need with an internal `exclusive: Mutex<()>`.

**Proposal**: `&self` and an internal lock everywhere.

## 7. Errors outside the `std::error::Error` ecosystem

`ReadError`, `SaveStoreError`, `ArchiveError`, `SettingsError` and `GitCallError` implement neither `Display` nor `Error`. So the logs format `reason: String` values by hand, and there are 48 `map_err` calls. `thiserror`, with an English text for the logs and `#[from]` conversions, would remove a good part of them, without touching the localized messages of `ToErrorReport`.

In the same file, `InvalidParameter`, a request parameter, lives in `d2r-app` although it is a notion of `d2r-http`.

## 8. Minor

- **Code bent for the mutants**:
  - `+` instead of `|` on bits, in four places;
  - `descendants` without an early exit.

  The idiom is `|`: exclude these mutants in the configuration of cargo-mutants instead.
- **`TempDir` twice**: `d2r-infra` and `d2r-server` each have their own, identical but for the prefix, although `tempfile` is already a test dependency.
- **Lints**: only `clippy::all` is enabled. `cast_possible_truncation` would be useful (40 `as` casts in `d2r-save`), and so would `unreachable_pub`.
- **Memory**: `ItemRecord` copies `owner_name`, `owner_class` and `folder` for each item; an `Arc<str>` would do if memory matters.
