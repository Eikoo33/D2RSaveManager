---
id: TASK-103
title: 'Study: break the dependency cycle between the modules of d2r-app'
status: Done
assignee: []
created_date: '2026-12-21T07:23:34Z'
updated_date: '2026-12-21T17:59:21Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies:
  - TASK-102
type: spike
ordinal: 111000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Why: a reading of the `crate::…` references of `backend/crates/d2r-app/src` on main (2026-12-21, tests left out, top-level modules) shows that the twelve domain modules form one single cycle: `archive`, `backup`, `collection`, `data`, `error_messages`, `export`, `favourites`, `history`, `item_move`, `models`, `scan`, `settings`. They hold about 15,000 of the 16,400 lines of code of the crate. Only small utility modules are outside (`time`, `save_store`, `page_size`, `saves_write_lock`, `error_chain`, `folder_opener`, `logs`), with `facade` and `inbound` above everything.

Consequences: no domain can leave the crate (Rust forbids cycles between crates), and a change in one domain may reach all the others.

Where the cycle seems to come from (to confirm):

| Link | Measure (files that cite) |
|---|---|
| `scan` cites what should depend on it | `scan` → `models` 8, `item_move` 5, `settings` 3, `history` 2, `backup` 1; twelve modules cite `scan` |
| `scan` and `item_move` cite each other | 5 one way, 4 the other |
| `models` (the API DTOs) mixes the domains | cites `scan`, `item_move`, `favourites`, `settings`, `error_messages`; cited by eleven modules |
| `error_messages` knows every domain and is cited back | by `item_move` and `models` |
| `backup` and `collection` cite each other | 2 and 1; TASK-86 adds to it |

Limits of that reading: it is textual, it does not say whether a link carries a simple type or logic, and no build time was measured.

Request of the user (2026-12-21): a study to break this cycle, once the facade is split (TASK-102). It is a study: its result is a proposal and follow-up tasks, not code.

Open questions, to ask the user when the task is launched:

1. Which milestone?
2. Is the goal only modules with clean borders inside `d2r-app`, or also the way to separate crates later?
3. Should a check keep the cycle from coming back (a test or a gate of `xtask verify` on the dependencies between modules)?
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open questions of the description are answered by the user and recorded in the notes
- [x] #2 The dependency graph between the modules of d2r-app is measured again after TASK-102 and after TASK-86, with for each link of the cycle what it carries (type, function, trait) and the items that cite it
- [x] #3 For each link to cut, the study names the way (shared type moved to a neutral module, port, DTO moved to its domain, dependency reversed), its cost and its risk
- [x] #4 The study gives the target graph, without cycle, and the order of the refactorings in small independent tasks
- [x] #5 The study says, with the build and mutation times measured, whether separate crates would bring something or not
- [x] #6 The user has chosen what is kept, and each refactoring kept is created as a Backlog task
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 The study is written in the task (tables) and shown to the user
- [x] #2 Each refactoring kept by the user is a Backlog task of its own, with its acceptance criteria
- [x] #3 No code changed by this task
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The goal is a code that is easy to maintain: modules with clear borders, a change that stays in its domain, files a person can read. Separate crates are not a goal in themselves | user |

| 2026-12-21 | Consequence for open question 2: the study aims at clean borders inside d2r-app first; separate crates are only looked at if they make the code easier to maintain | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | Goal: clean borders between the modules inside d2r-app; the study says for each cut whether it opens the way to a separate crate later. No crate is created by the follow-up tasks | user |
| 2026-12-21 | A check that keeps the cycle from coming back: the study compares the forms (test, gate of xtask verify) and their cost; the user decides on its proposal | user |
| 2026-12-21 | Milestone of the follow-up tasks: decided after the study, on its estimates | user |

Study (2026-12-21). Summary:

| Question | Answer |
|---|---|
| Is the cycle still there? | Yes. The same twelve modules form one strongly connected component: 48 links, 15,593 of the 19,170 code lines of the crate. |
| Where does it come from? | Not from one design flaw. It comes from about twenty small links, most of them a shared type or a port that lives in the wrong module. One link is structural: `error_messages` knows every domain. |
| Can it be broken without changing behaviour? | Yes. Nine moves (T1 to T9) leave no cycle. A simulation on the measured references confirms it. No move changes logic. Each one moves files, types or `impl` blocks. |
| Is every move needed? | Yes. Leaving out any of T1, T2, T3, T4, T5, T6, T7, T8 or T9 leaves a cycle (simulated one by one). |
| Do separate crates pay off? | Not for build times: an incremental build of d2r-app takes 1.3 s, of its tests 3.5 s. They would pay off for a full mutation run only, which is switched off today. The moves open the way anyway. |
| Check against a return | A gate of `cargo xtask verify` with a layers file and a ledger, added first. See section 6. |

Each link of the cycle (what it carries, who cites it):

The 48 links between the twelve modules. The column "In the target" names the task of section 4 that cuts or reverses the link. "kept" means the link goes downwards in the target graph. Paths are relative to the cited module. The full list with one line per citing file is in `out/edge_detail.md`.

| # | Link | Files that cite | What it carries (item, kind) | Nature | In the target |
|---|---|---|---|---|---|
| 1 | `archive` → `backup` | 1: `archive.rs` | `game_process::GameProbe` (trait) | port | cut: T2 |
| 2 | `archive` → `models` | 1: `archive.rs` | `archive::MoveResult` (struct) | data (DTO) | kept |
| 3 | `archive` → `scan` | 1: `archive.rs` | `library::SaveLibrary` (struct), `save_files::character_files` (fn), `save_files::eq_ignore_case` (fn), `save_files::exists` (fn), `save_files::file_name` (fn), `save_files::resolve_folder` (fn) | logic (library, file helpers) | kept; the file helpers leave with T1 |
| 4 | `backup` → `archive` | 1: `backup/restore.rs` | `Invalidate` (trait) | trait | kept, no longer in a cycle; removed by T10 (optional) |
| 5 | `backup` → `collection` | 2: `backup.rs`, `backup/collection_copies.rs` | `collection_service::SharedCollections` (struct), `collection_store::LoadedCollection` (enum), `copy_store::CollectionCopyStore` (trait), `dated_store::DatedCollectionStore` (trait), `dated_store::LoadedDatedCollection` (enum) | logic and ports | kept: backup is above collection |
| 6 | `backup` → `history` | 1: `backup/recorded_backups.rs` | `backup_history::BackupHistory` (struct), `backup_history::BackupRecord` (struct), `history_store::HistoryPageSize` (type), `history_store::HistoryStore` (trait), `history_store::RunPage` (struct) | logic and port | T6: the history of the backups moves into backup |
| 7 | `backup` → `models` | 2: `backup/copies.rs`, `backup/restore.rs` | `restore::BackupCopy` (struct), `restore::RestoreResult` (struct) | data (DTO) | kept |
| 8 | `backup` → `scan` | 5: `backup/copies.rs`, `backup/kept_copies.rs`, `backup/mode_files.rs`, `backup/older_copies.rs`, `backup/restore.rs` | `library::ScanSettings` (struct), `parse_cache::SaveCache` (struct), `save_files::character_files` (fn), `save_files::eq_ignore_case` (fn), `save_files::exists` (fn), `save_files::file_name` (fn), `save_files::is_archive_folder` (fn), `save_files::resolve_folder` (fn), `snapshot::Snapshot` (struct), `snapshot::quick_fingerprint` (fn), `snapshot::scan_saves` (fn) | logic | kept |
| 9 | `backup` → `settings` | 3: `backup.rs`, `backup/backup_scheduler.rs`, `backup/git_sync.rs` | `AppSettings` (struct), `TimeOfDay` (struct), `absolute` (fn), `default_git_message` (fn), `is_inside` (fn), `local_path` (fn), `settings_store::SettingsStore` (trait) | data, port, 4 functions | kept |
| 10 | `collection` → `backup` | 2: `collection/backup_copies.rs`, `collection/dated_service.rs` | `collection_copies::COPY_FILE` (const), `collection_copies::DATED_COPY_FILE` (const), `collection_copies::TROPHIES_COPY_FILE` (const), `copies::DatedFolder` (struct), `recorded_backups::ExclusiveWork` (enum), `restore::SET_ASIDE_DIR` (const) | data (4 constants, 1 struct, 1 enum) | cut: T7 |
| 11 | `collection` → `models` | 5: `collection/backup_copies.rs`, `collection/collection_service.rs`, `collection/collection_view.rs`, `collection/dated_restore.rs`, `collection/dated_service.rs` | `collection::CollectionBackup` (struct), `collection::CollectionCopy` (struct), `collection::CollectionEntry` (struct), `collection::CollectionGroup` (struct), `collection::CollectionRestored` (struct), `collection::CollectionState` (enum), `collection::CollectionView` (struct), `collection::DatedOutcome` (enum), `collection::EntryFind` (struct), `collection::EntryState` (enum), `collection::FindOrigin` (enum), `collection::OriginLabels` (struct), `collection::ProgressPoint` (struct), `collection::RecentFind` (struct), `dated_collections::DatedCollectionDeleted` (struct), `dated_collections::DatedCollectionState` (enum), `dated_collections::DatedCollectionSummary` (struct), `dated_collections::DatedCollections` (struct), `dated_collections::TrophyEntry` (struct), `sets_and_uniques::SetOwner` (struct) | data (DTO) | kept |
| 12 | `collection` → `scan` | 3: `collection/collection_service.rs`, `collection/collection_view.rs`, `collection/dated_service.rs` | `item_identities::ItemIdentities` (struct), `mode_entries::ModeEntries` (struct), `snapshot::Snapshot` (struct), `stash_scan::StashChronicle` (struct), `stash_scan::units` (fn) | logic (snapshot) | kept |
| 13 | `data` → `backup` | 1: `data/data_import.rs` | `recorded_backups::ExclusiveWork` (enum) | data (1 enum) | cut: T7 |
| 14 | `data` → `collection` | 2: `data/data_folder.rs`, `data/data_import.rs` | `backup_copies::set_aside_in_free_file` (fn), `collection_store::CollectionStore` (trait), `collection_store::LoadedCollection` (enum), `dated_collection::DatedCollection` (struct), `dated_restore::ChoiceRequired` (struct), `dated_restore::DatedChoice` (enum), `dated_restore::DatedDecision` (struct), `dated_restore::decide` (fn), `dated_restore::log_dated_outcome` (fn), `dated_restore::merged_trophies` (fn), `dated_store::LoadedDatedCollection` (enum), `mode_collection::Collection` (struct), `trophy::Trophy` (struct) | logic and ports | kept |
| 15 | `data` → `models` | 1: `data/data_import.rs` | `collection::CollectionState` (enum), `collection::DatedOutcome` (enum), `data::CurrentCollection` (struct), `data::DataImportInspection` (struct), `data::DataImportResult` (struct), `data::DatedImported` (struct), `data::HistoryKind` (enum), `data::ImportedCollection` (struct), `data::ImportedDatedCollection` (struct), `data::ImportedFavouriteList` (struct), `data::ImportedHistory` (struct), `data::ImportedTrophies` (struct), `data::TrophiesImported` (struct) | data (DTO) | kept |
| 16 | `error_messages` → `archive` | 1: `error_messages.rs` | `ArchiveError` (enum) | error enum, for its `impl ToErrorReport` | reversed: T8 |
| 17 | `error_messages` → `backup` | 3: `error_messages.rs`, `error_messages/dated_blocked.rs`, `error_messages/restore.rs` | `BackupError` (enum), `recorded_backups::ExclusiveWork` (enum), `restore_error::RestoreError` (enum) | error enums, for their `impl ToErrorReport` | reversed: T8 (and T7 for `ExclusiveWork`) |
| 18 | `error_messages` → `collection` | 2: `error_messages/collection.rs`, `error_messages/dated_blocked.rs` | `backup_copies::CollectionCopyError` (enum), `collection_service::CollectionError` (enum), `dated_service::DatedAction` (enum), `dated_service::DatedBlocked` (struct), `dated_service::DatedCollectionError` (enum) | error enums, for their `impl ToErrorReport` | reversed: T8 |
| 19 | `error_messages` → `data` | 1: `error_messages/data.rs` | `data_folder::UnreadableDataFile` (struct), `data_import::DataImportError` (enum) | error types, for their `impl ToErrorReport` | reversed: T8 |
| 20 | `error_messages` → `export` | 1: `error_messages.rs` | `table::ExportWriteError` (struct) | error struct, for its `impl ToErrorReport` | reversed: T8 |
| 21 | `error_messages` → `favourites` | 1: `error_messages/favourites.rs` | `favourites_service::FavouritesError` (enum) | error enum, for its `impl ToErrorReport` | reversed: T8 |
| 22 | `error_messages` → `item_move` | 2: `error_messages/buffer.rs`, `error_messages/item_move.rs` | `buffer::BufferError` (enum), `move_request::InvalidMoveRequest` (enum), `move_service::ItemMoveError` (enum), `move_service::RefusedSource` (enum), `move_service::Target` (enum), `save_rewrite::RewriteError` (enum) | error enums, for their `impl ToErrorReport` | reversed: T8 |
| 23 | `error_messages` → `models` | 1: `error_messages/item_move.rs` | `item_move::reserved_for_class` (fn) | logic (1 function that writes a text) | gone with T8 and T9: both ends land in item_move |
| 24 | `error_messages` → `scan` | 2: `error_messages.rs`, `error_messages/item_move.rs` | `SaveError` (enum), `read_queries::NotFound` (enum), `save_files::file_name` (fn) | error enums, 1 function | reversed: T8 (`NotFound`), T3 (`SaveError`), T1 (`file_name`) |
| 25 | `error_messages` → `settings` | 1: `error_messages.rs` | `SettingsError` (enum), `log_level::LogLevel` (enum) | error enum, 1 enum | reversed: T8 |
| 26 | `export` → `models` | 3: `export/grouping.rs`, `export/inventory.rs`, `export/rows.rs` | `export::ExportSheet` (struct), `items::ItemRecord` (struct) | data (DTO) | kept |
| 27 | `export` → `scan` | 1: `export/inventory.rs` | `snapshot::Snapshot` (struct) | logic (snapshot) | kept |
| 28 | `favourites` → `item_move` | 2: `favourites/favourite_items.rs`, `favourites/favourites_service.rs` | `buffer::BufferError` (enum), `buffer::BulkOutcome` (enum), `buffer::ScannedItem` (struct), `item_key::ItemKey` (enum) | data and logic (buffer) | kept: favourites is above item_move |
| 29 | `favourites` → `models` | 2: `favourites/favourite_items.rs`, `favourites/favourite_list.rs` | `favourites::BufferedFavourites` (struct), `favourites::FavouriteItem` (struct), `favourites::FavouriteListView` (struct), `favourites::FavouritesView` (struct), `items::ItemRecord` (struct), `items::OwnerKind` (enum) | data (DTO) | kept |
| 30 | `favourites` → `scan` | 1: `favourites/favourite_items.rs` | `item_keys::ItemKeys` (struct), `snapshot::Snapshot` (struct) | logic (snapshot, keys) | kept |
| 31 | `history` → `backup` | 1: `history/backup_history.rs` | `BackupRun` (struct) | data (1 struct kept in the file) | cut: T6 |
| 32 | `history` → `scan` | 1: `history/scan_history.rs` | `SaveError` (enum), `library::ScanRun` (struct), `library::ScanTrigger` (enum) | data and logic (the scan compared with the previous one) | cut: T6 |
| 33 | `item_move` → `archive` | 1: `item_move/move_service.rs` | `Invalidate` (trait) | trait | kept, no longer in a cycle; removed by T10 (optional) |
| 34 | `item_move` → `backup` | 2: `item_move/move_service.rs`, `item_move/move_service/series.rs` | `game_process::GameProbe` (trait) | port | cut: T2 |
| 35 | `item_move` → `error_messages` | 1: `item_move/move_log.rs` | `ErrorCode` (enum), `ToErrorReport` (trait) | trait and enum (the code written in the log) | kept: allowed once T8 is done |
| 36 | `item_move` → `scan` | 4: `item_move/buffer.rs`, `item_move/move_service.rs`, `item_move/move_service/series.rs`, `item_move/save_items.rs` | `MiscItems` (enum), `character_scan::description_level` (fn), `is_ignored` (fn), `item_keys::ItemKeys` (struct), `position` (fn), `save_files::character_files` (fn), `save_files::eq_ignore_case` (fn), `save_files::file_name` (fn), `save_files::is_archive_folder` (fn), `save_files::resolve_folder` (fn), `stash_scan::STASH_LEVEL` (const) | logic and data | kept: item_move is above scan |
| 37 | `models` → `error_messages` | 1: `models/item_move.rs` | `ErrorReport` (struct), `ToErrorReport` (trait) | data and trait | kept: allowed once T8 is done; the file moves with T9 |
| 38 | `models` → `favourites` | 1: `models/favourites.rs` | `favourite_list::StoredFavourite` (struct) | data (1 struct) | cut: T9 |
| 39 | `models` → `item_move` | 2: `models/buffer.rs`, `models/item_move.rs` | `buffer::BufferEntry` (struct), `buffer::BufferListing` (struct), `buffer::RemovalReason` (enum), `buffer::RemovedReference` (struct), `move_service::Destination` (struct), `move_service::ItemMoveError` (enum), `move_service::MovePreview` (struct), `move_service::Target` (enum), `move_service::grid_location` (fn), `reference_key::reference_key` (fn) | data and logic (domain result turned into its DTO) | cut: T9 |
| 40 | `models` → `scan` | 1: `models/saves.rs` | `SaveError` (enum) | data (1 enum) | cut: T3 |
| 41 | `models` → `settings` | 1: `models/logs.rs` | `log_level::LogLevel` (enum) | data (1 enum) | kept: settings is below models |
| 42 | `scan` → `backup` | 1: `scan/scan_scheduler.rs` | `game_process::GameProbe` (trait) | port | cut: T2 |
| 43 | `scan` → `collection` | 1: `scan/item_identities.rs` | `dated_collection::SeenItem` (struct), `item_identity::ItemIdentity` (enum) | data (1 enum, 1 struct) | cut: T5 |
| 44 | `scan` → `history` | 2: `scan/recorded_scans.rs`, `scan/scan_scheduler.rs` | `history_store::HistoryPageSize` (type), `history_store::HistoryStore` (trait), `history_store::RunPage` (struct), `scan_history::ScanHistory` (struct), `scan_history::ScanRecord` (struct) | logic and port | T6: the history of the scans moves into scan |
| 45 | `scan` → `item_move` | 6: `scan.rs`, `scan/cached_read.rs`, `scan/homonyms.rs`, `scan/item_identities.rs`, `scan/item_keys.rs`, `scan/snapshot.rs` | `item_id::ItemId` (struct), `item_id::OwnerId` (struct), `item_key::ItemKey` (enum), `save_items::NumberedItem` (struct), `save_items::character_items` (fn), `save_items::stash_items` (fn) | data (3 types) and logic (numbering of the items) | cut: T4 |
| 46 | `scan` → `models` | 8: `scan.rs`, `scan/character_scan.rs`, `scan/homonyms.rs`, `scan/item_search.rs`, `scan/read_queries.rs`, `scan/search_index.rs`, `scan/snapshot.rs`, `scan/stash_scan.rs` | `items::ContentHash` (struct), `items::Facet` (struct), `items::ItemGroup` (struct), `items::ItemPage` (struct), `items::ItemRecord` (struct), `items::OwnerKind` (enum), `quests::QuestAct` (struct), `saves::CarryConflict` (struct), `saves::CharacterDetail` (struct), `saves::CharacterExperience` (struct), `saves::CharacterInfo` (struct), `saves::FolderInfo` (struct), `saves::MercenaryInfo` (struct), `saves::OccupiedCells` (struct), `saves::StashDetail` (struct), `saves::StashInfo` (struct), `sets_and_uniques::RunewordInfo` (struct), `sets_and_uniques::SetInfo` (struct), `sets_and_uniques::SetMember` (struct), `sets_and_uniques::SetOwner` (struct), `sets_and_uniques::UniqueInfo` (struct), `skills::SkillNames` (struct), `skills::SkillTrees` (struct), `statistics::CharacterStats` (struct), `statistics::DamageLine` (struct), `statistics::MercenaryDefense` (struct), `statistics::MercenaryStats` (struct), `statistics::SourceNames` (struct), `statistics::StatBreakdown` (struct) | data (the DTOs the scan fills) | kept |
| 47 | `scan` → `settings` | 3: `scan.rs`, `scan/library.rs`, `scan/scan_scheduler.rs` | `AppSettings` (struct), `Settings` (struct), `SettingsError` (enum), `SettingsUpdate` (struct), `VersionedSettings` (struct), `settings_store::SettingsStore` (trait) | data and port | kept |
| 48 | `settings` → `scan` | 1: `settings.rs` | `save_files::eq_ignore_case` (fn) | logic (1 function) | cut: T1 |

### What the table shows

| Finding | Links |
|---|---|
| A port lives in a domain that others must then cite | `GameProbe` in `backup::game_process`: cited by `scan`, `archive`, `item_move` (links 1, 34, 42) |
| Small helpers live in `scan` and pull everyone to it | `scan::save_files` (56 code lines, it only cites `save_store`): cited by `archive`, `backup`, `item_move`, `error_messages`, `settings` (link 48 is one function, `eq_ignore_case`) |
| Identity types of the items live in `item_move`, but `scan` builds them | `ItemId`, `OwnerId`, `ItemKey`, and the numbering of the items of a save (`NumberedItem`, `character_items`, `stash_items`): link 45 |
| Two types of `collection` are filled by `scan` | `ItemIdentity`, `SeenItem`: link 43 |
| `history` sits between two halves of `scan` and of `backup` | `ScanHistory::record` reads a `ScanRun` (link 32); `scan/recorded_scans.rs` and `scan/scan_scheduler.rs` use `ScanHistory` and `HistoryStore` (link 44). Same shape for `backup` (links 6, 31) |
| Data shared by several domains is defined in `backup` | `ExclusiveWork`, `DatedFolder`, `SET_ASIDE_DIR`, the three names of the collection copies: links 10, 13 |
| `error_messages` cites every domain, and two modules cite it back | It holds the `impl ToErrorReport` of each domain error (links 16 to 25). `item_move/move_log.rs` and `models/item_move.rs` use the trait (links 35, 37) |
| `models` is two things | Fourteen files are plain DTOs that the domains fill. Three files turn a domain result into its DTO and cite the domain: `models/buffer.rs`, `models/item_move.rs`, `models/favourites.rs` (links 38, 39). One DTO holds `scan::SaveError` (link 40) |

The cuts:

| Task | Link cut | Way | What moves | Citing files (d2r-app / other crates) | Risk | Opens a crate? |
|---|---|---|---|---|---|---|
| T1 | `settings` → `scan` | shared helpers moved to a neutral module | `scan/save_files.rs` (326 lines, tests included) becomes the root module `save_files` | 18 / 2 | Public path changes: d2r-server uses `save_files::case_key`, the tests of d2r-infra use `character_files` and `is_archive_folder`. One line of `tools/groma-accepted.txt` names `scan/save_files.rs` | Yes: it belongs to a base crate with `save_store` |
| T2 | `scan` → `backup`, `archive` → `backup`, `item_move` → `backup` | port moved to a neutral module | `backup/game_process.rs` (136 lines: `GameProbe`, `GameProcess`) becomes the root module `game_process` | 11 / 9 | Public path changes in d2r-infra and d2r-server (`GameProbe`). The file logs nothing, so no log category changes | Yes: a port of the base crate |
| T3 | `models` → `scan` | shared type moved to a neutral module | `SaveError` and its `impl Serialize` (`scan.rs`) go to `save_store.rs`. It is `Store(SaveStoreError)` or `Format(ReadError)` | 7 / 4 | Public path changes: d2r-http uses `scan::SaveError`. The JSON written is the same code | Yes |
| T4 | `scan` → `item_move` | types moved to the domain that builds them; one file split | `item_move/item_id.rs` (135 lines) and `item_move/item_key.rs` (192) go to `scan/`. `item_move/save_items.rs` (389) is split: `Origin`, `NumberedItem`, `character_items`, `stash_items`, `numbered` and `listed` go to `scan/`; `owner_file`, `OwnerFileError`, `is_stash` stay; `NumberedItem::movable` becomes a function of `item_move`, because it returns `RefusedSource` | about 45 / 17 | Public path changes: d2r-http uses `ItemId`, `OwnerId`, `ItemKey`. The procedures cite `save_items` 19 times. `NumberedItem` and the two functions are `pub(crate)` today and stay so | Yes: `scan` no longer needs `item_move` |
| T5 | `scan` → `collection` | types moved to the domain that builds them | `collection/item_identity.rs` (138 lines) goes to `scan/`. `SeenItem` (`collection/dated_collection.rs`) goes to `scan/item_identities.rs` | 14 / 1 | Public path changes: d2r-infra uses `ItemIdentity` in the collection store. The text form of an identity (`id:…`, `content:…`) is the same code | Yes: `scan` no longer needs `collection` |
| T6 | `history` → `scan`, `history` → `backup` | module split, each history goes to its domain; port made generic or split | `history/scan_history.rs` (810 lines) goes to `scan/`, `history/backup_history.rs` (278) to `backup/`. `history` keeps `guarded.rs`, `RunPage`, `HistoryPageSize`, `page_of`. `HistoryStore` names both data types today, so it becomes either one generic port `HistoryStore<T>` or two ports | about 20 / 9 | The widest cut. Touches `JsonHistoryStore` (d2r-infra, 248 lines), `FakeHistoryStore`, `Ports::Histories` of `facade.rs`, and 5 files of d2r-http. The two moved log lines (one in each file; the one of `guarded.rs` stays) would change category from `history` to `scan` / `backup`: two rows must be added to `CATEGORIES`, before the rows of `scan` and `backup`. One line of `tools/groma-accepted.txt` names both files | Yes, with the generic port in the base crate |
| T7 | `collection` → `backup`, `data` → `backup` | shared data moved down | `ExclusiveWork` (`backup/recorded_backups.rs`) goes to a new root module. `COPY_FILE`, `DATED_COPY_FILE`, `TROPHIES_COPY_FILE` (`backup/collection_copies.rs`) go to `collection::copy_store`. `DatedFolder` (`backup/copies.rs`) and `SET_ASIDE_DIR` (`backup/restore.rs`) go to a new root module | 15 / 1 | Low. Only the tests of d2r-http use `ExclusiveWork` from outside. `SET_ASIDE_DIR` is `pub(crate)` | Yes: `collection` no longer needs `backup` |
| T8 | `error_messages` → nine domains and `models` | dependency reversed | `error_messages.rs` keeps `ErrorCode`, `ErrorReport`, `ToErrorReport`, `NoCharacterSelected`, `read_error_message`, `save_error_message` and its helpers. Each `impl ToErrorReport for <error>` goes to the domain of the error: the seven files of `error_messages/` (2,525 lines) and five `impl` blocks of `error_messages.rs` with their tests | about 20 / 0 | No public path changes: d2r-http only uses the items that stay. The helpers (`bad_request`, `io_error`, `not_found`, `error`, `owned`, `store_message`) become `pub(crate)`. The procedures cite `error_messages` 14 times. Needs T3 first, otherwise `error_messages` still cites `scan` for `SaveError` | Yes, and it is required: with crates, an `impl` must be in the crate of the trait or of the type |
| T9 | `models` → `item_move`, `models` → `favourites` | DTO moved to its domain | `models/buffer.rs` (397 lines) and `models/item_move.rs` (683) go to `item_move/`. `models/favourites.rs` (175) goes to `favourites/` | 8 / 6 | Public path changes in d2r-http (`BufferView`, `MoveAnswer`, `SeriesAnswer`, `SeriesItemAnswer`, `FavouritesView`, `BufferedFavourites`, `FavouritesBufferResult`) | Yes for `item_move` and `favourites`. `models` stays a shared module below the domains |
| Task | Why | What moves | Size |
|---|---|---|---|
| T10 | `backup/restore.rs` and `item_move/move_service.rs` cite `archive` for the trait `Invalidate` only. Its one real `impl` is for `SaveLibrary` | `Invalidate` and its three `impl` blocks (`archive.rs`) go to `scan::library`. 3 citing files, none outside | S |
| T11 | After T9, `models` still holds the DTOs of every domain. A change of a DTO of `collection` touches `models` and `collection` | The fourteen files left go to their domains (`items`, `saves`, `quests`, `skills`, `statistics`, `sets_and_uniques` to `scan`; `collection`, `dated_collections` to `collection`; and so on). `models` disappears. 59 files of d2r-app and 27 of the other crates cite `models::` (194 places). The documentation names `models` about 40 times | L |

Target layers after the cuts (a module cites only lower layers; * new root module):

| Layer | Modules |
|---|---|
| 0 | `time`, `page_size`, `error_chain`, `saves_write_lock`, `folder_opener`, `exclusive_work`*, `storage_layout`* (`DatedFolder`, `SET_ASIDE_DIR`) |
| 1 | `save_store` (with `SaveError`), `game_process`*, `history` (generic part) |
| 2 | `save_files`*, `error_messages` (codes, report, trait) |
| 3 | `settings` |
| 4 | `models` |
| 5 | `scan` (with the identities of the items and the history of the scans), `logs` |
| 6 | `archive`, `collection`, `export` |
| 7 | `item_move`, `backup` (with the history of the backups), `data` |
| 8 | `favourites` |
| 9 | `inbound` |
| 10 | `facade` |

Size of the cycle left after each step:

| Tasks done | Size of the cycle left |
|---|---|
| none | 12 modules |
| T1, T2, T3, T5, T7 | 11 (`settings` is out) |
| + T4, T6 | 10 (`history` is out) |
| + T8 | 5: `archive`, `favourites`, `item_move`, `models`, `scan` |
| + T9 | none |

Separate crates:

### Build times

Measured on this machine (32 logical cores), dev and test profiles, in a separate target folder so that no other build was disturbed. Only file dates were touched. The incremental measures of d2r-app alone were run three times, those of the whole workspace twice. One run that waited on a lock was discarded. Another build ran on the machine during some measures: the 7.0 s of the workspace line had nine foreign `rustc` processes at its start; the lines of d2r-app alone had none.

| Measure | Time |
|---|---|
| d2r-app alone, after `cargo clean -p d2r-app`, dev | 5.0 s |
| d2r-app, incremental, one file touched (`export/rows.rs`, `history/scan_history.rs`, `scan.rs`, `models/items.rs`), dev | 1.2 to 1.7 s, the same for every file |
| Whole workspace, incremental, one file of d2r-app touched, dev (d2r-app and the five crates above it) | 4.8 to 7.0 s |
| Tests of d2r-app (`test --lib --no-run`), after `clean -p` | 13.4 s |
| Tests of d2r-app, incremental, one file touched | 3.3 to 3.8 s |
| Tests of the whole workspace (`test --workspace --no-run`), incremental, one file of d2r-app touched | 9.4 to 10.6 s |
| CI, job `cargo xtask verify --without-mutants` (run 50854849963) | 7 min 46 s in all; the 1,452 unit tests of d2r-app run in 5.6 s, its two integration tests in 2.0 s |

Reading:

- An incremental build of d2r-app costs 1.3 s whatever the file. A crate per domain cannot win more than that second.
- Most of the wait is above d2r-app: 3.5 to 5.7 s for the five crates that depend on it. Splitting d2r-app does not shorten it. A change in a low crate would still rebuild every crate above.
- The test profile is 3.5 s. Tests are 74% of the lines of the crate.

### Mutations

How `xtask` runs them (`xtask/src/verify.rs`, `shards.rs`, `.cargo/mutants.toml`):

- `cargo mutants --workspace --jobs 2`, profile `mutants` (the test profile without debug information).
- On the CI: four shards, `--shard k/4 --sharding round-robin`, gathered by `mutants-check`.
- cargo-mutants builds and runs the tests of the package of the mutant only. The logs of the local run of 2026-12-09 show it (`backend/target/mutants.out/log/`): `cargo.exe test --no-run --verbose --package=d2r-app@0.17.0`. A mutant of d2r-app pays the build and the tests of all of d2r-app.
- `xtask` keeps no timing data. The full run is off since 2026-12-10.

Data found:

| Source | Figures |
|---|---|
| `cargo mutants --workspace --list` today | 5,890 mutants; d2r-app 2,361 (40%), d2r-core 1,604, d2r-save 572, d2r-http 455, d2r-infra 358, xtask 298, d2r-server 162, d2r-replay 80 |
| Last CI runs with mutations (2026-12-09) | 928 mutants: 50 runner-minutes over four shards. 2,166 mutants: 150 runner-minutes |
| `backend/target/mutants.out/outcomes.json` (local run, 2026-12-09, 951 mutants) | per mutant: 1.1 to 1.3 s of build and 0.1 to 0.3 s of tests for d2r-save and d2r-core. d2r-app had 46 mutants then |
| Incremental test build in the `mutants` profile, measured today | d2r-app 3.2 to 4.0 s; d2r-save 1.0 to 1.3 s; d2r-core 2.0 s; d2r-http 3.6 s |

The first run after the warm-up was left out of these ranges (16.1 s for d2r-app, 11.2 s for d2r-http). The measure for d2r-save today (1.0 to 1.3 s) matches the 1.1 s of the real run of 2026-12-09. So the incremental build is a fair stand-in for the build of one mutant.

Estimate, not a measure:

| Case | Build per mutant of d2r-app (this machine) | 2,361 mutants, build only, one at a time |
|---|---|---|
| Today, one crate | about 3.6 s | about 2 h 20 |
| Six domain crates, each the size of d2r-save or d2r-core | 1 to 2 s | 40 min to 1 h 20 |

- The tests add to both lines. They were not timed on this machine. On the CI, the tests of d2r-app take 7.6 s per run; a domain crate would run a part of them.
- On the CI, the two runs of 2026-12-09 give 3 to 5 s of runner time per mutant for crates that were much smaller. A full run today is several times the 150 minutes of that day. No exact figure can be given without running it.
- Separate crates would cut the mutation time of d2r-app by about half to two thirds. This is the only measurable gain.

A risk of crates for the mutations: a mutant of `scan` would be judged by the tests of the `scan` crate only. Today the tests of `facade` and `tests/golden_api.rs` also judge it. Some mutants caught today could survive. How many is not known.

### What still stands in the way of crates after T1 to T9

| Obstacle | Measure |
|---|---|
| Items that are `pub(crate)` and cited from another top-level module | 19 items would become `pub` (9 in `scan`, 4 in `item_move`, 2 in `settings`). `pub(crate)` methods are not counted |
| `testing` | one module holds the fakes of every domain (19 files); it would be split or become a crate of its own |
| The tests of `facade` and `tests/golden_api.rs` | they cross every domain; they stay in the top crate |
| `impl` of a foreign trait for a foreign type | none found once T8 is done |

### Conclusion

- Build times do not justify crates: 1.3 s and 3.5 s.
- Mutations would gain, but the full run is off, and `--in-diff` already limits a local run to the change.
- The moves T1 to T9 are worth doing for the borders alone. They also remove what forbids crates. The decision on crates can wait until the full mutation run comes back.

Not established:

1. Dependencies that name no path are not seen by the script. Only a real split into crates would prove the graph.
2. The mutation times are estimates. No current run exists. The tests of d2r-app were not timed on this machine: every test run goes through the runners, so the CI log was used.
3. How many mutants are caught today only by tests of another module is not known.
4. cargo-modules was not installed nor tried.
5. `pub(crate)` methods cited across modules were not counted, only free items and types.
6. The sizes S, M, L are estimates from line and file counts, not from a trial.
7. The simulation of T8 assumes that the core of `error_messages` cites only `save_store`, d2r-core and d2r-save once the `impl` blocks are gone. This follows from the `use` lines of `error_messages.rs`, but was not compiled.

Decisions of the user after the study (2026-12-21, through the question dialog):

| # | Question | Decision | By |
| --- | --- | --- | --- |
| 1 | Which cuts | All nine, T1 to T9 | user |
| 2 | history (T6) | Each history in its domain, one generic port HistoryStore<T> | user |
| 3 | Log category of the moved history lines | Kept as history (two rows added to CATEGORIES) | user, with the choice of T6 |
| 4 | error_messages (T8) | Each domain holds the impl ToErrorReport of its errors | user |
| 5 | models | T9, then every DTO to its domain and models disappears (T11); the study recommended T9 only | user |
| 6 | Invalidate (T10) | Done | user |
| 7 | Names of the new root modules | save_files, game_process, exclusive_work, storage_layout | user |
| 8 | The check | Gate of xtask verify with a layers file and a ledger, added first | user |
| 9 | Ledger of the gate | Approved as a whole; its starting lines are shown to the user when the gate task starts | user |
| 10 | tools/groma-accepted.txt | The path of the two lines is changed by the tasks that move the files (T1, T6) | user |
| 11 | Crates | None now; looked at again when the full mutation run comes back | user |
| 12 | Milestone | 1.8 | user |

Tasks created:

| Study | Task | Title | Depends on |
| --- | --- | --- | --- |
| T12 | TASK-132 | Gate on the layers of the modules of d2r-app | - |
| T1 | TASK-133 | save_files becomes a root module of d2r-app | TASK-132 |
| T2 | TASK-134 | The port of the game process becomes a root module of d2r-app | TASK-132 |
| T3 | TASK-135 | SaveError moves next to SaveStoreError | TASK-132 |
| T5 | TASK-136 | The identity of an item moves to scan | TASK-132 |
| T7 | TASK-137 | The data shared with backup move below the domains | TASK-132 |
| T4 | TASK-138 | The ids and the numbering of the items move to scan | TASK-132 |
| T6 | TASK-139 | Each history moves to its domain, behind one generic port | TASK-132 |
| T8 | TASK-140 | Each domain reports its own errors | TASK-132, TASK-135 |
| T9 | TASK-141 | The views of the move, the buffer and the favourites move to their domains | TASK-132 |
| T10 | TASK-142 | Invalidate moves to scan::library | TASK-132 |
| T11 | TASK-143 | The DTOs of the API move to their domains and models disappears | TASK-132, TASK-141 |

The working scripts of the study (module graph, simulation) were temporary files and are not kept.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Study done. The twelve domain modules of d2r-app still form one cycle of 48 links, made of about twenty small links. Nine moves of code remove it without changing behaviour, and a gate of xtask verify keeps it from coming back. Separate crates do not pay off today. The user kept the nine moves, the gate, the move of Invalidate and the move of every DTO to its domain: TASK-132 to TASK-143, in release 1.8. No code changed, so there is no merge commit.
<!-- SECTION:FINAL_SUMMARY:END -->
