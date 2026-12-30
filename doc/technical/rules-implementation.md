# Implementation of the business rules

[← Index](../../llm.md)

Where each rule of [business-rules.md](../functional/business-rules.md) and of [calculation-engine.md](../functional/calculation-engine.md) is realised: crates, modules, functions, types, fields and codes of the API. The rule itself, its source in the game and what was checked in the game stay in these two documents. The sections carry the titles of the rules.

## Archiving

- **Game running** ([`RG-ARC-04`](../functional/functional-specification.md#rg-arc-04)): `GameProcess` reads the Windows process list through `sysinfo`. The move is made anyway when `force` is used.

## Archive folders

| Crate | Module or function | What it does |
|---|---|---|
| `d2r-core` | `save_files::validate_folder_name` | checks the name of an archive folder: a Windows-compatible name, none reserved |
| `d2r-app` | `archive` `ArchiveService::create_folder` / `delete_folder` | create an archive folder, and delete it only when empty |

## Miscellaneous items

Feature "hidden consumables". Requirement: [`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01).

| Rule | Crate | Module, type or field | What it does |
|---|---|---|---|
| Which items | `d2r-game-data` | `codec_tables` `ItemBase.misc_item` | true for a miscellaneous item, computed from `MISC_ITEM_TYPES` (the eight type codes) and `REAL_QUEST_ITEMS` (the 14 base codes) |
| Setting | | [`showMiscItems`](configuration.md#showmiscitems) | the setting "Show miscellaneous items in the item lists" |
| Setting | `d2r-app` | `scan::MiscItems::Hidden` / `MiscItems::Listed` | the setting as the scan reads it: off, on |
| Hiding | `d2r-app` | `scan::is_hidden` | keeps them out of `items`, of the search index, of the counts and of the export |
| Cells | | `hiddenCells` of `CharacterDetail` and `StashDetail` | the cells the hidden items take |
| Served for the layouts | `d2r-app` | `scan::character_scan` | serves the hidden items of the grids and of the equipment of the character only |
| Served for the layouts | | `CharacterDetail.hiddenItems` | the hidden items of the grids and of the equipment of a character, as full records |
| Served for the layouts | | `StashDetail.hiddenItems` / `hiddenCells` | those of the normal tabs of a shared stash |

- The hidden items of the belt, of the cursor, stored elsewhere, of a corpse and of the materials tab are not served.
- The setting is an input of the scan, like the languages. It enters the fingerprint of the scan, so a change of the setting runs the scan again.

## Inventory export

| Crate | Module | What it does |
|---|---|---|
| `d2r-app` | `export` | the export of the inventory: every indexed item, sorted into sheets |

- The export reads the items of the snapshot, so the hidden items are left out while the setting [`showMiscItems`](configuration.md#showmiscitems) hides them.
- `Sheet::of` gives the sheet of an item. It gives none for the potions (category `Potion`) and the throwing potions (`ItemBase.throwing_potion`): they are never exported.

## Item move

The code of the item move lies in three crates, from the use case down to the bytes of the save. The move dialog of the front end completes it.

| Crate or folder | Module | What it does |
|---|---|---|
| `d2r-app` | `item_move::move_service` | the use case: the preview (is the move possible, with which warnings, nothing written) and the execution (graft, read-back, rewrite) |
| `d2r-app` | `item_move::move_service::series` | the preview of a series (`MoveService::preview_series`), and `repack`, which runs the bounded search of the packing |
| `d2r-app` | `item_move::buffer` | the buffer of the items to move (`BufferService`): add an item, list the references, remove one, empty the buffer |
| `d2r-app` | `item_move::save_rewrite` | the rewrite of one or two save files, all or nothing, after a `.bak` copy of each (`rewrite_saves`) |
| `d2r-app` | `saves_write_lock` | `SavesWriteLock`, the lock of the writes of the saves |
| `d2r-core` | `placement` | the free space of a grid (whether an item fits on a cell, and the first free place in the game's order), and the body slots |
| `d2r-core` | `move_buffer` | what a reference of the buffer records, and how it finds its item again in the saves |
| `d2r-core` | `placement::packing::pack` | the bounded search of a place for a series, when an item still gets [`NO_ROOM`](api.md#no-room) |
| `d2r-core` | `move_buffer::ItemReference` | a reference of the buffer: file, list, byte range, 32-bit identifier, fingerprint, name |
| `d2r-core` | `move_buffer::content_hash` | the fingerprint of an item, served as `contentHash` |
| `d2r-save` | `item_position` | the change of the position of an item in its bytes, nothing else |
| `d2r-save` | `graft` | an item cut out of, or inserted into, a character file (`.d2s`): count of the list, size of the file and checksum corrected |
| `d2r-save` | `stash_graft` | the same for a tab of a shared stash (`.d2i`): count of the list and size of the tab corrected |
| `frontend/src/components/common/item-move` | `ItemMoveDialog.vue` | the "Move to…" dialog; `inPlacingOrder` sorts a series in its placing order |

### Item id

Backlog task TASK-49.

- `d2r-save` `Item::identifier` reads the 32 bits.
- `d2r-app` `scan::item_key::ItemKey` is the item id of the API.
- `scan::item_keys::ItemKeys` gives the ids of a scan.
- The facade resolves an id through the snapshot of the last scan.

How an item id is written in the API (`ItemRecord.id`):

| Case | Id |
| --- | --- |
| an identifier held once in the scanned saves | the identifier, in 8 hexadecimal digits: `1a2b3c4d` |
| several items of the saves of the scan hold the same identifier (a duplicated item) | each copy is `<folder>/<name>#<identifier>` |
| its own save holds it twice | `<folder>/<name>#<n>` (its order number) |
| a compact item, which has no identifier | it keeps `<folder>/<name>#<n>` |

The order number `n` counts every item of the file, hidden items included.

### Compact items

- Moving out of its own save: [`COMPACT_ITEM_STAYS_IN_FILE`](api.md#compact-item-stays-in-file), `move_service::check_compact`.
- Into the buffer: [`COMPACT_ITEM_NOT_BUFFERABLE`](api.md#compact-item-not-bufferable).

### Check order

`MoveService::plan` makes the checks, in the order of the business rules. The execution (`MoveService::execute`) compares the fingerprint with the `contentHash` sent by the interface.

### Refusals and their API codes

The messages are in the interface language. Warnings never refuse a move in the API. Details of the contract: [api.md](api.md#item-move).

| Code | Status | Cause | Requirement |
| --- | --- | --- | --- |
| [`GAME_RUNNING`](api.md#game-running) | 409 | D2R.exe runs: every preview and move, never forced | [`RG-DEP-10`](../functional/functional-specification.md#rg-dep-10) |
| [`SOURCE_NOT_ALLOWED`](api.md#source-not-allowed) | 409 | belt, cursor, ground, stored elsewhere, corpse, iron golem, stack of the materials tab | [`RG-DEP-03`](../functional/functional-specification.md#rg-dep-03) |
| [`CUBE_LEAVES_CHARACTER`](api.md#cube-leaves-character) | 409 | the Horadric Cube goes to another character or to a shared stash | [`RG-DEP-01`](../functional/functional-specification.md#rg-dep-01) |
| [`CUBE_INTO_ITSELF`](api.md#cube-into-itself) | 409 | the Horadric Cube goes into the cube | [`RG-DEP-01`](../functional/functional-specification.md#rg-dep-01) |
| [`HIDDEN_ITEM_TO_SHARED_STASH`](api.md#hidden-item-to-shared-stash) | 409 | a hidden item goes to a shared stash | [`RG-DEP-18`](../functional/functional-specification.md#rg-dep-18) |
| [`HIDDEN_ITEM_NOT_BUFFERABLE`](api.md#hidden-item-not-bufferable) | 409 | a hidden item put in the buffer | [`RG-DEP-18`](../functional/functional-specification.md#rg-dep-18) |
| [`COMPACT_ITEM_STAYS_IN_FILE`](api.md#compact-item-stays-in-file) | 409 | a compact item goes to another save | [`RG-DEP-19`](../functional/functional-specification.md#rg-dep-19) |
| [`COMPACT_ITEM_NOT_BUFFERABLE`](api.md#compact-item-not-bufferable) | 409 | a compact item put in the buffer | [`RG-DEP-19`](../functional/functional-specification.md#rg-dep-19) |
| [`VERSION_MISMATCH`](api.md#version-mismatch) | 409 | the two saves are of different versions | [`RG-DEP-09`](../functional/functional-specification.md#rg-dep-09) |
| [`NO_CUBE`](api.md#no-cube) | 409 | a move into the cube of a character that has none | [`RG-DEP-04`](../functional/functional-specification.md#rg-dep-04) |
| [`UNIQUE_CHARM_ALREADY_IN_INVENTORY`](api.md#unique-charm-already-in-inventory) | 409 | the inventory already holds a unique of the same `carry1` group | [`RG-DEP-02`](../functional/functional-specification.md#rg-dep-02) |
| [`UNKNOWN_SIZE`](api.md#unknown-size) | 409 | the size of the item is unknown | [`RG-DEP-05`](../functional/functional-specification.md#rg-dep-05) |
| [`NO_ROOM`](api.md#no-room) | 409 | no free place for the item in the grid | [`RG-DEP-05`](../functional/functional-specification.md#rg-dep-05) |
| [`CELL_REFUSED`](api.md#cell-refused) | 409 | the item does not fit on the chosen cell | [`RG-DEP-05`](../functional/functional-specification.md#rg-dep-05) |
| [`EQUIP_REFUSED`](api.md#equip-refused) | 409 | the slot or the wearer does not take the item | [`RG-DEP-06`](../functional/functional-specification.md#rg-dep-06), [`RG-DEP-07`](../functional/functional-specification.md#rg-dep-07) |
| [`ITEM_CHANGED`](api.md#item-changed) | 409 | the item changed since it was shown (fingerprint), or, for the buffer, since the last scan (game identifier) | [`RG-DEP-11`](../functional/functional-specification.md#rg-dep-11) |
| [`ALREADY_IN_BUFFER`](api.md#already-in-buffer) | 409 | the item is already in the buffer | [`RG-DEP-15`](../functional/functional-specification.md#rg-dep-15) |
| [`SAVE_UNREADABLE`](api.md#save-unreadable) | 409 | a save cannot be read entirely | [`RG-DEP-16`](../functional/functional-specification.md#rg-dep-16) |
| [`NOT_FOUND`](api.md#not-found) | 404 | owner, item, stash tab, archive folder | |
| [`BAD_REQUEST`](api.md#bad-request) | 400 | a place the save does not have, a slot for a grid, a cell for a slot, an empty series, a malformed identifier | |
| [`MOVE_FAILED`](api.md#move-failed) | 500 | graft impossible or read-back check failed, nothing written | [`RG-DEP-13`](../functional/functional-specification.md#rg-dep-13) |
| [`IO_ERROR`](api.md#io-error) | 500 | the rewrite failed, and the saves are put back | [`RG-DEP-13`](../functional/functional-specification.md#rg-dep-13) |

The codes from [`GAME_RUNNING`](api.md#game-running) to [`SAVE_UNREADABLE`](api.md#save-unreadable) are all 409.

### All or nothing and read-back

| Step | Where |
|---|---|
| the read-back of each rewritten save, before any write | `MoveService::execute` (a failure is [`MOVE_FAILED`](api.md#move-failed)) |
| the `.bak` copies, the `.tmp` files, the renames, the saves put back after a failed rename | `item_move::save_rewrite::rewrite_saves` (a failure is [`IO_ERROR`](api.md#io-error)) |
| the snapshot of the saves dropped after the rewrite, even a failed one | `MoveService::execute` invalidates the library (`SaveLibrary`) |

### One write at a time

`SavesWriteLock` (`d2r-app` `saves_write_lock`) is shared by:

| Writer | Held |
|---|---|
| the move | the execution |
| the archiving | each of its operations |
| the restore | from its first check to its last write |
| the backup | around the copy of the files |
| the git commit (`d2r-app` `backup::git_sync`) | from `git add` to `git rev-parse --short HEAD`, which reads the commit created |

### Series

- The preview of a series is the route `POST /api/items/move/preview-series` ([api.md](api.md#item-move)).
- The interface finds each item of the series again by its `contentHash` after the previous move.

### Undo of a drop

The undo has no route of its own. It is a second `POST /items/move`.

| Module of `frontend/src` | What it does |
|---|---|
| `moveUndo.ts`, `offerUndo` | shows the message with its button |
| `moveUndo.ts`, `withdrawUndo` | takes this message away |
| `components/transfer/move/MoveView.vue`, `undo` | sends the item back to its place of origin |
| `components/transfer/move/MoveView.vue`, `currentId` | gives the current id of the item |
| `components/transfer/move/MoveView.vue`, `originTaken` | tells whether the refusal comes from an item on the place of origin |
| `components/transfer/move/MoveView.vue`, `isHiddenInStash` | tells whether the item is a hidden one of a shared stash |

- **Warnings**: `MoveService::execute`, which runs a move, puts them in its answer and still moves the item. Only the preview lets the interface stop a move. The undo asks for no preview.
- **Place of origin taken**: `originTaken` reads the code of the refusal.
  - For a cell, [`CELL_REFUSED`](api.md#cell-refused) is enough.
  - For a slot, [`EQUIP_REFUSED`](api.md#equip-refused) is not enough: it covers every refusal of a slot. Another item must also be on this slot, among the items read by the two sides shown. Otherwise the message of the server is shown.
- **Hidden item**: `isHiddenInStash` looks for the item in `StashDetail.hiddenItems`, the hidden items of the stash that the item leaves.

The whole path: [Undo of a drop](frontend-item-move.md#undo-of-a-drop) of the front end.

### Packing of a series

| Part | Crate or folder | Module or function |
|---|---|---|
| placing order of the series | front end | `ItemMoveDialog` `inPlacingOrder` (sort key `placingKey`) |
| bounded search | `d2r-core` | `placement::packing::pack`; its limit of 10 000 placements is `STEP_LIMIT` |
| the search run for a grid where an item got [`NO_ROOM`](api.md#no-room), with the cells of the rearrangements counted as free | `d2r-app` | `move_service::series`, `repack` |

### Buffer

| Rule | In the code and the API |
|---|---|
| where the references are kept | `move-buffer-<mode>.json` of the data folder ([storage.md](storage.md#move-buffer)) |
| adding an item | `BufferService::add_item`, route `POST /api/buffer` |
| an item whose save changed since the scan | refusal [`ITEM_CHANGED`](api.md#item-changed), checked first |
| a source the move refuses | refusal [`SOURCE_NOT_ALLOWED`](api.md#source-not-allowed) |
| a duplicate | refusal [`ALREADY_IN_BUFFER`](api.md#already-in-buffer), 409 |
| reading the buffer | `BufferService::list`, which reads the saves again, not the snapshot |

### Fingerprint

`d2r-core` `move_buffer::content_hash` computes the fingerprint:

- with FNV-1a (the Fowler–Noll–Vo hash, variant 1a) on 64 bits;
- over the bytes of the item (`Item::byte_range`), socketed items included;
- with bits 35 to 52 counted as zeros.

The API serves it as `ItemRecord.contentHash` and `MovePreview.contentHash`.

### Horadric Cube

Requirement: [`RG-DEP-01`](../functional/functional-specification.md#rg-dep-01). The cube is the base `box`.

| Refusal | Code |
| --- | --- |
| to another character or to a shared stash | [`CUBE_LEAVES_CHARACTER`](api.md#cube-leaves-character) |
| into the cube | [`CUBE_INTO_ITSELF`](api.md#cube-into-itself) |
| to the equipment or the mercenary, which already refuse it | [`EQUIP_REFUSED`](api.md#equip-refused) |

### One unique per `carry1` group per inventory

Requirement: [`RG-DEP-02`](../functional/functional-specification.md#rg-dep-02).

- **Refusal**: [`UNIQUE_CHARM_ALREADY_IN_INVENTORY`](api.md#unique-charm-already-in-inventory).
- **Report of an inventory that holds several uniques of one group**: `GET /api/character` gives `inventoryCarryConflicts`, computed by `d2r-core` `placement::limited_charms::inventory_conflicts`.
  - It holds one entry per group held more than once.
  - Each entry gives the `ItemRecord.id` of its items, in their order in the save.
  - It is empty when no group is held more than once.

## Favourite lists

| Crate | Module | What it does |
|---|---|---|
| `d2r-app` | `favourites::favourites_service` | the use cases: list the lists, create, rename and delete a list, add an item and remove it, write the lists a scan refreshed |
| `d2r-app` | `favourites::favourite_items` | the lists seen through a snapshot of the saves: the copies of each entry, its refresh, and the chosen entries of a list put in the move buffer |
| `d2r-infra` | `json_favourites_store` | the files of the lists: folder `favourites/<mode>/` of the data folder, one file `<list name>.json` per list |

| Rule | In the code and the API |
|---|---|
| An entry is a game identifier | the key of the entry is the identifier written in 8 lower-case hexadecimal digits (`FavouriteItem.id`) |
| A compact item cannot be a favourite | refusal [`COMPACT_ITEM_NOT_FAVOURITE`](api.md#compact-item-not-favourite) |
| A hidden item cannot be a favourite | refusal [`HIDDEN_ITEM_NOT_FAVOURITE`](api.md#hidden-item-not-favourite) |
| Several copies of an entry | each copy carries `ItemRecord.duplicateId`. The order of the scan is the order of the indexed items of the snapshot |
| Refresh after each scan | `RecordedScans::after_each_scan`. The field `lastSeen` holds the last known location |
| Favourites put in the buffer | one write through `BufferService::add_items`. The answer reports `alreadyInBuffer`, `notFound` and `firstCopyOnly` |
| List names | `d2r_core::save_files::validate_windows_name` |
| Order of a list | the order of `entries` in the file of the list. `FavouritesService::add` takes an optional position, the field `position` of `POST /api/favourites/{name}/items`, bounded by the length of the list |
| Removing an entry | `FavouritesService::remove` compares the identifier regardless of ASCII case: `F4A3BC82` removes `f4a3bc82` |

## Game modes

Rules: [business-rules.md](../functional/business-rules.md#game-modes).

- **The kinds of game and the modes**: `game_kind` of `d2r-game-data` defines `GameKind`, and `game_mode` of `d2r-core` defines `GameMode { game_kind, hardcore }`. `GameKind` is `Expansion` or `Warlock`, with the keys `expansion` and `rotw`.
- **Classic character ignored**:
  - `game_mode::is_classic(game_version)` recognises it (game version 1);
  - the scan drops it in `Walk::read_folder` of `scan/snapshot.rs` (`is_classic_read`) and logs it once through `SaveCache::newly_ignored`;
  - `MoveService::read` and the buffer answer that the character is not found.
- **Mode of a character**: `GameMode::of_character(game_version, hardcore)`. It gives `None` for an unknown game version (`GameKind::of_game_version`).
- **Mode of a shared stash**: `GameMode::of_shared_stash(file_name)`.
- **Order of the modes**: `GameMode::ALL` puts Reign of the Warlock first, and softcore before hardcore. `GameMode::in_order` gives the modes found, in that order.
- **The mode chosen, which is the mode shown**:
  - the settings [`gameKind`](configuration.md#gamekind) and [`hardcore`](configuration.md#hardcore) hold it (`Settings.game_mode` of `d2r-app`);
  - `settings::game_kind_update` checks them;
  - `GameMode::default` (Reign of the Warlock softcore) applies when the file of the settings names no mode.
- **The lock**: the setting [`gameModeLocked`](configuration.md#gamemodelocked). `AppSettings::update` refuses a change with `SettingsError::GameModeLocked`.
- **The mode as an input of the scan**:
  - `ScanSettings.game_mode` of `d2r-app` `scan/library.rs` is part of the fingerprint;
  - `Snapshot.game_mode` is the mode shown: the one of the settings, even without saves;
  - `Snapshot.game_modes` holds the modes found.
- **What the scan keeps** (`scan/snapshot.rs`):
  - every file is read;
  - only the saves of the mode shown and the characters without a known mode are scanned;
  - the item keys and the signatures cover every mode;
  - the saves of the other modes give their `ModeEntries` for the collection ([The modes not shown](#the-modes-not-shown)).
- **Homonyms on every mode**: `scan/homonyms.rs` `mark_homonyms`, fed by `scan_saves_and_characters`.
- **Count of a folder**: `ReadFolder::info` builds `FolderInfo.characterCount` and `holdsOtherModes`. See also `Snapshot::holds_only_other_modes`.
- **Shared stash of an archive folder**: `Walk::read_folder` ignores it and logs it once through `SaveCache::newly_ignored`. `item_move::save_items::owner_file` only finds a stash in the saves folder.
- **Refusals of the move**: `item_move::move_service` checks them in `check_modes`, `save_mode` and `check_alive`. The errors are `ItemMoveError::DifferentGameMode` and `ItemMoveError::DeadHardcoreCharacter`.
- **Refusals of the buffer**: `item_move::buffer` checks them with `ReadSave::is_of_mode`. The error is `BufferError::DeadHardcoreCharacter`.
- **Buffer and favourite lists per mode**:
  - the functions of the ports `MoveBufferStore` and `FavouritesStore` take the `GameMode`;
  - the facade sets `BufferService.mode` and `FavouritesService.mode` from `Snapshot.game_mode`.
- **Favourite lists of before the modes**: `d2r-infra` `JsonFavouritesStore::root_lists_moved` moves them.
  - `folder_of` calls it for Reign of the Warlock softcore;
  - it moves the lists of the root of `favourites/` to `favourites/rotw/`;
  - `moved_list` renames a list whose name is taken.

API codes of the refusals:

| Rule | Code | Status |
|---|---|---|
| move between two modes | [`DIFFERENT_GAME_MODE`](api.md#different-game-mode) | 409 |
| dead hardcore character, in a move or an addition to the buffer | [`DEAD_HARDCORE_CHARACTER`](api.md#dead-hardcore-character) | 409 |
| item of a save of another mode put into the buffer | [`NOT_FOUND`](api.md#not-found) | 404 |
| deletion of a folder holding saves of other modes only | [`FOLDER_HOLDS_OTHER_MODES`](api.md#folder-holds-other-modes) | 409 |
| unknown kind of game (`classic` included), change of a locked mode | [`BAD_REQUEST`](api.md#bad-request) | 400 |
| Classic character named by a move or an addition to the buffer | [`NOT_FOUND`](api.md#not-found) | 404 |

Order of the checks of a move:

1. game running;
2. origin found;
3. origin readable;
4. destination found;
5. destination readable;
6. same mode;
7. origin not a dead hardcore character;
8. destination not a dead hardcore character;
9. the checks of the [item move](#check-order).

## Mules

The mule pattern is the setting [`muleRegex`](configuration.md#muleregex).

| Side | Function | Used by |
|---|---|---|
| front end | `isMule` of `store.ts` | the screens |
| `d2r-app` | `settings::mule_pattern::MulePattern::is_mule` | the [spare copies](#spare-copies) |

## Saves backup

| Crate | Module or type | What it does |
|---|---|---|
| `d2r-app` | `backup` | the backup of the saves folder, its triggers and its record |
| `d2r-app` | `backup::mode_files::files_by_mode` | the files a backup copies, per game mode (below) |
| `d2r-app` | `backup::mode_files::KeptCharacter` | a character a backup copies: its name, its folder and its files |
| `d2r-app` | `backup::older_copies::remove_older_copies` | removes the older copy of each character in the dated folder of the day (below) |
| `d2r-app` | `backup::kept_copies::remove_old_copies` | the backups kept ([`RG-COP-08`](../functional/functional-specification.md#rg-cop-08)): deletes the oldest dated folders (below) |
| `d2r-app` | `backup::copies::delete_copy` | the deletion of a backup by the user ([`EF-RST-04`](../functional/functional-specification.md#ef-rst-04), below) |
| `d2r-app` | `RecordedBackups::unless_running` | runs a work of an `ExclusiveWork` kind while no backup and no other work runs (below) |
| `d2r-app` | `backup::copies::deletion_refused_while_running` | the refusal of a deletion of a backup ([`RG-RST-08`](../functional/functional-specification.md#rg-rst-08)), logged with what runs: see the table below |
| `d2r-app` | `backup::collection_copies::copy_collection` | the backup of the collection of each started mode into its dated folder ([Backups of a collection](#backups-of-a-collection)) |
| `d2r-app` | `backup::collection_copies::copy_dated_collections` | the backup of the dated collection and of the trophies of each mode into its dated folder ([Backups of a collection](#backups-of-a-collection)) |
| `d2r-app` | `backup::LEFT_OUT_EXTENSIONS` | the extensions (`bak`, `tmp`) the git commit of the saves leaves out |
| `d2r-core` | `GameMode::backup_suffix` | the suffix of the dated folder of a mode: `ROTW`, `ROTW-HC`, `EXPANSION`, `EXPANSION-HC` |
| `d2r-app` | `RestoreError::DifferentGameMode` | a character of a backup that is not of the mode shown is not restored ([`DIFFERENT_GAME_MODE`](api.md#different-game-mode), 409) |
| `d2r-app` | `BackupService` | runs a backup. It holds a lock during a backup, so backups do not overlap |
| `d2r-app` | `backup::BackupTrigger` | the trigger of a backup: `name` gives its code, `label` its text in a language |

**`files_by_mode`** gives, per game mode:

- the files of the readable characters;
- the shared stashes of the root.

A `.bak` or a `.tmp` of the item move is never one of them. A name can be found in several folders of a mode. `files_by_mode` then keeps the character whose `.d2s` is the most recent (date read by `SaveStore::metadata`). At the same date, it keeps the first found.

`files_by_mode` reads each character save, then gives it to `character_mode`. This function decodes the save without its items (`read_d2s_without_items`):

| Result | What `files_by_mode` does |
|---|---|
| `SaveStore` cannot list the saves folder or an archive folder | a `CopyFailure` for the folder, whose `reason` is the one of the system |
| `SaveStore` cannot read the file or its date | a `CopyFailure`, whose `reason` is the one of the system (`SaveStoreError::reason`) |
| `character_mode` gives an error (`ReadError`): the content cannot be read | a `CopyFailure`, whose `reason` is the message of `error_messages::read_error_message`. The name of the character also goes into `SelectedFiles.undecoded` |
| `character_mode` gives `Ok(None)`: a Classic character, or an unknown game version | nothing: the save is ignored |
| `character_mode` gives `Ok(Some(mode))` | the files of the character go to the mode |

The message of `read_error_message` is in the interface language. The scan shows the same one in `CharacterInfo.error`.

`BackupService::run` adds these failures to the `CopyReport`, like those of the copies. They end up in three fields of `BackupRun`:

- `failures` holds the causes, 50 at most, then "…";
- `error` holds the first one only;
- `failedFiles` counts every failure of a file or a folder, even beyond 50. It does not count the reasons that stopped the copy of a mode (`CopyReport::add_aborted`).

The log line of the backup gives the first cause, and the number of the other ones.

**`remove_older_copies`** runs after the copy of a mode:

1. It lists the dated folder of the day and its sub-folders.
2. It removes the files of each character kept that lie in another folder, through `BackupTarget::delete_file`.
3. It skips a character whose copy is not up to date: a file returned by `BackupTarget::copy_files`.
4. It skips a character with the name of one of `SelectedFiles.undecoded`, whatever the case. The older copy may be the last readable one of that character.

`BackupService` calls it only when each failure of `files_by_mode` is a content that cannot be read. `failures` is then as long as `undecoded`. `BackupService` does not call it when a folder cannot be listed, or when `SaveStore` cannot read a save or its date.

**`remove_old_copies`** runs after a backup without error. It also runs when the only failures are contents that cannot be read. In both cases, `CopyReport::causes_count` equals the length of `undecoded`. Its steps:

1. It lists the backup folder.
2. It sorts its dated folders into groups with `backup::copies::backup_group`: one group per game mode, plus the folders without a mode.
3. In each group, it deletes for good the folders beyond the `keptCopies` newest, through `BackupTarget::delete_folder`. It never deletes a folder the backup just wrote.

`keptCopies` at `0` deletes nothing.

**`delete_copy`**:

1. It checks `day` like `day_dir` does ([`NOT_FOUND`](api.md#not-found), 404).
2. It sends the folder to the Recycle Bin through the port `backup::trash::Trash`. The adapter is `d2r-infra` `recycle_bin::RecycleBin`, built on the crate `trash`.

A refusal of the Recycle Bin is `RestoreError::NotTrashed` ([`IO_ERROR`](api.md#io-error), 500).

**`unless_running`**:

- The `ExclusiveWork` kinds (`exclusive_work`) are `BackupDeletion`, `CollectionRestore` and `DataImport`.
- A backup asked meanwhile waits for the end of the work.
- A work refused gets what runs: `None` for a backup, the kind of the other work otherwise.
- `working` keeps the kind of the work that holds the lock. It is read and written under its own mutex, so a refusal never names a work that already ended.

The refusals of the works of `RecordedBackups::unless_running`, by what runs:

| What runs | Deletion of a backup | Restore of a backup of the collection | Import of the data |
|---|---|---|---|
| a backup of the saves | `RestoreError::BackupRunning`, [`BACKUP_RUNNING`](api.md#backup-running) | `CollectionCopyError::BackupRunning`, [`BACKUP_RUNNING`](api.md#backup-running) | `DataImportError::BackupRunning`, [`BACKUP_RUNNING`](api.md#backup-running) |
| a deletion of a backup | `RestoreError::BackupDeletionRunning`, [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running) | `CollectionCopyError::BackupDeletionRunning`, [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running) | `DataImportError::BackupDeletionRunning`, [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running) |
| the writes of an import | `RestoreError::DataImportRunning`, [`DATA_IMPORT_RUNNING`](api.md#data-import-running) | `CollectionCopyError::DataImportRunning`, [`DATA_IMPORT_RUNNING`](api.md#data-import-running) | refused before, by the flag of the import: `DataImportError::ImportRunning`, [`DATA_IMPORT_RUNNING`](api.md#data-import-running) |
| a restore of a backup of the collection | `RestoreError::CollectionRestoreRunning`, [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running) | `CollectionCopyError::CollectionRestoreRunning`, [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running) | `DataImportError::CollectionRestoreRunning`, [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running) |

All these codes answer 409. A backup asked while a work runs is never refused: it waits for the end of the work.

The messages of a refusal during a deletion of a backup, by the action refused:

| Action refused | Key of the message (`translations/<language>.json` of `d2r-core`) | Function that logs it |
|---|---|---|
| another deletion of a backup | `error.backup.deletionRunning` | `backup::copies::deletion_refused_while_running` |
| a restore of a backup of the collection | `error.collection.backupDeletionRunning` | `collection::backup_copies::restore_refused_while_running` |
| an import of the data | `error.data.importBackupDeletionRunning` | `data::data_import::refused_while_running` |

A restore of a character (`RestoreService::restore`) does not go through `unless_running`. A deletion of a backup does not refuse it.

Tests:

| File | What it checks |
|---|---|
| `d2r-app` `backup/copies.rs`, `collection/backup_copies/tests.rs`, `data/data_import.rs` | each refusal by what runs, with its log line |
| `d2r-app` `backup/restore_error_reports.rs`, `collection/collection_error_reports.rs`, `data/data_error_reports.rs` | the code and the message of each refusal, in English and in French |
| `d2r-app` `facade/tests/restore_commands.rs` | during a deletion of a backup: another deletion and a restore of the collection refused and logged, a restore of a character done, through the hook `FakeTrash::during_next_send` |
| `d2r-app` `facade/tests/data_commands.rs` | an import refused and logged during a deletion of a backup |
| `d2r-http` `router/restore/tests.rs`, `router/collection/tests.rs`, `router/data/tests.rs` | the status, the code and the message of each refusal, each answer checked against the contract |

### Codes of the triggers

Written in the backup history and the API (`BackupRun.triggerType`) and in the logs:

| Trigger of the business rules | Code |
|---|---|
| startup | `STARTUP` |
| launch of the game | `GAME_START` |
| during the game | `GAME` |
| close of the game | `GAME_STOP` |
| daily | `DAILY` |
| manual | `MANUAL` |

### Setting keys

The keys of the backup settings in `settings.json` (details: [configuration.md](configuration.md)):

| Setting of the business rules | Key |
|---|---|
| automatic backup enabled | [`backupEnabled`](configuration.md#backupenabled) |
| backup at startup | [`backupOnStartup`](configuration.md#backuponstartup) |
| time of the daily backup | [`backupDailyTime`](configuration.md#backupdailytime) |
| git after each backup | [`backupGit`](configuration.md#backupgit) |
| template of the commit message | [`backupGitMessage`](configuration.md#backupgitmessage) |
| SSH key | [`backupGitSshKey`](configuration.md#backupgitsshkey) |
| number of backups kept per game mode ([`EF-COP-04`](../functional/functional-specification.md#ef-cop-04)) | [`backupKeptCopies`](configuration.md#backupkeptcopies) |

The daily time is normalised to `HH:mm` whether it comes from the interface, from `settings.json` or from the configuration.

## Git of the saves

| Crate | Module or function | What it does |
|---|---|---|
| `d2r-app` | `git_sync` | the commit and the push of the saves folder after a backup |
| `d2r-app` | `Backup::git_active` | whether git runs: `backupEnabled && backupGit` |

- The git command used is `git` on the PATH, or the one named by the environment variable `D2R_GIT`.
- The second paragraph of the commit is `D2R Save Manager (<trigger>)`, `<trigger>` being the [code of the trigger](#codes-of-the-triggers).

### Results

Written in the backup history and the API (`BackupRun.gitStatus`), type `git_sync::GitStatus`:

| Result of the business rules | Code |
|---|---|
| nothing | `NOTHING` |
| committed | `COMMITTED` |
| pushed | `PUSHED` |
| error | `ERROR`. A missing SSH key is one |

The log lines of git:

| Case | Level | Line |
|---|---|---|
| a failed commit or push | warning | `Git (<trigger>): <message>` |
| a success | information | `Git (<trigger>): <result>` |

After a success, the line ends with the short hash of the commit when one was created (`Git (GAME): PUSHED abc1234`).

### Commands, in order

The paths given to `add`, `diff` and `commit` are always `. ":(exclude,icase)*.bak" ":(exclude,icase)*.tmp"`. They name the saves folder without the safety copies and the temporary files of the item move.

| # | Command or revision range | Purpose |
|---|---|---|
| 1 | `git rev-parse --show-toplevel` | is the saves folder in a repository? |
| 2 | `git add --all -- <paths>` | stage the saves folder |
| 3 | `git diff --cached --quiet -- <paths>` | are there staged changes in that folder? |
| 4 | `git commit -m <message> -m "D2R Save Manager (<trigger>)" -- <paths>` | commit that folder only, if step 3 found changes |
| 5 | `@{u}..HEAD` | does the branch track a remote branch, with commits ahead? |
| 6 | `git push` | if step 5 says so |

### Options and environment of every call

| Given to git | Why |
|---|---|
| `-c safe.directory=*` | the saves folder may belong to another account: otherwise "dubious ownership" |
| `-c core.autocrlf=false` | Git for Windows enables `autocrlf` by default in its system configuration. With this option, the save files are never transformed |
| `GIT_TERMINAL_PROMPT=0`, closed input, `LC_ALL=C` | no terminal, no question, messages in English |
| `-c user.name=D2R Save Manager -c user.email=d2r-save-manager@localhost`, on the commit | only when `git config user.email` returns nothing in the repository |

### SSH

| Setting [`backupGitSshKey`](configuration.md#backupgitsshkey) | `GIT_SSH_COMMAND` |
|---|---|
| empty | for the push: `ssh -o BatchMode=yes`, unless the user chose their own ssh (below) |
| set | for every git process: `ssh -i '<key>' -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile='<data folder>/known_hosts'` |

The user chooses their own ssh with either:

- `GIT_SSH_COMMAND` in the backend's environment;
- `core.sshCommand` of the repository, asked just before the push.

In the command used when the key is set, a path is written:

- with `/`;
- between apostrophes;
- with an inner apostrophe written `'\''`.

### Message

- The default messages are the key `git.defaultMessage` of the translation files.
- `GET /api/backup` serves the default of the interface language as `defaultGitMessage`.

## Restore from a backup

| Crate | Module or type | What it does |
|---|---|---|
| `d2r-app` | `backup::restore` (`RestoreService`) | the use case: the checks, the set-aside of the current character, the copies, the undo |
| `d2r-app` | `backup::restore_error::RestoreError` | the errors of a restore |
| `d2r-app` | `SaveWriter::copy_new_file` | the copy that never overwrites: `<to>.tmp`, then a rename, the original date kept |
| `d2r-app` | `SavesWriteLock` | the lock of the writes of the saves, held from the first check to the last write |
| `d2r-app` | `is_archive_folder` | says whether a folder of the saves is an archive folder |

### Refusals and their API codes

The day asked is the name of a dated backup: `YYYYMMDD-<suffix of the mode shown>`.

- `backup::copies::day_dir` gives its folder in the backup folder.
- It calls `backup_date`, which strips `-` and the suffix of the mode shown (`GameMode::backup_suffix`), then checks that `YYYYMMDD` is a valid date in ASCII digits.
- A day without a suffix (`YYYYMMDD`), with the suffix of another mode, or with any other name is refused as `BackupNotFound`. So is a day whose folder does not exist.

The checks run in this order. The first refusal stops the restore, before any write.

| # | Refusal | Where | Error | API code |
|---|---|---|---|---|
| 1 | no backup folder in the settings | `AppFacade::restore_character` | `NoBackupFolder` | [`BAD_REQUEST`](api.md#bad-request) (400) |
| 2 | `D2R.exe` runs | `RestoreService::restore`, the lock of the writes held | `GameRunning` | [`GAME_RUNNING`](api.md#game-running) (409) |
| 3 | the day is not `YYYYMMDD-<suffix of the mode shown>` with a valid date, or its folder does not exist | `day_dir` | `BackupNotFound` | [`NOT_FOUND`](api.md#not-found) (404) |
| 4 | the folder name in the backup breaks the rules | `save_files::resolve_folder` | `FolderName` | [`BAD_REQUEST`](api.md#bad-request) (400) |
| 5 | no `.d2s` of the name at that place of the backup | `RestoreService::sources` | `CharacterNotFound` | [`NOT_FOUND`](api.md#not-found) (404) |
| 6 | that save cannot be read from the disk | `RestoreService::sources` | `Store` | [`IO_ERROR`](api.md#io-error) (500) |
| 7 | that save is not of the mode shown, or cannot be decoded (`mode_files::character_mode`) | `RestoreService::sources` | `DifferentGameMode` | [`DIFFERENT_GAME_MODE`](api.md#different-game-mode) (409) |
| 8 | the saves folder is not found | `RestoreService::plan` | `SavesDirNotFound` | [`NOT_FOUND`](api.md#not-found) (404) |
| 9 | more than one character of that name in the saves | `RestoreService::plan` | `SeveralCharacters` | [`FILE_EXISTS`](api.md#file-exists) (409, the code of a name conflict) |
| 10 | no character of that name in the saves, and the folder name breaks the rules for the target folder | `resolve_folder` | `FolderName` | [`BAD_REQUEST`](api.md#bad-request) (400) |
| 11 | the set-aside folder is already there | `RestoreService::set_aside` | `SetAsideExists` | [`FILE_EXISTS`](api.md#file-exists) (409) |
| 12 | a file would be overwritten | `RestoreService::plan` | `FileExists` | [`FILE_EXISTS`](api.md#file-exists) (409) |

The refusal 7 is logged (`INFO`): `Restore of <name> from the backup <day> refused: its save is not of the game mode shown (<mode>)`.

The failures of the writes, after every check:

| Failure | Error | API code |
|---|---|---|
| a set-aside copy differs from its original | `SetAsideCopyDiffers` | [`IO_ERROR`](api.md#io-error) (500) |
| a write failed, the writes undone | `Interrupted` | [`IO_ERROR`](api.md#io-error) (500) |
| a write failed, a set-aside copy kept | `InterruptedSetAsideKept` | [`IO_ERROR`](api.md#io-error) (500) |

The result gives the path of the set-aside folder in the field `setAside`.

The information line logged per restore: `<Name> restored from the backup <day> into <folder or (active)>[, the current one set aside in <path>]`.

## Export and import of the data

| Crate | Module or type | What it does |
|---|---|---|
| `d2r-app` | `data::data_export` (`export_data`) | the use case of the export: the files of the data folder, a manifest dated by the clock, the zip named `d2r-save-manager-data-YYYYMMDD-HHMMSS.zip` in local time |
| `d2r-app` | `data::data_folder` (`DataFolder`, `DataFile`) | the port to the data folder as a whole, and the files an export holds, each with its path |
| `d2r-infra` | `data_folder` (`FsDataFolder`) | reads the files from the disk as they are, a missing one skipped. It lists separately the logs of the overlay that cannot be read (`ExportedFiles`). It writes the zip, its `manifest.json` first |
| `d2r-app` | `data::data_import` (`DataImport`, `CheckedImport`) | the use case of the import: `check`, `inspect` and `write` (below) |
| `d2r-app` | `data::data_folder` (`DataFolder::unzip`, `read_manifest`, `check`, `exists`, `write`) | the port reads the entries of a zip, its manifest and each file by the reader of its kind. It also writes a file |
| `d2r-app` | `data::data_folder` (`DataFolder::trophies`, `write_trophies`) | the port reads the trophies of a mode, and replaces them with the list the import merged |
| `d2r-app` | `data::data_folder` (`DataFolder::dated`, `set_aside_dated`, `delete_dated`) | the port reads the dated collection in progress of a mode. It copies its file aside before it is replaced or ended. It deletes the file of an ended one |
| `d2r-app` | `collection::dated_restore` (`decide`, `merged_trophies`, `log_dated_outcome`, `DatedChoice`) | the rules shared with the restore of a backup of the collection: what becomes of a dated collection brought back, the merge of the trophies, and the log of the outcome |
| `d2r-app` | `data::data_folder` (`DataFile::parse`) | turns a path of the zip into a file of an export, or refuses it |
| `d2r-app` | `facade/data_commands.rs` (`DataCommands::import_data`) | runs the import under its locks (below) |
| `d2r-app` | `settings::AppSettings::reloaded_after` | runs the write under the lock of the settings, then reads the file again (below) |
| `d2r-app` | `RecordedScans::replacing_history`, `RecordedBackups::reload_history` | read the history of the scans and that of the backups again from their files |
| `d2r-infra` | `data_folder` (`FsDataFolder`) | reads and checks the zip of an import, then writes its files (below) |
| `d2r-http` | `router/data.rs` | `GET /api/data/export`, the zip as a download; `POST /api/data/import/inspect` and `POST /api/data/import`, the zip as the body, limited to 64 MiB |
| `d2r-http` | `router/data.rs` (`ImportParams`, `import`) | reads the query parameter `dated` of the import into a `DatedChoice`, with `one_of` of `params.rs`: `keep`, `replace`, or none when absent or empty. It reads it after the body is checked |
| `d2r-http` | `router/body.rs` (`zip_body`) | reads the body of an import: declared `application/zip`, not empty |

**`DataImport`**:

- `check` reads the manifest, the path and the content of each file of the zip, before any write. It checks the path of the logs of the overlay (`DataFile::OverlayLog`), but not their content. It then leaves them out;
- `inspect` compares them with the data folder;
- `write` writes them in the order of the zip, and counts the finds of each collection before and after.

The files of a game mode in the zip:

| File | `DataFile` | Checked by | Written |
|---|---|---|---|
| `collection/<mode>.json` | `Collection(mode)` | `json_collection_store::collection_of` | replaces the file |
| `collection/<mode>-dated.json` | `DatedCollection(mode)` | `json_collection_store::dated_of`, into `CheckedContent::DatedCollection` | written only when it is put back (below) |
| `collection/<mode>-trophies.json` | `Trophies(mode)` | `json_collection_store::trophies_of`, into `CheckedContent::Trophies` | merged (below) |

The merge of the trophies, in `write`:

1. Before any write, it reads the trophies of each mode of the zip with `DataFolder::trophies`. When they cannot be read, the import stops with `DataImportError::WriteFailed` and writes nothing. The reason is `the trophies in place cannot be read: <reason>`.
2. `merged_trophies` adds each trophy of the zip when no trophy of the mode has its start date. It sorts the list by start date. `merged_counting` calls it and also gives the number of trophies added. This number is the length of the merged list minus the number of trophies in place.
3. `DataFolder::write_trophies` writes the merged list at the place of the file in the zip. It calls `DatedCollectionStore::save_trophies` of `JsonCollectionStore`.
4. `DataImportResult.trophies` gives one `TrophiesImported` for each trophies file of the zip, in the order of the zip. Its `trophiesAdded` is the number of step 2. It is 0 when no trophy was new.

`inspect` counts the trophies the same way, without writing:

- `CheckedImport::trophies` gives the trophies of the zip, mode by mode, in the order of the zip.
- Each mode gives an `ImportedTrophies`. `trophies` is the number of trophies of the zip. `trophiesAdded` comes from `merged_counting`.
- When the trophies of the data folder cannot be read, they count as none. Every trophy of the zip then counts as added. `write` will refuse this import.
- A mode gets this entry even when none of its trophies ends the dated collection in progress.

The dated collections, in `write(import, choice)`. `plan` runs the first steps before any write:

1. `CheckedImport::dated_modes` gives the modes. First come the modes of the dated collections of the zip, in its order. Then come the modes that only have trophies in the zip.
2. For each mode, its trophies: the merged list of step 2, or `DataFolder::trophies` when the zip holds no trophies of that mode. When they cannot be read, the import stops with `WriteFailed`. Its path is the dated file.
3. `decide(brought, DataFolder::dated(mode), trophies, trophies of the zip, choice)` gives its `DatedDecision`. `brought` is `Absent` when the zip holds no dated collection of that mode. The modes that need a choice and did not get one are gathered. A mode is left out when its decision is `None` without `won_as_trophy`.
4. When at least one mode needs a choice, the import is refused with `DataImportError::DatedChoiceRequired { modes }`. Nothing is written.
5. When the decision of a mode `sets_aside` (`Replaced`, or won as a trophy), `DataFolder::set_aside_dated` copies its file to `set-aside/YYYYMMDD/dated-collection-<suffix>-HHMMSS.json`. The name comes from `set_aside_in_free_file` ([Name of a collection set aside](#name-of-a-collection-set-aside)). A failure is `WriteFailed`, with `written` empty.
6. The write loop skips a dated file whose decision does not `puts_back` (`Restored` or `Replaced`).
7. After the loop, `DataFolder::delete_dated` deletes the dated collection of each mode whose decision `removes`. A failure is `WriteFailed`. Its path is the dated file. Its reason is `the dated collection in progress cannot be deleted: <error>`. By then, every file of the zip is written. Its field `deleted_dated` lists the modes whose dated collection was deleted before the failure.

`DataImportResult.dated_collections` gives each mode of step 3 with its outcome, its file set aside and `wonAsTrophy`.

`inspect` goes through the same modes (`CheckedImport::dated_modes`) and the same `decide`, without a choice:

- The trophies of the data folder that cannot be read count as none.
- `currentWonAsTrophy` is `won_as_trophy` of that decision.
- Each mode gives an `ImportedDatedCollection` when the zip holds its dated collection, or when the decision is `won_as_trophy`. In the second case, `startedAt` is null.

Logged at `INFO`, after the writes:

- the outcome of each dated collection, by `log_dated_outcome` with `<from>` `the import` (see [Restore of a backup](#restore-of-a-backup));
- `Trophies of <mode> merged by the import: <n> before, <m> after, <k> added`.

**`DataCommands::import_data`** takes the locks in this order:

1. the flag of the import running;
2. the backups (`RecordedBackups::unless_running`);
3. the recording of the scans (`RecordedScans::replacing_history`);
4. the writes of the favourite lists;
5. the known collections: `KnownCollections::forget`, and `forget_dated` for each mode whose dated collection was written or deleted. `dated_written` of `facade/data_commands.rs` finds these modes. After a `WriteFailed`, it reads `written` and `deleted_dated`. So a dated collection deleted before a later deletion failed is forgotten too. No scan writes it back;
6. the settings (`AppSettings::reloaded_after`).

`DatedChoiceRequired` returns at once, after the locks. Nothing is read again, and the saves are not scanned.

Then:

- when the zip held the settings, it reschedules the scan (`follow_settings`) and the daily backup;
- after every import that wrote, even after a failed write, it scans the saves (`RecordedScans::refresh`, trigger `Change`).

**`AppSettings::reloaded_after`** reads the settings file again. The folder of the saves configured at the start comes first, before the one of the file. The version goes up by 1 when the settings changed.

**`FsDataFolder`**, for an import:

1. It reads the zip (`zip` crate) within `IMPORT_BOUNDS`: 10,000 entries and 256 MiB inflated. It checks the declared sizes first, then reads each entry through a bounded reader.
2. It checks each file with the parser of its store: `json_settings_store::parse`, `json_collection_store::collection_of`, `versioned_json::parse`.
3. It writes each file through a temporary file renamed over it (`json_file::replace`).

| Refusal | Error | API code |
|---|---|---|
| a file of the data folder, or the folder of the favourite lists of a mode, that cannot be read. A log of the overlay is excepted | `UnreadableDataFile` | [`DATA_EXPORT_FAILED`](api.md#data-export-failed) (500) |
| an import that is not an export (below) | `DataImportError::NotAnExport` | [`DATA_IMPORT_NOT_AN_EXPORT`](api.md#data-import-not-an-export) (400) |
| an import: a file its reader refuses | `DataImportError::UnreadableFile` | [`DATA_IMPORT_UNREADABLE_FILE`](api.md#data-import-unreadable-file) (400) |
| an import: a file that cannot be written | `DataImportError::WriteFailed` | [`DATA_IMPORT_WRITE_FAILED`](api.md#data-import-write-failed) (500) |
| an import while another runs | `DataImportError::ImportRunning` | [`DATA_IMPORT_RUNNING`](api.md#data-import-running) (409) |
| an import while a save backup runs | `DataImportError::BackupRunning` | [`BACKUP_RUNNING`](api.md#backup-running) (409) |
| an import while a backup is deleted | `DataImportError::BackupDeletionRunning` | [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running) (409) |
| an import while a backup of the collection is restored | `DataImportError::CollectionRestoreRunning` | [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running) (409) |
| an import: another dated collection in progress, no choice | `DataImportError::DatedChoiceRequired` | [`DATED_COLLECTION_CHOICE_REQUIRED`](api.md#dated-collection-choice-required) (409) |
| a body of an import that is missing, not `application/zip`, or larger than 64 MiB | `BodyError` | [`MALFORMED_BODY`](api.md#malformed-body) (400), [`UNSUPPORTED_MEDIA_TYPE`](api.md#unsupported-media-type) (415), [`PAYLOAD_TOO_LARGE`](api.md#payload-too-large) (413) |
| an import whose `dated` is neither `keep` nor `replace` | `InvalidParameter` of `d2r-http` (`ParameterType::DatedChoice`) | [`BAD_REQUEST`](api.md#bad-request) (400) |

An import is not an export when it has:

- no zip;
- more than 10,000 entries, or more than 256 MiB once inflated (`FsDataFolder::unzip`, `IMPORT_BOUNDS`);
- no manifest first;
- a manifest of another format or version;
- a path that is no file of an export;
- a file twice.

The lines logged, category `data`:

| Level | Line |
|---|---|
| `INFO` | `Data exported: <n> files, <n> bytes` |
| `WARN` | `Log of the overlay left out of the data export: <path>: <reason>` |
| `ERROR` | `The data cannot be exported: <path>: <reason>` |
| `INFO` | `Data import inspected: <n> files, exported by version <version>` |
| `INFO` | `The data import is refused: <reason>` |
| `INFO` | `Collection of <mode> replaced by the import: <n finds, not started or unreadable> before, <n> finds after` |
| `INFO` | `Data imported: <n> files (settings: yes or no, collections: <n>, favourite lists: <n>, histories: <n>)` |
| `ERROR` | `The data import stopped: the file <path> cannot be written: <reason>; files written before: <paths>` |

## Settings priority order

| Source of the business rules | Name |
|---|---|
| the settings file | `settings.json` of the data folder ([storage.md](storage.md)) |
| the argument of the command line for the saves folder | `--d2r.saves-dir` |
| the environment variable of the saves folder | `D2R_SAVES_DIR` |
| the saves folder is given at the start, by that argument or that variable | `savesDirImposed` of the settings answered by the API, `saves_dir_imposed` of `VersionedSettings` (`d2r-app` `settings.rs`) |
| a change of the saves folder is ignored while it is given at the start | `AppSettings::update` (`d2r-app` `settings.rs`), when `configured_dir`, the folder given at the start, is set |
| the saves folder of the settings file is kept, or the folder given at the start is written | `AppSettings::save`, which reads the file again just before it writes it |
| the environment variables of the other settings | `D2R_…`, listed in [configuration.md](configuration.md) |

## Description of an item

| Rule | Crate | Module, function or field | What it does |
|---|---|---|---|
| Monster names | `d2r-core` | `describe::stat` | describes a statistic. It knows the monster names |
| Name of a rare item | `d2r-core` | `rare_name` of `describe::name` | writes the name from its two words, in the order of the game text `RareFormat` |
| Name of a rare item | `d2r-game-data` | `Affixes::rare_affix_key` | gives the key of a word from its number in the save: the rows of `raresuffix.txt`, then those of `rareprefix.txt` |
| Name of a rare item, name of a magic item | `d2r-core` | `affix_entry` of `describe::name` | gives the texts of a key (below) |
| Name of a magic item | `d2r-core` | `magic_name` of `describe::name` | writes the name from the base, the prefix and the suffix, in the order of the game text `MagicFormat`. With one affix, it uses the game text `ItemNameMagicFormatPrefixOnly` or `ItemNameMagicFormatSuffixOnly` |
| Name of a magic item | `d2r-game-data` | `Affixes::magic_prefix_key`, `Affixes::magic_suffix_key` | give the key of an affix from its number in the save. The number is a row of `magicprefix.txt` or `magicsuffix.txt` |
| Properties with the socketed items | `d2r-core` | `describe::described_item` | builds the description of an item, its merged properties included |
| Properties of an item read from its row alone | `d2r-core` | `properties::effects` | gives what a saved item would hold for a property of a row. See [Properties of an item read from its row alone](#properties-of-an-item-read-from-its-row-alone) |
| Lines of an item described from its row | `d2r-core` | `describe::table_rows` | gives the lines of a unique item or of a set item from its row, with the ranges. See [Lines of an item described from its row](#lines-of-an-item-described-from-its-row) |
| Ranges of the variable values | `d2r-core` | `describe::rolls` | gives the value and the range of each roll. Served in the field `DescribedItem.rolls`. See [Ranges of the variable values of an item](#ranges-of-the-variable-values-of-an-item) |
| Sockets in the searched text | `d2r-core` | `search::socket_text` | writes the text of the sockets, from the words of `SOCKET_WORDS` (below) |
| Sockets in the searched text | `d2r-app` | `append_item` of `scan::search_index` | writes the searched text of an item. It adds the text of the sockets when `DescribedItem.sockets` is above 0 |
| Sockets in the searched text | `d2r-core` | `search::parse_query` | reads a query. It joins a number and the word of the sockets that follows it into one phrase (below) |
| Status icons | `d2r-core` | `describe::badges` | chooses the icons; served in the field `DescribedItem.badges`, in the order of the enumeration `BadgeStat` |
| Required level | `d2r-core` | `describe::required_level` | computes the required level. The [base of an item described from the tables](#base-of-an-item-described-from-the-tables) uses its functions `complete_level` and `skill_level` too |
| Required strength and dexterity | `d2r-core` | `describe::required_attributes` | computes both; served as `DescribedItem.strengthReq` / `dexterityReq` |
| Required strength and dexterity | `d2r-core` | `placement::attributes::given_stats` | lists the statistics an item gives |
| Required class | `d2r-core` | `placement::equipment::required_class_id` | reads the class of the type through the list `CLASS_CODES`; served as `DescribedItem.requiredClass`, the same identifier as `CharacterInfo.classId` |
| Required class | `d2r-game-data` | `skills_and_classes::class_name` | gives the name of a class from the strings of `ui.json` |

`given_stats` lists the statistics in this order:

1. those of the item itself;
2. those of its runeword;
3. those of its jewels;
4. those of its runes and gems (`gems.txt`).

It leaves the set bonuses out.

Three computations read this list:

- `required_attributes`, for the requirement percent;
- the description of the item;
- the statistics of a wearer.

### Name of a rare item

`affix_entry` looks for a key in two tables of strings, in this order:

1. `StringTable::game()` of `d2r-game-data`, the texts that describe the items;
2. `chronicle_sources::source_entry` of `d2r-game-data`, the names of the monsters, characters and objects (`monsters.json`, `npcs.json`, `objects.json`).

- Each table looks for the exact key first, then for the key without case.
- `affix_text` calls `affix_entry` and gives the text in a language. It gives the key itself when neither table has it.
- `rare_name` and `magic_name` call `affix_text`.
- The other texts of an item never read the second table. Some keys are in both tables, with a different text in each. Example: `Urn`.
- `every_rare_affix_of_the_game_has_a_text_in_english_and_in_french` (`describe/name.rs`) checks every word of `raresuffix.txt` and `rareprefix.txt`, in both kinds of game.

### Name of a magic item

`magic_name` finds the text of a prefix or a suffix with `affix_text`, like [the words of a rare name](#name-of-a-rare-item).

- It leaves out an affix whose key is empty.
- `every_magic_affix_of_the_game_has_a_text_in_english_and_in_french` (`describe/name.rs`) checks every key of `magicprefix.txt` and `magicsuffix.txt`, in both kinds of game.
- `the_prefix_tainted_of_the_expansion_is_named_by_its_text` (same file) checks the key `Tainted` of the Expansion.

### Values in the game texts

A game text holds conversions, such as `%+d` in `%+d to Life`. The function `format` of `d2r-core` `describe/text_format.rs` replaces each conversion with a value. The type `Arg` holds this value.

| Value | What it is | With `%+d` | With `%d` |
|---|---|---|---|
| `Arg::Int` | a number | `+15`, `-5` | `15`, `-5` |
| `Arg::Range`, lowest value 0 or more | the lowest and the highest value of a range | `+(150-200)` | `(150-200)` |
| `Arg::Range`, lowest value below 0 | the same | `(-90 – -70)`, `(-10 – 20)` | `(-90 – -70)`, `(-10 – 20)` |
| `Arg::Range`, two equal ends | the same | `+7`, `-7` | `7`, `-7` |
| `Arg::Fraction` | the number `numerator / 2^bits` | `+1.25`, `-0.5` | `1.25`, `-0.5` |
| `Arg::Text` | a text | the text, cleaned by `plain` | the same |

- `%i`, `%u`, `%s` and the positional conversions `%0` to `%9` write a value like `%d`.
- `%%` writes `%`. It takes no value.
- `plain` cleans a text in three ways:
  - it keeps the first gender variant (`[ms]`, `[fs]`…);
  - it removes the colour codes;
  - it removes the spaces and the control characters at both ends (up to U+0020). A no-break space stays.
- When a range starts below 0, its dash has a space on each side. The spaces keep the dash apart from the minus signs. The component `RollsList` of the front end writes the ends of such a range the same way.
- `format` does not sort the ends of a range. The caller gives the lowest one first.
- `format` never rounds a fraction. It writes no useless zero at the end. `16 / 2^3` gives `2`, and `1 / 2^3` gives `0.125`.
- `Arg::Fraction` carries the language of the text. The function `decimal_separator` gives the decimal separator of a language. It is a point in English and a comma in French.

### Lines of an item described from its row

`d2r-core` `describe/table_rows.rs` describes the properties of a row of `uniqueitems.txt` or `setitems.txt`. The route [`GET /reference`](api.md#item-described-from-the-tables) serves these lines through `describe_reference`.

[`describe_reference`](#whole-description-of-an-item-from-the-tables) joins two readings of a row. Two functions give these readings. Neither one calls the other:

| Function | What it reads | What it gives |
|---|---|---|
| `ItemDescriber::describe_rows` | all the properties of an item together | the lines, with the ranges |
| `Properties::effect`, see [Properties of an item read from its row alone](#properties-of-an-item-read-from-its-row-alone) | one property alone | what a saved item would hold, with the minimum of a range |

| Function or type | What it does |
|---|---|
| `ItemDescriber::describe_rows(rows, language)` | the lines of a list of properties. Each property comes with its index in its row |
| `RowsDescription` | `lines`, in the order of the game. `without_line` gives the index of each property without line, and the reason |
| `RowLine` | `text`, and `range` when the line has one range |
| `WithoutLine::NoText` | the game has no text for the property |
| `WithoutLine::OtherFunction` | a function of `OTHER_FUNCTIONS`: 12, 14, 19, 20, 23, 24 or 36. `Properties::effect` reads it |
| `WithoutLine::UnknownCode` | the code has no row in `properties.txt` |
| `WithoutLine::UnknownValue` | the row does not tell the value that the card shows, or neither `STAT_FUNCTIONS` (`properties.rs`) nor `OTHER_FUNCTIONS` holds the function |

`describe_rows` leaves out more properties than `Properties::effect`. These are the properties of the unique and set items without line:

| Property | `describe_rows` | `Properties::effect` | Expansion | Reign of the Warlock |
|---|---|---|---|---|
| no text in the game | `NoText` | its statistics | 42 | 42 |
| a function of `OTHER_FUNCTIONS`, except the next row | `OtherFunction` | its effect | 92 | 93 |
| a monster without a name (function 24) | `OtherFunction` | `None` | 0 | 1 |
| a code without row in `properties.txt` | `UnknownCode` | `None` | 4 | 44 |
| a skill cast at the level 0 | `UnknownValue` | `None` | 7 | 7 |

The last three rows are all the `None` of `Properties::effect`: 11 in the Expansion and 52 in Reign of the Warlock.

The description of a saved item and the one of a row share the same code. A line is built once, from the values that each statistic can take. Nothing describes a row at its minimum, then at its maximum. The two results could have different lines.

```mermaid
flowchart LR
  I[saved item] --> P[describe_properties]
  T[row of a table] --> R[describe_rows]
  T --> W[describe_reference]
  P -->|"one value, PerLevel::At(level)"| L[described_lines]
  R --> S[lines_as_saved]
  W --> S
  S -->|"a range, PerLevel::Rule"| L
  L --> C[lines, with their range and their stats]
```

| Function or type | File in `describe/` | What it does |
|---|---|---|
| `Span` | `span.rs` | the values of a statistic, from `min` to `max`. They are equal for a saved item |
| `SpanStat` | `stats.rs` | a statistic with its `Span`. `rolls` lists the properties whose rolls give its values. It is empty for a fixed value |
| `SpanStat::always_equals` | `stats.rs` | whether two statistics have the same value in every copy: equal spans and the same `rolls`. The groups and the pairs read it |
| `ItemDescriber::described_lines` | `stats.rs` | merges the statistics, joins the pairs and the groups, then sorts the lines |
| `only_range` | `stats.rs` | the range of a line, when it writes exactly one |
| `PerLevel` | `stats.rs` | how a value per level is written: at a level of character, or as its rule |
| `ItemDescriber::per_level_rule` | `stat.rs` | the text of a rule, with an `Arg::Fraction`, followed by the string `ModStre10c` ("Per Level") |
| `rows_stats` | `table_rows.rs` | the statistics of each property of a list (`RowStats`). For a property without statistics, the reason. `describe_rows` and `described_properties` call it |
| `lines_as_saved` | `table_rows.rs` | the lines of these statistics, in the order of a save |
| `row_stats` | `table_rows.rs` | the statistics of a property. It calls `Properties::stats` twice: for the lowest value, then for the highest. The highest value is the maximum when `Properties::roll` says that the property is a roll. Otherwise it is the minimum again |
| `with_known_value` | `table_rows.rs` | refuses a property whose row does not give the value shown. See the cases below |

`with_known_value` refuses three cases:

- a skill cast at the level 0;
- a value per level without parameter, when the minimum and the maximum differ. When they are equal, they give the value;
- a range that starts below 0 and ends at 0 or above.

`RowLine.range` holds the numbers that the text writes:

| Line | `range` |
|---|---|
| fixed, or per level | `None` |
| one roll, even for several statistics | the range of the roll |
| several rolls added on the same statistics, `All Resistances +(11-25)` | the range of the sum |
| a damage with one end rolled, `Adds 1-(12-15) lightning damage` | the range of this end |
| a damage with both ends rolled, `Adds (5-10)-(20-30) damage` | `None`: one range cannot express both |
| a text that shows another number than the saved one | the range after the conversion of `shown` (`stat.rs`): 10 to 20 for a reduction from -20 to -10 |

Before it builds the lines, `lines_as_saved` sorts the statistics by identifier, then by layer. A save holds them in this order.

| Test | File | What it checks |
|---|---|---|
| `every_unique_and_set_item_is_described` | `tests/table_rows_of_the_game.rs` | every row of both kinds of game: the number of lines, of ranges and of properties without line, for each reason. Both ends of a range give the same statistics |
| `every_own_bonus_of_a_set_item_is_described` | the same file | each own set bonus gives one line |
| `the_items_of_the_reference_saves_have_the_lines_of_their_rows` | `tests/table_rows_reference_saves.rs` | for each unique and set item of the reference saves, the row gives the lines of the item. The values of the item replace the ranges |

The last test has limits:

- It reads the statistics of the item alone, without its set bonuses and its sockets.
- It compares a value per level by its place only.
- It names nine items whose fixed values are not those of their row in Reign of the Warlock. Their lines are those of the row of the Expansion.
- It only counts the items whose row has a property that `describe_rows` leaves out. It does not compare their lines.
- It names one item that misses a value rolled by its row, The Atlantean. It does not compare its lines.

### Ligatures in the searched text

`word_list` of `d2r-core` `search` cuts a text into words, in these steps:

1. It calls `normalize`. This function removes the accents and lowers the capitals. It writes `’` as `'` and a no-break space as a space.
2. It calls `spell_ligatures`, which writes `œ` as `oe` and `æ` as `ae`.
3. It cuts the text into words, at every character that is neither a letter nor a number. An apostrophe is such a character.

Both sides of the search go through `word_list`:

- `words` calls it for the searched text of an item. It also calls it for the name of an entry of the catalogue. `search_names` of `d2r-core` `collection_catalogue/search.rs` searches these names.
- `parse_query` calls it for each part of the query, through `alternative`.

`normalize` itself keeps the ligatures, because it also gives the keys of the runewords. The search must not change them:

| Use of `normalize` | Function | File |
|---|---|---|
| key of the group of a runeword | `copies_key` | `d2r-app` `scan/item_search.rs` |
| copies of a runeword, found by its name | `runeword_info` | `d2r-app` `scan/read_queries.rs` |
| key of a runeword in the catalogue of the collection, from its English name | `build` | `d2r-core` `collection_catalogue.rs` |
| entry of a runeword in the catalogue, found by its name in the language of the items | `of_entries` (the index), `key_of` (the reading) | `d2r-core` `collection_catalogue.rs` |

The filters of the front end go through `normalizeSearchText` of `frontend/src/searchText.ts`. It makes the replacements of `normalize` (`plainText`, same file), and writes the ligatures as two letters. It does not cut the text into words. No sort uses it.

`nameFilter`, in the same file, serves the filter of the characters and "Find by name". It first cuts the text into parts, at the spaces. It then cuts each part into words, at every character that is neither a letter nor a digit. It looks for each part anywhere in the name. The steps and the callers of both functions are in [frontend.md](frontend.md#shared-helpers).

### Ligatures in the sorted names

Two functions of `d2r-core` `search` give the place of a name:

- `spell_ligatures(s)` writes each ligature as its two letters and changes nothing else. A capital ligature gives a capital, then a small letter: `Œ` gives `Oe`, `Æ` gives `Ae`. The search uses it too, through `word_list`.
- `sort_text(name)` calls `normalize`, then `spell_ligatures`. So the order ignores accents and capitals.

Some lists do not use `sort_text`. They compare the names as they are written, or in lower case. They only add `spell_ligatures`. The table gives the text that each list compares:

| List | Compared text | Function | File in `d2r-app` |
|---|---|---|---|
| results of the item search, by name or by owner | `sort_text` | `sort_key` | `scan/item_search.rs` |
| copies of a group of results, by owner | `sort_text` | `group` | `scan/item_search.rs` |
| copies of a unique or of a runeword, by owner | `sort_text` | `sorted_owners` | `scan/read_queries.rs` |
| copies of an entry of the collection, by owner | `sort_text` | `copies` | `collection/collection_view.rs` |
| copies of a set item, by owner | the name as it is written | `set_info` | `scan/read_queries.rs` |
| skill bonuses, by source then by target | the name as it is written | `SkillNames::bonuses` | `scan/skills_dto.rs` |
| favourite lists | the name in lower case | `FavouritesService::lists` | `favourites/favourites_service.rs` |
| archive folders, in the order of the scan | the name in lower case | `with_archive_folders` | `scan/snapshot.rs` |
| archive folders where the buffer looks for an item | the name in lower case | `folders` | `item_move/buffer.rs` |
| folders named when a restore is refused | the name as it is written | `current` | `backup/restore.rs` |

The front end sorts some names itself, with `localeCompare`, a function of the browser. This function reads `œ` as `oe`, `æ` as `ae` and `ß` as `ss`. This holds in English, French and German. Some languages of a browser sort `æ` or `œ` after `z`, such as Danish, Norwegian and Swedish. The front end sorts these names with it:

| Names | File in `frontend/src/components` | Language of the order |
|---|---|---|
| the list of the characters | `characters/CharactersView.vue` | the language of the interface |
| the folders of a backup, in the "Restore" window | `backups/BackupRestore.vue` | the language of the browser |
| the stacks of the shared stash, in the order of the game, then by name | `stash/StashStacks.vue` | the language of the browser |

### Sockets in the searched text

`SOCKET_WORDS` of `d2r-core` `search` is the only list of the words of the sockets. Its words are in lower case, without accents. `search::normalize` puts the searched text and the query in this form. So `châsse` and `chasse` are the same search.

`socket_text(count)` writes the number before each word. For an item with 2 sockets, the text is:

`2 socket 2 sockets 2 socketed 2 serti 2 chasse 2 chasses 2 emplacement 2 emplacements`

The words are fixed, like "ethere ethereal" for an ethereal item. The user never sees this text, so it is not in the translation files.

`parse_query` reads a query in these steps:

1. `normalize` removes the accents and the capitals.
2. `split_terms` separates the terms.
3. `join_socket_counts` looks for a term made of digits only. It joins this term and the next one when the next one is in `SOCKET_WORDS`. `2 châsses` becomes the phrase `2 chasses`.
4. `parse_query` cuts each term at the `|`.
5. `alternative` reads the `-` at the start of each part. It then cuts the part into words with `word_list`. This function also writes the ligatures as two letters.

Step 3 compares whole terms. A term with a `|` or a `-` is never joined. The quoted phrases give these searches:

| Search | Query |
|---|---|
| 2 or 3 sockets | `"2 sockets\|3 sockets"` |
| sockets, but not 2 | `sockets -"2 sockets"` |

## Game rules about items

Where the rules come from, in the repository:

| Origin | Folder |
|---|---|
| the data tables of the game, embedded in the binary | `backend/crates/d2r-game-data/donnees/` |
| the reference saves on which the save format was established | `backend/testdata/saves/` |

| Rule | Crate | Module, function or field | What it does |
|---|---|---|---|
| Item bases | `d2r-game-data` | `codec_tables`, `save_codec` | read the tables of the bases and of the types |
| Item bases | `d2r-game-data` | `codec_tables` `ItemBase.defense`, `durability`, `throw_damage` | the defense range, the durability and the throw damage of a base (below) |
| Whole description of an item from the tables | `d2r-core` | `describe::reference` `ItemDescriber::describe_reference` | builds the whole description of a unique or set item from its key. See [Whole description of an item from the tables](#whole-description-of-an-item-from-the-tables) |
| Base of an item described from the tables | `d2r-core` | `describe::reference_base` `ItemDescriber::reference_base` | builds the base part of a unique or set item from its key (below) |
| Item bases | `d2r-core` | `DescribedItem.invWidth` / `invHeight` | the size of the item in a grid, served by the API |
| Item types | `d2r-game-data` | `CLASS_CODES` | the list of the class codes, in the order of the class identifiers of the saves |
| Grids | `d2r-core` | `placement::Grid` | the grids and their sizes |
| Grids | | [`UNKNOWN_SIZE`](api.md#unknown-size) | the API code of the refusal to move an item of unknown size |
| Where an item lies | `d2r-save` | `item` | reads the mode, the page, the body slot and the cell of an item |
| Where an item lies | `d2r-core` | `scan_labels::character_location` | turns them into the location of the item |
| Equipment slots | `d2r-core` | `placement::equipment` | the slots that take a type; served as `DescribedItem.equipSlots` |
| Equipment slots | `d2r-core` | `first_free_slot` | finds the first free slot that takes an item. Without one, it gives a refusal, chosen as shown below |
| Hands | `d2r-core` | `check_hands` | checks the rules of the two hands |
| Hands | `d2r-core` | `placement::equipment`, `EquipmentTypes.quivers` | the two pairs quiver / weapon, with the descendants of each type in `itemtypes.txt` |
| Hands | `d2r-core` | `held_with_a_grimoire` | checks the exception of the Warlock: a two-handed weapon next to a grimoire. `check_hands` calls this function |
| Hands | `d2r-core` | `takes_a_grimoire` | tells whether a class can hold a two-handed weapon with a grimoire. Only a Warlock can, and not with a bow nor a crossbow. `held_with_a_grimoire` and `check_hands` call this function |
| Hands | `d2r-core` | `EquipRefusal::NeedsBothHands` | the general refusal: a two-handed weapon needs the other hand free |
| Hands | `d2r-core` | `EquipRefusal::OnlyAGrimoire` | the refusal for a Warlock: only a grimoire goes next to a weapon that `takes_a_grimoire` accepts |
| Hands | `d2r-app` | `equip_message` of `item_move::move_error_reports` | writes the text of each refusal. The API code is always [`EQUIP_REFUSED`](api.md#equip-refused) |
| Hands | `d2r-core` | `EquipmentTypes.grimoires` | the type `grim` (grimoires) and its descendants in `itemtypes.txt` |
| Hands | `d2r-core` | `EquipmentTypes::is_launcher` | whether a base is a bow or a crossbow. The exception of the Warlock does not cover these weapons |
| Requirements | `d2r-core` | `check_equip` | checks an item against its wearer. It computes the requirements of the item with `describe::required_attributes`, the single place of the rule |
| Requirements | `d2r-core` | `placement::attributes` | the effective strength and dexterity of a wearer, read by `check_equip` |
| Requirements | `d2r-core` | `EquipWarning::Strength` / `Dexterity`, `MoveWarning` | the warnings: `required` is the requirement, `actual` the effective value, `base` the base value |
| Requirements | `d2r-core` | `DescribedItem.strengthReq` / `dexterityReq` | the requirements of the description |

The fields of `ItemBase` read from optional columns:

| Field | Value | `None` when |
|---|---|---|
| `defense`, `throw_damage` | the two ends | one of the two columns is empty, negative, invalid, or missing from the table of the base |
| `durability` | the number of the column | the column is empty, negative, invalid, or missing from the table of the base |

`first_free_slot` tries the slots one by one, in the order of their numbers. `Character.weapon_set_in_hand` is the weapon set in hand at the last save. The two hands of the other set come last. When no slot takes the item, the refusals it met decide which one it returns:

| Refusal met on a slot | What `first_free_slot` does |
|---|---|
| `EquipRefusal::WrongSlot`: the slot does not take the type of the item | ignores it |
| `EquipRefusal::NotAMercenarySlot`: the mercenary does not use this slot, whatever the item | ignores it |
| `EquipRefusal::SlotTaken` | returns it only when it met no other refusal |
| any other refusal | returns the first one it met |

`check_hands` checks the two hands in this order:

1. The quivers.
2. The two-handed weapons. The table below gives the refusal.
3. The two weapons.

| Two-handed weapon refused | Refusal |
|---|---|
| `takes_a_grimoire` accepts the weapon of at least one hand | `EquipRefusal::OnlyAGrimoire` |
| any other case | `EquipRefusal::NeedsBothHands` |

So a Warlock gets `NeedsBothHands` with a bow or a crossbow, even next to a grimoire. A weapon that `takes_a_grimoire` accepts in the other hand gives `OnlyAGrimoire`.

`check_mercenary_equip` checks a mercenary and does not call `check_hands`. It gives `EquipRefusal::NeedsBothHands` when one of the two items is two-handed. It checks the class of the item before the taken slot.

These tests of `placement/equipment.rs` check the two-handed weapons and the grimoires, for a Warlock and for the other classes:

| Test | What it checks | Result |
|---|---|---|
| `a_warlock_holds_a_two_handed_weapon_with_a_grimoire` | a staff, an axe and a two-handed sword, each with a grimoire | accepted |
| `a_grimoire_does_not_free_a_two_handed_weapon_for_another_class` | a staff (`6cs`, Elder Staff) with a grimoire (`wa6`, Burnt Text), for each of the seven other classes | refused |
| `a_barbarian_holds_a_one_or_two_handed_sword_with_a_grimoire_as_any_class_item` | a barbarian with a `1or2handed` sword (`2hs`, Two-Handed Sword) and a grimoire: the sword takes one hand only | accepted. The grimoire gives the class warning |
| `a_warlock_holds_no_bow_nor_crossbow_with_a_grimoire` | a bow, an Amazon bow and a crossbow | refused |
| `a_warlock_holds_only_a_grimoire_next_to_a_two_handed_weapon` | a staff or a two-handed sword, next to a shield (`buc`), the class shield of the Paladin (`pa1`) or of the Necromancer (`ne1`), a one-handed weapon (`hax`), a two-handed axe (`lax`) or a bow (`sbw`) | refused, `OnlyAGrimoire` |
| `a_bow_or_a_crossbow_of_a_warlock_needs_the_other_hand_free` | a bow, an Amazon bow and a crossbow, each with a shield or a one-handed weapon | refused, `NeedsBothHands` |
| `a_two_handed_weapon_of_another_class_needs_the_other_hand_free` | a staff with a shield, for each of the seven other classes | refused, `NeedsBothHands` |
| `a_quiver_next_to_a_two_handed_weapon_of_a_warlock_still_asks_for_its_launcher` | a staff with arrows (`aqv`) | refused, `QuiverMismatch` |
| `a_grimoire_goes_in_a_free_hand_like_a_shield` | a grimoire alone, or with a one-handed weapon | accepted |
| `the_reference_warlock_can_equip_again_its_staff_and_its_grimoire` | the same rule on the reference save `Eikar.d2s` | accepted |

These tests of `placement/equipment.rs` check `first_free_slot`:

| Test | What it checks | Result |
|---|---|---|
| `a_ring_goes_to_the_first_free_ring_slot` | a ring, with no ring worn, then with one on the right | the right ring slot, then the left one |
| `an_item_without_a_slot_goes_to_a_hand_of_the_set_in_hand_then_of_the_other_one` | a dagger and a shield, with each weapon set in hand | the hands of the set in hand, then those of the other set |
| `the_first_free_hand_of_the_mercenary_does_not_follow_the_set_in_hand` | a spear for a desert mercenary, the weapon set II of its character in hand | the right hand, then refused, `EquipRefusal::SlotTaken` |
| `the_first_free_slot_comes_with_its_warnings` | a helm above the level of the character | the head, with the level warning |
| `a_two_handed_weapon_goes_to_the_first_set_whose_other_hand_is_free` | an axe (`lax`), with a shield in the left hand | the right hand of the second weapon set |
| `a_shield_refused_by_the_first_weapon_set_goes_to_the_second_one` | a shield next to a staff, for each class, with an empty second weapon set | the right hand of the second weapon set |
| `a_shield_refused_by_the_free_hand_of_a_warlock_says_that_only_a_grimoire_goes_there` | a Warlock with a staff in either hand and a full second weapon set | refused, `EquipRefusal::OnlyAGrimoire` |
| `an_item_refused_by_a_free_hand_gives_the_rule_of_the_hands_for_every_class` | the same with a staff in the right hand, for the seven other classes. Then a second weapon, and arrows next to a crossbow | refused, `EquipRefusal::NeedsBothHands`, then `EquipRefusal::TwoWeaponsNotAllowed` and `EquipRefusal::QuiverMismatch` |
| `the_free_hand_of_the_second_set_gives_its_rule_when_the_first_set_is_full` | a Warlock with a full first weapon set and a staff in the second one | refused, `EquipRefusal::OnlyAGrimoire` |
| `of_two_free_hands_refused_by_a_rule_the_first_one_gives_the_refusal` | a staff, with arrows in the first weapon set and a bow in the second one | refused, `EquipRefusal::QuiverMismatch` |
| `a_shield_finds_its_slot_taken_when_every_hand_is_taken` | a shield, with the four hands taken | refused, `EquipRefusal::SlotTaken` |
| `an_item_whose_slots_are_all_taken_finds_its_slot_taken` | a third ring | refused, `EquipRefusal::SlotTaken` |
| `an_item_no_slot_takes_is_refused_by_every_slot` | a rune, then a ring for a missing mercenary | refused, `EquipRefusal::NotEquippable`, then `EquipRefusal::NoMercenary` |
| `the_mercenary_gets_the_first_free_slot_its_own_rules_allow` | a cap, an armour and a spear for a desert mercenary, then a second armour | the head, the torso and the right hand, then refused, `EquipRefusal::SlotTaken` |
| `the_mercenary_refuses_what_its_rules_refuse_on_every_slot` | a ring, a sword and an Amazon spear for a desert mercenary | refused, `EquipRefusal::MercenaryCannotUse`, and `EquipRefusal::ClassRestricted` for the Amazon spear |
| `the_free_hand_of_a_barbarian_mercenary_gives_the_rule_of_the_hands` | a sword next to a two-handed sword | refused, `EquipRefusal::NeedsBothHands` |

### Base of an item described from the tables

`ItemDescriber::reference_base(key, language)` describes a unique or set item without an item of a save. It reads the tables of its describer. These tables are those of the kind of game given to `ItemDescriber::game(kind)`.

| Type of `describe::reference_base` | What it is |
|---|---|
| `ReferenceBase` | the base part: names, size, requirements, defense, damage, durability |
| `BaseRange` | the two ends `min` and `max` of the defense or of a damage |
| `ReferenceBaseError` | the reason of a refusal (below) |

Some fields of `ReferenceBase` have the name of a field of `DescribedItem`. They have the same meaning and the same values, except those listed below.

The key is the one of the catalogue of the collection: `unique:<id>` or `set:<id>`. `reference_base` does not ask the catalogue. So it also describes an item that the catalogue leaves out.

| Error | When |
|---|---|
| `UnknownItem { key }` | the key names no unique nor set item of the tables |
| `UnknownBase { key, code }` | the tables have the row, not its base |

The key of a rune or of a runeword gives `UnknownItem`. An identifier with another spelling than in the catalogue, such as `unique:0217`, gives it too. Dreadfang gives `UnknownBase` in the Expansion, because its `code` is empty there.

An owned item and an item described from the tables share these functions:

| Function | What it computes | From |
|---|---|---|
| `required_level::complete_level` | the required level | the level of the quality, the level of the base, the highest level of what the item carries, the levels added |
| `ItemDescriber::skill_level` | the highest level required by the skills that the item gives | the statistics 97 and 107 (below) |
| `RequiredAttributes::of_base` | the required strength and dexterity | the base, the requirement percent, the ethereal state, the requirements of the socketed items |
| `ItemDescriber::required_class` | the required class, with its name | the base |
| `described_item::quality` | the key and the label of a quality | the quality |

`skill_level` counts a level for each skill that these statistics give:

| Statistic | Level counted |
|---|---|
| 97, `item_nonclassskill` | the required level of the skill, plus 6 |
| 107, `item_singleskill` | the required level of the skill |

An owned item holds these statistics. For an item described from the tables, the properties of its row give them.

`fixed_requirement_percent` gives the requirement percent of a row. It adds up the statistic 91 of the properties whose two bounds are equal. It reads this statistic through `Properties::stats`.

These fields differ from `DescribedItem`:

| Field | Difference |
|---|---|
| `defense` | the range of the base. `DescribedItem.defense` is one number, the saved one. Neither counts the Enhanced Defense of the item. A copy with an Enhanced Defense holds the highest value of the base plus 1, so it is above the range |
| `level_req` | a skill picked at random does not count. It counts for an owned copy, which holds the skill picked. The result is the same today: Ormus' Robes asks 75 in both cases |
| `max_durability` | `None` for 0. `DescribedItem.max_durability` can be 0 |
| `key`, `one_hand_damage`, `two_hand_damage`, `throw_damage` | `DescribedItem` has none of them |

In Rust, `max_durability` of `ReferenceBase` is an unsigned integer.

Tests:

| Test | File | What it checks |
|---|---|---|
| `every_unique_and_set_item_of_the_catalogue_has_a_base_part` | `d2r-core` `tests/reference_base.rs` | every unique and set item of the catalogue of each kind of game, with the numbers of items |
| `the_base_part_of_an_owned_item_agrees_with_its_description` | same file | the owned items of the reference saves that are not ethereal. An item whose base is not the one of its row is only named (Goldwrap) |
| `the_defense_of_the_owned_ethereal_armours_is_half_more_than_that_of_their_base` | same file | the saved defense of the eleven ethereal armours of the reference saves. Five have an Enhanced Defense: theirs is `ethereal_value(max + 1)`, `max` being the highest defense of the base. The defense of the six others is between `ethereal_value(min)` and `ethereal_value(max)` |
| `an_ethereal_armour_has_half_more_defense_than_its_base` | `describe/reference_base.rs` | `base_part` with the ethereal state forced on Skullder's Ire, since no armour is always ethereal: 337 to 364 instead of 225 to 243 |
| the tests of the module | `describe/reference_base.rs` | named items: an armour, weapons, a bow, a thrown weapon, a shield, a class item, a set item, two uniques whose skill raises the required level |

### Whole description of an item from the tables

The rule: [Whole description of an item from the tables](../functional/business-rules.md#whole-description-of-an-item-from-the-tables).

`ItemDescriber::describe_reference(key, language)` gives the whole description of a unique or set item. It is in `d2r-core` `describe/reference.rs`. It returns the same errors as `reference_base` (`ReferenceBaseError`).

The route [`GET /reference`](api.md#item-described-from-the-tables) serves this description:

| Crate | Function | What it does |
|---|---|---|
| `d2r-http` | `router::collection::reference` | reads the parameter `key` and the snapshot |
| `d2r-app` | `collection::reference_item::reference_item` | calls `describe_reference` with the kind of game and the item language of the snapshot |
| `d2r-app` | `collection::collection_error_reports` | gives [`NOT_FOUND`](api.md#not-found) to both errors, with the text `error.notFound.reference` |

```mermaid
flowchart TD
  K[key] --> R["row_and_base<br/>row and base"]
  R --> D["described_properties<br/>properties of the row,<br/>own bonuses that always count"]
  R --> S["described_set_bonuses<br/>set items only"]
  S -->|each group of bonuses| D
  D --> P[lines, sockets, ethereal state, number not described]
  P -->|ethereal state| B["base_part<br/>names, size, requirements, base values,<br/>half more defense and damage if ethereal"]
  P --> I[ReferenceItem]
  B --> C["describe_reference<br/>durability: none if indestructible,<br/>else halved plus 1 if ethereal"]
  P -->|indestructible, ethereal state| C
  C --> I
  S --> I
```

| Type of `describe::reference` | What it is |
|---|---|
| `ReferenceItem` | the description. Its field `base` is a `ReferenceBase` |
| `ReferenceProperty` | a line: `text`, `min`, `max` |
| `ReferenceSetBonus` | a group of bonuses: `pieces`, `full`, `own`, `lines` |

- The JSON writes the fields of `base` at the same level as the other fields of the description.
- A line has `min` and `max` when it has one range. Otherwise the JSON leaves them out.

Three fields tell the kind of a group:

| Group | `pieces` | `full` | `own` |
|---|---|---|---|
| own bonuses by number of pieces | the number | `false` | `true` |
| own bonuses by given piece | left out of the JSON | `false` | `true` |
| partial bonuses of the set | the number | `false` | `false` |
| bonuses of the full set | left out of the JSON | `true` | `false` |

`base_part` gives the durability of the base. `describe_reference` then changes it:

| Item | `max_durability` |
|---|---|
| indestructible, ethereal or not | `None` |
| always ethereal, not indestructible | half that of the base, rounded down, plus 1 |
| other | that of the base |

An item is indestructible when its statistics hold `item_indesctructible`.

How `described_properties` reads a list of properties:

1. `rows_stats` gives the statistics of the properties it can read.
2. `Properties::effect` reads the others (`WithoutLine::OtherFunction`).
3. The statistics of these effects join the first ones. So `lines_as_saved` puts the charges, the indestructible line and the monster at the place of a saved item.
4. `insert_line` (`stats.rs`) adds the text of a random skill or class. The line takes the priority of the statistic that a save would hold.
5. `undescribed` counts the properties that cannot be described.

A property counts in `undescribed` in one of these cases:

- its code is unknown;
- its value is unknown;
- `Properties::effect` gives `None`.

| Function | File | What it does |
|---|---|---|
| `ItemDescriber::row_and_base` | `reference_base.rs` | the row of a key and its base. `reference_base` calls it too |
| `ItemDescriber::base_part` | `reference_base.rs` | builds the `ReferenceBase` of a row. For an ethereal item, it lowers the required strength and dexterity by 10. It raises the defense and the damage by half |
| `ethereal_value` | `codec_tables.rs` | raises a defense or a damage by half, rounded down. `Weapon::damage` calls it too, for the damage of a wearer |
| `UniquesAndSets::own_bonus_condition` | `uniques_and_sets.rs` | what an own bonus list needs: `OwnBonusCondition::Pieces` or `OwnBonusCondition::Piece`. `placement::attributes` calls it too, for the statistics of a wearer |
| `SetItemDef::permanent_bonuses` | `uniques_and_sets.rs` | the own bonuses that always count: those of an item whose `add func` is empty. `describe_reference` reads them with the properties of the row |
| the text `setBonus.withPiece` | `translations/en.json`, `fr.json` | the line of a bonus followed by the piece it needs |

Tests:

| Test | File | What it checks |
|---|---|---|
| `every_unique_and_set_item_of_the_catalogue_is_described`, `every_unique_and_set_item_of_the_tables_is_described` | `tests/reference_items.rs` | every item of both kinds of game: the numbers of lines, of ranges, of groups of bonuses and of properties not described |
| `the_two_set_items_without_a_list_show_their_own_bonuses_among_their_properties` | same file | the exact list of the items whose own bonuses have an empty `add func`. Then every property line of these two items, in English and in French |
| `the_items_left_out_by_the_rows_have_the_lines_of_their_reference_description` | `tests/table_rows_reference_saves.rs` | the items of the reference saves that `describe_rows` does not describe whole |
| `an_item_always_ethereal_has_the_requirements_of_its_copy` | same file | the required strength and dexterity of the saved Ethereal Edge and Wraithflight. The description of Ethereal Edge has no durability, that of Wraithflight has 9. Each copy holds the durability that `reference_base` gives |
| `an_item_always_ethereal_has_half_more_damage_than_its_base` | `describe/reference.rs` | the damages of the four uniques that are always ethereal |
| `an_ethereal_item_has_half_more_defense_or_damage_rounded_down` | `codec_tables.rs` | `ethereal_value` on 0, 1, 6 and 7: 0, 1, 9 and 10 |
| `an_indestructible_item_has_no_durability_and_keeps_its_line` | `describe/reference.rs` | Immortal King's Stone Crusher and Crown of Ages |
| `the_own_bonuses_of_a_set_item_are_the_lists_its_copy_saves` | `tests/table_rows_reference_saves.rs` | the own bonuses of the saved set items |
| `some_reference_items_match_their_golden_file_in_every_language` | `tests/golden_reference.rs` | the whole description of twelve items |
| `an_item_that_no_save_holds_is_described_in_the_language_of_the_items` | `d2r-app` `collection/reference_item.rs` | Gheed's Fortune in French, with the interface in English |
| `the_item_is_read_in_the_tables_of_the_mode_shown` | same file | Dreadfang: described in Reign of the Warlock, refused in the Expansion |
| `every_unique_and_set_item_described_from_the_tables_respects_the_contract` | `d2r-http` `router/collection/tests.rs` | the answer of the route for every unique and set item of the catalogue of each kind of game, against `openapi.yaml` |
| golden files `reference-*` and `error-reference-*` | `backend/testdata/golden/api/` | the route, through the assembled application |

### Tables of each kind of game

The rule: [Tables of each kind of game](../functional/business-rules.md#tables-of-each-kind-of-game).

Two types are named `CodecTables`:

| Type | Crate | Use | How it is reached |
|---|---|---|---|
| `d2r_game_data::save_codec::CodecTables` | `d2r-game-data` | reading a save | `CodecTables::for_version(version)`: the tables of a save version, the same for both kinds |
| `d2r_game_data::codec_tables::CodecTables` | `d2r-game-data` | describing an item | `CodecTables::game(kind)`: the tables of a kind of game. `known_items::knows` tells whether they know the base of an item |

| Part | Crate | Module, function or type | What it does |
|---|---|---|---|
| Reading | `d2r-game-data` | `CodecTables::for_version` of `save_codec` | the codec of the save version reads both kinds |
| Codec tables of the Expansion | `d2r-game-data` | `SOURCES_105_EXPANSION` | the texts of `codec/105-expansion/`. The reading of a save never uses this constant. Only `CodecTables::game(GameKind::Expansion)` of `codec_tables` parses it, for the description. The test `codec_tables_per_kind.rs` of `d2r-game-data` reads the files on its own |
| Loader | `d2r-game-data` | `per_kind::PerKind` | two tables. Each one is parsed on its first use (`LazyLock`). `get(kind)` gives the table of a `GameKind` |
| Loader | `d2r-game-data`, `d2r-core` | `per_kind::excel!` (one in each crate) | the path of a table in `donnees/excel/expansion/` or `donnees/excel/reign-of-the-warlock/` |
| Tables | `d2r-game-data` | `<Table>::game(kind)` | the set of a kind: `CodecTables` of `codec_tables`, `Affixes`, `Experience`, `States` |
| Tables | `d2r-core` | `<Table>::game(kind)` | the set of a kind: `UniquesAndSets`, `Runewords`, `Properties`, `Gems`, `Mercenaries`, `Missiles`, `SkillsAndClasses` |
| Describer | `d2r-core` | `ItemDescriber::game(kind)` | gathers the tables of a kind. `property_stats` and `socketed_properties` of `placement::attributes` take it |
| Kind of a character | `d2r-core` | `GameKind::describing` | `of_game_version`, else `GameKind::Warlock` |
| Kind of a stash | `d2r-core` | `GameMode::of_shared_stash` | from the file name |
| Equipment slots | `d2r-core` | `EquipmentTypes` of `placement::equipment` | one set, read from `itemtypes.txt` of Reign of the Warlock (see the tables kept once, below) |
| Scan | `d2r-app` | `scan::character_scan`, `scan::stash_scan` | each save takes the tables of its kind. `MiscItems::hides` and `is_hidden` take the kind |
| Move, buffer | `d2r-app` | `save_kind` of `item_move::move_service`, `ReadSave::kind` of `item_move::buffer` (the save read by the buffer) | the kind of the save that holds the item |
| Snapshot reads | `d2r-app` | `set_info`, the wall of the collection, the export | the kind of the mode shown (`Snapshot.game_mode`) |

The kind comes from the save itself. So the parse cache and the scan fingerprint need no change.

Tables kept once, for both kinds:

| Table | Module | Why one copy | Can a save of the Expansion read a value that differs? |
|---|---|---|---|
| reading tables of version 105 | `d2r-game-data` `save_codec` (`TABLES_105`) | both kinds write their items with the same fields and widths | no |
| game texts (`donnees/strings/`) | `d2r-game-data` `StringTable::game` | they are not tables of a kind of game. One set of text files serves both kinds. The tables of each kind give the keys to look up | no: the key comes from the tables of the kind |
| item types of the equipment | `d2r-core` `EquipmentTypes` of `placement::equipment` | the two kinds differ only for `csch` (the type of `cs2`, Reign of the Warlock only) and the column `Class` of `warl` and `grim` (empty in the Expansion) | no: no base of the Expansion has these types |
| collection catalogue | `d2r-core` `collection_catalogue` (`TABLES_CATALOGUE`) | only Reign of the Warlock has `disableChronicle`. So the base catalogue is built once, from the tables of Reign of the Warlock. The Expansion leaves out the same items. The lists `WARLOCK_ONLY_LIST` and `EXPANSION_ONLY_LIST` make the difference. Each kind of game removes the list of the other kind from the base catalogue (see [One catalogue per kind of game](#one-catalogue-per-kind-of-game)) | not applicable: each kind leaves out its own list |
| names of the Chronicle sources | `d2r-game-data` `chronicle_sources` | game texts. The Chronicle only exists in Reign of the Warlock. The name of a rare item uses these texts too, in both kinds of game | no |
| quest and level names | `d2r-game-data` `quest_names` | game texts | no |

The runewords of each kind (`Runewords::game`) are named with the same game texts.

Tests:

| Test | File | What it checks |
|---|---|---|
| `each_kind_of_game_has_its_own_…` | each table module of `d2r-game-data` and of `d2r-core` | one value per kind, e.g. `lvl req` of The Battlebranch 25 / 17 |
| `the_required_level_of_a_unique_is_that_of_the_tables_of_its_kind_of_game` | `describe/described_item.rs` | The Battlebranch 25 / 17, The Atlantean 42 / 35 |
| `a_row_of_reign_of_the_warlock_only_is_an_unknown_row_in_the_expansion` | `describe/described_item.rs` | unique 430 in the Expansion: no unique, no panic |
| `the_lines_are_ordered_by_the_priorities_of_the_kind_of_game` | `describe/stats.rs` | "Indestructible" and "chance to cast" in both orders |
| `the_full_set_bonuses_are_those_of_the_tables_of_the_kind_of_game` | `statistics.rs` | Isenhart's Armory and Angelical Raiment worn whole |
| `the_crafted_sunder_charm_is_only_in_the_tables_of_reign_of_the_warlock` | `codec_tables.rs` | `cs2` in the tables of Reign of the Warlock, not in those of the Expansion |
| `a_base_of_reign_of_the_warlock_only_is_unknown_to_the_expansion` | `known_items.rs` | `cs2` unknown to the Expansion, alone or in a socket |
| `a_character_is_described_with_the_tables_of_its_kind_else_of_reign_of_the_warlock` | `game_kind.rs` | an unknown game version is described with the tables of Reign of the Warlock |
| `an_occupant_of_a_base_unknown_to_its_tables_takes_its_size_in_reign_of_the_warlock` | `placement/occupancy.rs` | `cs2` takes 1 × 3 cells in a grid of the Expansion |
| `an_item_of_a_base_unknown_to_the_kind_of_game_is_ignored_but_its_cells_stay_taken` | `d2r-app` `scan/character_scan.rs`, `scan/stash_scan.rs` | not listed nor counted, no statistics, its cells in `hiddenCells` |
| `an_ignored_item_worn_by_the_character_or_its_mercenary_is_not_listed_as_unusable`, `no_part_of_the_detail_cites_an_item_that_holds_an_ignored_item_in_a_socket`, `an_ignored_limited_unique_of_the_inventory_makes_no_carry_conflict` | `d2r-app` `scan/character_scan.rs` | no part of the detail cites an ignored item |
| `an_item_of_a_base_unknown_to_the_tables_is_never_active` | `placement/attributes.rs` | an unknown item, worn or in a socket, neither counts nor is unusable |
| `an_item_of_a_base_unknown_to_the_tables_holds_no_limited_unique` | `placement/limited_charms.rs` | no `carry1` conflict |
| `a_row_without_an_identifier_is_an_unknown_skill` | `skills_and_classes.rs` | a Warlock's skill is unknown to the Expansion, and Attack (0) stays Attack |
| `a_skill_of_reign_of_the_warlock_only_is_unknown_to_a_character_of_the_expansion` | `d2r-app` `scan/character_scan.rs` | an item bonus to Summon Tainted: `#376` on the card, `?` in the skills |
| `an_item_of_a_base_unknown_to_the_kind_of_game_holds_no_entry` | `d2r-app` `scan/mode_entries.rs` | the collection of a mode not shown |
| `an_item_of_a_base_unknown_to_the_kind_of_game_is_not_found` | `d2r-app` `item_move/buffer.rs`, `item_move/move_service/tests/game_modes.rs` | the buffer and the move refuse it |
| `an_item_of_a_base_unknown_to_the_kind_of_game_is_logged_when_its_save_is_read` | `d2r-app` `scan/cached_read.rs` | the log line, once per reading of the save |
| `the_catalogue_of_the_expansion_leaves_out_what_the_chronicle_of_reign_of_the_warlock_leaves_out` | `collection_catalogue/tests.rs` | the rows left out of the catalogue of the Expansion |
| `the_items_of_a_character_are_described_with_the_tables_of_its_kind_of_game`, `the_items_of_a_stash_are_described_with_the_tables_of_its_kind_of_game` | `d2r-app` `scan/character_scan.rs`, `scan/stash_scan.rs` | the scan of each kind |
| `a_save_is_of_the_kind_of_its_character_or_of_the_name_of_its_stash`, `the_required_level_of_the_move_is_that_of_the_tables_of_the_kind_of_game` | `d2r-app` `item_move/move_service/tests.rs` | the kind of a move |

### Item of a base unknown to its kind of game

The rule: [Item of a base unknown to its kind of game](../functional/business-rules.md#item-of-a-base-unknown-to-its-kind-of-game).

| Part | Crate | Module, function or field | What it does |
|---|---|---|---|
| Known item | `d2r-core` | `known_items::knows` | whether the tables know the base of an item and those of its socketed items |
| Ignored item | `d2r-app` | `scan::is_ignored` | true for an item that the tables of its kind of game do not know |
| Description of an ignored item | `d2r-app` | `scan::describer_of` | describes an ignored item with the tables of Reign of the Warlock |
| Scan | `d2r-app` | `scan::character_scan`, `scan::stash_scan` | the ignored items leave `items`. Their cells in a grid or a normal tab go to `hiddenCells`. They never go to `hiddenItems` |
| Collection of the modes not shown | `d2r-app` | `ModeEntries::add_item` of `scan::mode_entries` | an ignored item and its socketed items hold no entry |
| Move | `d2r-app` | `check_listed` of `item_move::move_service` | an ignored item is `ItemMoveError::ItemNotFound` ([`NOT_FOUND`](api.md#not-found), 404), in a single move and in a series |
| Buffer | `d2r-app` | `BufferService::add_item` | an ignored item is `BufferError::NoSuchItem` ([`NOT_FOUND`](api.md#not-found), 404) |
| Cells of a grid | `d2r-core` | `occupancy` of `placement::occupancy` | an occupant takes the size of its base in the tables of its kind, else in those of Reign of the Warlock, else one cell |
| Log | `d2r-app` | `Analysis::ignored_items` of `scan::cached_read` | each ignored item, when its save is read (`WARN`) |
| Active items | `d2r-core` | `known` of `placement::attributes` | only an item that the tables of the kind know can be active. So an ignored item gives no statistics and no skills. It raises no other requirement. It is never in `CharacterStats.unusableItems` nor `MercenaryStats.unusableItems` |
| Limited uniques | `d2r-core` | `inventory_already_holds`, `inventory_conflicts` of `placement::limited_charms` | an ignored item holds no `carry1` group. So it makes no `inventoryCarryConflicts` and refuses no move |

The scan keeps the record of an ignored item until it reads the statistics. The statistics name their sources by their index among all the items.

No part of the detail of a character cites an ignored item:

| Part of the detail | Why |
|---|---|
| `items`, `hiddenItems` | the scan leaves the item out |
| `stats`, `mercenaryStats` and their sources, `unusableItems` | the item is never active (`known` of `placement::attributes`) |
| `skills` and their sources, `mercenary` and its auras | the same: they are read from the active items |
| `inventoryCarryConflicts` | `placement::limited_charms` leaves the item out |

The same holds outside the detail. The search, the collection and the favourite lists read the listed items of the snapshot. The move buffer refuses an ignored item, so it never holds one.

The test `no_part_of_the_detail_cites_an_item_that_holds_an_ignored_item_in_a_socket` of `scan/character_scan.rs` serializes a whole detail and checks it.

### Experience, mercenaries and the other game rules

| Rule | Crate | Module, function or field | What it does |
|---|---|---|---|
| Experience of a character | `d2r-game-data` | `experience` | reads `experience.txt` and gives the experience bounds of a level |
| Experience of a character | | `CharacterInfo.level`, `CharacterDetail.experience` | the saved level, and the experience bounds (null for a level outside 1 to 99) |
| Mercenaries | `d2r-core` | `mercenaries` | reads `hireling.txt`: type, kind, level |
| Mercenaries | `d2r-core` | `Mercenaries::attributes` | the base values of a mercenary at its level. Its base damage is `MercenaryAttributes.damage` |
| Mercenaries | | `MercenaryStats.level` | the level served with the statistics |
| Mercenary identity | `d2r-save` | `character` | reads the mercenary of a `.d2s`: flags, type, name number, experience |
| Mercenary identity | `d2r-core` | `mercenary_identity` | turns them into the name, the kind, the act, the difficulty and the variant |
| Mercenary identity | | `mercenary.kind.rogueScout`, `mercenary.kind.ironWolf` | the backend texts of the two kinds the embedded game strings do not hold |
| Level of the variant skill | `d2r-core` | `Mercenaries::attributes` | the row of the mercenary at its level. `MercenaryAttributes.skill_levels` holds the level of each skill |
| Level of the variant skill | `d2r-core` | `statistics::mercenary_variant_skill_level` | the level, base and with items, with its detail |
| Level of the variant skill | `d2r-core` | `placement::attributes::mercenary_skill_bonuses` | the skill bonuses of the items of the mercenary |
| Defense of the mercenary | `d2r-core` | `statistics::defense::mercenary_defense` | the defense, base and with items, with its detail. Served as `MercenaryStats.defense` |
| Defense of the mercenary | `d2r-core` | `placement::attributes::mercenary_source_stats` | the statistics of each source of the items of the mercenary |
| Detail of a level or of the defense | `d2r-core` | `statistics::Contribution` | one part of a detail, the same type as for the statistics |
| Detail of a level or of the defense | `d2r-app` | `scan/statistics_dto.rs` `SourceLine` | the line of the API made from this part |
| Horadric Cube | | `hasCube` | the field that says a character has a cube grid |
| Horadric Cube | | [`NO_CUBE`](api.md#no-cube) | the API code of a move to a cube that is not there |
| One unique per inventory | `d2r-core` | `placement::limited_charms` | the groups of `carry1` and the check of an inventory |
| Shared stashes | `d2r-save` | `stash` | reads a `.d2i` |
| Shared stashes | `d2r-save` | `TAB_SIZE_OFFSET` | the offset of the size of a tab |
| Shared stashes | `d2r-save` | `chronicle::read_chronicle`, `StashTab.chronicle` | reads the finds of the Chronicle tab (set items, uniques, runewords, each with its source and date) |
| Shared stashes | `d2r-save` | `item::STACKABLE_V100` | the codes whose stack size is saved in versions 100 and 101 |
| Shared stashes | `d2r-save` | `Item.stack_size` | the stack size read |
| Read error in an item list | `d2r-save` | `item::read_item_list`, `character::read_items`, `stash::read_d2i` | read an item list, the lists of a `.d2s`, the tabs of a `.d2i` |
| Read error in an item list | `d2r-save` | `Character.item_error` | the error kept with a save |
| Read error in an item list | `d2r-save` | `Quality::Unknown` | the quality of an item whose quality is unknown |

### Hidden items in the move and the buffer

| Refusal | API code | HTTP | Where it is checked |
|---|---|---|---|
| a hidden item moved to a shared stash | [`HIDDEN_ITEM_TO_SHARED_STASH`](api.md#hidden-item-to-shared-stash) | 409 | `d2r-app` `move_service::check_hidden` (below) |
| a potion worn | [`EQUIP_REFUSED`](api.md#equip-refused) | | the equipment check |
| a hidden item put in the buffer | [`HIDDEN_ITEM_NOT_BUFFERABLE`](api.md#hidden-item-not-bufferable) | 409 | `BufferService::add_item`, after the check of the source |

- `check_hidden` runs after the Horadric Cube rules, and before the version and the place. It runs in the preview, in the execution and for each item of a series.
- In the buffer, an item of the belt stays [`SOURCE_NOT_ALLOWED`](api.md#source-not-allowed): the check of the source comes first.
- A reference added while the items were listed stays in the buffer, because `BufferService::list` reads the saves again, not the snapshot.
- The facade reads the setting and passes it to the move and the buffer (`MiscItems::of`).
- `MiscItems::hides` recognises a hidden item, with the rule of the scan.

### Copies of a runeword

The category of a base is `DescribedItem.category` (`Category` of `d2r-game-data` `codec_tables.rs`). It is computed from the item type of the base, by the order of [Item types](../functional/business-rules.md#item-types). Its key is `Category::code`, the string the API serves in `category`:

| Key | Category |
|---|---|
| `weap` | weapon |
| `tors` | body armour |
| `helm` | helm |
| `shld` | shield |

| Where | Crate | Module, function or field | What it does |
|---|---|---|---|
| search results | `d2r-app` | `scan/item_search.rs` `group_key`, through `copies_key` | the key of the row of a runeword (below). The row is `ItemGroup`, its key `ItemGroup.key` |
| lists of the overlay | front end | `itemGroups.ts` `groupKey` | the same key, for an item of a favourite list, of the buffer, or of the two lists of the spare copies. The card of the overlay uses it to ask for the row |
| box of the copies | `d2r-app` | `scan/read_queries.rs` `runeword_info` | the copies of a runeword of a category (below) |
| box of the copies | `d2r-app` | `scan/sets_and_uniques_dto.rs` `RunewordInfo` | the answer: `name` and `categoryLabel` of the first copy, `category`, the copies as `SetOwner` |
| route | `d2r-http` | `router.rs` `runeword` | `GET /api/runeword?name=&category=`. A missing parameter is [`MISSING_PARAMETER`](api.md#missing-parameter) (400) |
| no copy | `d2r-app` | `read_queries::NotFound::Runeword` | [`NOT_FOUND`](api.md#not-found) (404), text `error.notFound.runeword` |

The key of the row of a runeword is `runeword:<normalized name>:<category key>`, such as `runeword:spirit:shld`. `search::normalize` writes the name in lower case, without accents.

This key changes with the item language. `ItemGroup.catalogue_key` does not change. It holds the key of the entry of the collection, such as `runeword:spirit`. `search_items` finds it with `Catalogue::key_of`, from the first copy of the row (see [An item and its entry](#an-item-and-its-entry)).

`runeword_info` keeps the copies:

- whose `DescribedItem.runeword` is true;
- whose normalized `DescribedItem.name` equals the normalized name asked;
- whose category key equals the category asked.

It sorts them by `(archived, search::sort_text(owner_name))`, as `unique_info` does.

The name asked is in the item language, as `DescribedItem.name` is. The same runeword has another name in another item language.

### Properties of an item read from its row alone

`d2r-core` `properties/effects.rs` gives what a property of a row would put on a saved item. It needs no item. It reads one property at a time. The lines of a whole item, with their ranges, come from `describe_rows`: see [Lines of an item described from its row](#lines-of-an-item-described-from-its-row).

| Function or type | What it does |
|---|---|
| `Properties::effect(tables, skills, base, property)` | the `Effect` of a `Property` on an item of the base `base`. `None` means that the tables cannot describe it |
| `Effect::Stats` | the statistics, as an item saves them. The describer writes their lines (`ItemDescriber::describe_stats`) |
| `Effect::Sockets` | the lowest and the highest number of sockets. Both stop at `ItemBase.max_sockets` |
| `Effect::Ethereal` | the ethereal flag of the item |
| `Effect::RandomSkill` | the number of levels, and the class of the skills the game can pick |
| `Effect::RandomClassSkills` | the number of levels |
| `ItemDescriber::random_skill_text`, `ItemDescriber::random_class_skills_text` (`describe/random_skills.rs`) | the texts of the last two effects |

Each function of `properties.txt` has one treatment:

| Function | Effect | Constant |
|---|---|---|
| 12 | `RandomSkill` | `RANDOM_SKILL` |
| 14 | `Sockets` | `SOCKETS`, of `properties/ranges.rs` |
| 19 | `Stats`. The layer is skill × 64 + level. The value is charges × 256 + charges | `CHARGES` |
| 20 | `Stats`, with `item_indesctructible` | `INDESTRUCTIBLE` |
| 23 | `Ethereal` | `ETHEREAL` |
| 24 | `Stats`. The layer is the parameter | `MONSTER_OR_STATE` |
| 36 | `RandomClassSkills` | `RANDOM_CLASS` |
| the functions of the list `STAT_FUNCTIONS` | `Stats`, given by `Properties::stats` | `STAT_FUNCTIONS`, of `properties.rs` |
| any other | `None` | |

- When the game picks a value, `Effect::Stats` holds its minimum. `Properties::roll` gives its range.
- `STAT_FUNCTIONS` (`properties.rs`) lists the functions whose statistics `Properties::stats` gives. `describe_rows` reads the same list.
- `NAMED_MONSTER` is the one monster that `describe/stat.rs` can name (`monster_name`). The two change together.
- Each `None` of an item is a property that the tables cannot describe. The number of `None` is the number of these properties.

The parameter of the function 17 can be empty. Each function of the code then takes its own value:

| Function of the code | Value for an empty parameter |
|---|---|
| `Properties::stats` | 0 |
| `Properties::effect` | the minimum, only when the function 17 is the first function of the property code |
| `describe_rows` | the same, but only when the minimum equals the maximum |

The function 17 of `dmg-cold` comes last: its value stays 0.

Two tests of `tests/described_properties.rs` check the number of properties of each effect, in both kinds of game:

| Test | Table |
|---|---|
| `every_property_of_the_unique_items_is_described_or_counted` | `uniqueitems.txt` |
| `every_property_of_the_set_items_is_described_or_counted` | `setitems.txt` |

### Ranges of the variable values of an item

`d2r-core` `properties/ranges.rs` tells whether a property is a roll, and where an item saves its value.

| Function or type | What it does |
|---|---|
| `properties::Properties::roll(tables, property)` | the `Roll` of a `Property`, or `None` when it is not one. The statistics are found by `CodecTables::stat_id` |
| `Roll` | `carrier` says where the value is saved. `min` and `max` are its range |
| `Carrier::Stats` | the value is on a statistic. `ids` lists the statistics that can hold it. `layer` is their parameter, as the save holds it |
| `Carrier::Sockets` | the value is `Item.total_sockets` |

The module `properties::columns` reads the properties of a row. `RunewordDef.properties` holds those of a runeword.

| Function | What it reads |
|---|---|
| `numbered_properties` | the properties of a unique item, a set item or a runeword. It also reads the full bonuses of a set (`FCode1` … of `sets.txt`) |
| `property` | one property. `uniques_and_sets.rs` calls it for the own bonuses of a set item (`aprop1a` …) and for the partial bonuses of a set (`PCode2a` … of `sets.txt`) |

`Properties::roll` reads the first function of the property only (`func1`).

- `ids` holds several statistics for the functions 5, 6 and 7 (`implied_stats`). The value is on the first one the item holds. An item made with older tables can hold none.
- The function `PropertyStat::layer` gives the `layer` of `Carrier::Stats`. For a `skilltab`, it converts the parameter from class × 3 + tab to class × 8 + tab. `Properties::stats` uses the same function.
- `None` covers the cases below. Nothing tells them apart.
  - The bounds are equal.
  - The bounds are not a range of values. Examples: the bounds of a random skill (function 12) and of a random class (function 36) are identifiers.
  - The function is 17. It gives the values per level.
  - The row has no function. Example: `gems%/lvl`.
  - The code is unknown.
- `Property.param` must already be a number. The columns `par1` …, `apar1a` … and `T1Param1` … sometimes hold the name of a skill. Example: `apar2a` of M'avina's Caster holds `Nova`. The function `param` of `properties::columns` replaces this name with the identifier of the skill. It gives 0 for an unknown name.

The tests `every_unique_item_is_classified`, `every_set_item_is_classified` and `every_runeword_is_classified` go through the three tables, in both kinds of game. They check the number of items and of rolls.

| Table | Rows read |
|---|---|
| `uniqueitems.txt`, `setitems.txt` | the rows with an identifier (`*ID`) |
| `runes.txt` | every row, 181 in each kind of game |

`d2r-core` `describe/rolls.rs` gives the rolls of a described item. They are served in the field `DescribedItem.rolls`.

| Function or type | What it does |
|---|---|
| `ItemDescriber::rolls` | the rolls of a unique item, a set item or a runeword, in the order of its row. The own set bonuses come last. The list is empty for another item and for an unknown row |
| `ItemDescriber::rolled_value` | the `RolledValue` of one property. It reads the value in `Item.stats`, in `Item.runeword_stats` or in the list of the set bonus, never in the merged statistics of the card. For the sockets, it reads the value in `Item.total_sockets` |
| `ItemDescriber::roll_text` | the text of a roll alone, with its value. When the value is missing, the text shows the lowest value |
| `set_bonus_list` | the statistics and the lines of a list of own set bonuses |
| `RolledValue` | the value, its range and its line: [data-model.md](data-model.md#rolledvalue) |
| `RollPlace` | the list that holds the line: `Properties`, `SetBonuses`, or `Sockets` for the number of sockets |

| In the rules | In the code |
|---|---|
| out of range | `in_range` false, `value` present |
| missing | `value` `None`, `in_range` false, `text` present |

- The maximum of a number of sockets is never above `ItemBase.max_sockets` (column `gemsockets`). `Properties::roll` gives the range of the table. `rolled_value` knows the base of the item, so it applies this limit.
- An item that is not identified gets its rolls too. The rolls do not read `ItemFlags::is_identified`. Only `describe/described_item.rs` reads it, for `DescribedItem.identified`.
- The text of a roll is served only when no line of the card shows the roll. A roll of a statistic that `roll_text` cannot describe is left out, such as the durability. A roll of sockets has no text either, but it is served.
- A save holds the statistics of a runeword in their own list, `Item.runeword_stats`. The statistics of a superior base are in `Item.stats`. So the value of a roll of a runeword never includes them. This is deduced from the save format, to check: no reference save holds a runeword in a superior base. The value of a roll never includes the statistics of the sockets either.
- The save holds only the lists of set bonuses whose bit is set in `Item.set_bonus_mask`. So the rank of a list in `Item.set_bonus_stats` is not its number.
- The line is an index, like the one of a badge. `describe_properties` (`describe/stats.rs`) keeps the statistics each line describes, in `stats` of `describe::stats::Properties`. This type holds the lines of a card. It is not `properties::Properties`, the table `properties.txt`. The index is the one of the line that describes the statistic read.
- The text of a line cannot pair a roll with its line. The line adds the sockets. It also merges several statistics.
- The value needs no conversion. The text of a roll shows the number saved, apart from the sign. Some texts write a minus themselves, such as "-5% to Enemy Magic Resistance" for the value 5. `Properties::roll` leaves out the values per level. Their text would show another number. So the text of a roll does not depend on the level of the character. `roll_text` does not take this level.

The test `every_base_of_the_game_takes_more_than_the_lowest_number_of_sockets` checks each roll of sockets of the unique items and of the set items against its base. It checks that the minimum is below what the base takes. It names the two items whose maximum is lowered. No runeword has a property `sock`.

The test `the_type_of_a_base_never_takes_less_than_the_highest_number_of_sockets_shown` checks the same rolls against the item type of the base. It reads `MaxSockets1` to `MaxSockets3` of `itemtypes.txt` itself, at the level `lvl` of the row. The application does not read these columns.

The test `the_rolls_of_the_game_are_read_as_the_item_saves_them` checks the unique items, the set items and the runewords of the three tables, in both kinds of game:

- the text of each roll shows the number saved, apart from the sign;
- no roll is on a statistic per level. The name of such a statistic holds `perlevel`;
- no roll is on a statistic whose text shows another number. The description functions 5, 10, 11, 17 and 18 (`descfunc` of `itemstatcost.txt`) show such a number;
- nine rolls have no text;
- no range holds 0;
- no other property of the same list adds to the value of a roll. The properties of a row are one list. Its own set bonuses are another one. An item saves these lists apart.

### Spare copies

| Crate | Module, function or type | What it does |
|---|---|---|
| `d2r-core` | `describe::rolls::UnrolledStat` | a statistic saved with an item. No served roll explains it. `DescribedItem.unrolled_stats` holds them, sorted. The API never serves this field |
| `d2r-core` | `spare_copies::spare_copies` | the spare copies among the copies of one item, each with the kept one (`SpareCopy`) |
| `d2r-core` | `spare_copies::better_copies` | the stored copies better than a worn one |
| `d2r-core` | `spare_copies::Holding` | tells whether its owner needs a copy. `Needed`: a copy in use, or a stored copy better than a worn one. `Stored`: any other copy |
| `d2r-app` | `settings::mule_pattern::MulePattern` | tells whether a character is a mule, from its name. An empty or invalid pattern makes no mule, like `isMule` of the front end |
| `d2r-app` | `scan::item_search::copies_key` | the key shared by the copies of a unique item, a set item or a runeword. The item search uses it too |
| `d2r-app` | `spare::spare_items::spare_items` | groups the copies of a snapshot, compares them and orders the rows. The answer is `SpareItems` |
| `d2r-http` | `router.rs` `spare` | [`GET /api/spare`](api.md#spare-copies) |

How `d2r-core` compares two copies:

- `Compared::of` reduces a copy to two parts: `Alike` and its values. It gives `None` for a copy that is never compared.
- `Alike` holds what two copies must share: the code of the base, the ethereal state, the number of sockets and `unrolled_stats`. The comparison with a worn copy (`Sockets::Ignored`) leaves out the sockets: their number, the roll of this number and what they hold.
- The values are those of the rolls, then `DescribedItem.defense`. The value of a roll is the opposite of its distance to `RolledValue.max`. So the higher value is always the better one.
- `is_replaced` tells whether another copy replaces the copy given. The other copy beats it, or equals it and comes before it. This relation has no loop. So there is always a kept copy behind a spare one.
- The texts of the card are not compared. They add what the sockets give. The text of a value per level also changes with the level of the owner.

`ItemDescriber::rolls` gives `unrolled_stats` together with the rolls:

- It reads the lists of statistics saved with the item: its own, those of its runeword and those of its own set bonuses. It never reads those of its sockets.
- A roll explains every statistic of its property that holds its value. Example: the four resistances of `res-all`, the property "All Resistances".
- For the charges of a skill (`item_charged_skill`, statistic 204), it keeps only the highest number of charges. The low 8 bits of the value hold the number left. It drops them.

How `spare_items` sorts the copies:

| Function | What it does |
|---|---|
| `place` | reads `ItemRecord.location`. It gives `Worn`, `ActingCharm`, `Stored`, or `None` for a copy left out. A copy of a mule is never `Worn` nor `ActingCharm`: it is `Stored`. `MulePattern::is_mule` reads `ItemRecord.ownerName`, which names the character for its mercenary too |
| `copies_of_each_item` | groups the copies of each item. It leaves out the quest items, known by `ItemBase.quest_item` |
| `identity` | gives what makes two records one item: the game identifier and `ItemRecord.contentHash`. `ItemKeys::identifier` finds the game identifier from `ItemRecord.id`. A record without a game identifier has no identity: it is never the same item as another one |
| `better_than_worn` | gives the stored copies better than a worn one |
| `spare_rows` | gives the spare copies |
| `cells` | gives `SpareItem.cells`: 0 for the locations `Equipped` and `Mercenary`, else `invWidth` × `invHeight` |

- `place` leaves out a new `Location` until the function has an arm for it.
- `copies_of_each_item` keeps the first record of each identity, before any comparison. The active records come first, then those in use, then the order of the scan. A record whose place is left out counts there too.
- `better_than_worn` runs before `spare_rows`. Each stored copy it gives is `Needed` for `spare_rows`. So no copy is in both lists.
- `SpareCopy` names a spare copy and its kept copy by their positions in the group. `copies_of_each_item` sorts the group before the comparison: the copies in use, then the stored ones. In each of these two parts, the active copies come before the archived ones, then the order of the scan counts.

## Active items

### Which items are active

`d2r-core` `placement/attributes.rs` picks the active items of a wearer.

| Function or type | What it does |
|---|---|
| `worn_in_use` | true for an item worn (`Item.mode` `Equipped`) on slots 1 to 3 or 6 to 10, or on the two hands of the weapon set asked |
| `WeaponSet` | the weapon set, a tab of the game: `First` (set I, hands on slots 4 and 5) or `Second` (set II, hands on slots 11 and 12) |
| `charm_of_the_inventory` | true for an item stored (`Item.mode` `Stored`) on page 0, the inventory, whose base has the category `Charm` |
| `character_counted` | the active items of a character: those of `Character.items` that are worn in use or charms of the inventory |
| `mercenary_counted` | the active items of a mercenary: every item of `Character.merc_items` |

The module `weapon_set` of `d2r-save` defines `WeaponSet`. `placement/attributes.rs` exports it again.

The statistics of a character are computed once per weapon set. `statistics::character_statistics` and `statistics::character_breakdown` return two values, set I then set II.

### The two tabs of weapons

Rule: [The two tabs of weapons](../functional/calculation-engine.md#the-two-tabs-of-weapons).

| Crate | Function or field | What it does |
|---|---|---|
| `d2r-save` | `Character.weapon_set_in_hand` | the set in hand at the last save |
| `d2r-save` | `WeaponSet::exchange_hands` | exchanges the slots 4 and 11, and the slots 5 and 12, when the set II is in hand |
| `d2r-save` | `character::read_d2s` | gives the slots of `Character.items` and the pairs of `Character.skill_buttons` in the order of the tabs |
| `d2r-save` | `Placement::in_file` | converts a slot by tab into the slot to write in the file |
| `d2r-app` | `placement_in_file` of `item_move::move_service` | calls `Placement::in_file` when the move prepares the bytes of the item |
| `d2r-core` | `Slot::weapon_set` | the weapon set of a hand. Nothing for another slot |
| `d2r-app` | `CharacterDetail.weapon_set_in_hand` | the API field `weaponSetInHand`, 1 or 2 |

Reading a save:

- `Character.weapon_set_in_hand` comes from offset 16 of the header. A value other than 1 gives `First`.
- `merc_items` and `corpse_items` keep the slots of the file.

Moving an item:

- `WeaponSet::exchange_hands` serves both directions, from the file to the tabs and back.
- Only `placement_in_file` calls `Placement::in_file`. It acts on the list of a character only.
- The checks, the preview, the series, the answer and the log keep the slots by tab.
- `check_equip` chooses the set of the warnings with `Slot::weapon_set`. For a slot that is not a hand, it takes `weapon_set_in_hand`.

The bytes that `d2r-save` reads and writes hold the slots of the file. Everywhere else, the slot of a hand of a character is a slot by tab.

| Test | What it checks |
|---|---|
| `the_header_tells_the_weapon_set_in_hand_and_the_buttons_follow_the_tabs` (`character.rs`) | the values of offset 16 and the pairs of buttons, for each layout of the header |
| `the_hands_of_the_character_alone_are_numbered_by_tab` (`character.rs`) | the hands of the character are exchanged. Those of the mercenary and of the corpse are not |
| `a_hand_given_by_tab_goes_to_the_slot_of_the_file` (`item_position.rs`) | `Placement::in_file` |
| `the_hands_and_the_buttons_are_those_of_the_tabs_of_the_game` (`d2r-save/tests/reference_saves.rs`) | the reference saves, including those saved with the tab II in hand |
| `a_hand_is_warned_with_its_weapon_set_and_another_slot_with_the_set_in_hand` (`equipment.rs`) | the set of the warnings |
| the tests of `move_service/tests/weapon_sets.rs` | the slot written in the file, then read back by tab, for a move and for a series |

### An item counts only if its wearer can use it

- `d2r-core` `placement::attributes` is the single place that decides the items counted. Everything that counts items follows it.
- Required level: `DescribedItem.level_req`, `describe` `item_required_level`.
- Required strength and dexterity: `describe::required_attributes`.
- The rounds stop at a fixed point. The result is deterministic.

## Statistics of a wearer

| Crate | Module or function | What it does |
|---|---|---|
| `d2r-core` | `statistics` | the statistics of a wearer as the character sheet of the game shows them, and their detail by source |
| `d2r-core` | `statistics::character_statistics` | the statistics of a character, served as `CharacterDetail.stats` ([`EF-PERS-08`](../functional/functional-specification.md#ef-pers-08)) |
| `d2r-core` | `statistics::mercenary_statistics` | the statistics of a mercenary, served as `CharacterDetail.mercenaryStats` ([`EF-PERS-09`](../functional/functional-specification.md#ef-pers-09)) |
| `d2r-core` | `placement::attributes` | the active items of a wearer and their statistics |
| `d2r-core` | `placement::attributes::character_totals` / `mercenary_totals` | the totals of every statistic over the active items (`StatTotals`) |
| `d2r-core` | `statistics::character_breakdown` / `mercenary_breakdown` | the detail of a value by source (`Breakdown`) |
| `d2r-core` | `statistics::damage::mercenary_damage` | the damages of a mercenary, each with its parts (`DamagePart { source, min, max }`). Served as `MercenaryStats.damage` |

Names in the code and the API:

| In the rules | In the code |
|---|---|
| the statistics of an item, of its runeword | `stats`, `runeword_stats` of the item |
| the own set bonuses saved with a set item | `Item.set_bonus_mask` (the 5-bit mask), `Item.set_bonus_stats` (one list per bit) |
| the totals of every statistic | `StatTotals`: statistic identifier and layer → sum of the active items |
| the total of a statistic | `StatTotals::get`: the sum of its layers |
| the same total without the per level statistics | `StatTotals::without_per_level`, for the percent of the life and of the mana |
| the total of an aura or of a chance to cast, skill by skill | `StatTotals::layers`: one value per layer. For an aura (`item_aura`), the layer is the skill. For a chance to cast, it is the skill and its level |
| the per level statistics | `itemstatcost.txt` `op` 2, read in the codec tables |
| the base life, mana and stamina of a character | `max_life`, `max_mana`, `max_stamina` of the save, in 256ths of a point (`FIXED_POINT` of `d2r-save` `character`) |
| the computation of a maximum life, mana or stamina | `Maximum` of `statistics`. `value` gives the value. `part` and `percent_line` give the exact lines of the detail, in hundredths of the unit of the save |
| a part of a detail | `Contribution { source, value }` |
| the sources of a part | the variants of the source (below) |
| a statistic without value | `None` |
| the detail served by the API | `equippedSources` of `CharacterStats` / `MercenaryStats`, without the maximum resistances |

The sources of a part:

- `Base`;
- `Item`, by its index in `Character.items` or `merc_items`;
- `OwnSetBonus`;
- `SetBonus`, with its key in `sets.txt` and its number of active pieces;
- `Quest`: Anya's scrolls;
- `Percent`;
- `Strength`: what the strength gives to the physical damage;
- `Dexterity`, one of two parts:
  - what the dexterity gives to the physical damage;
  - what the dexterity of the items adds to the defense or to the attack rating;
- `Penalty`;
- `Cap`.

#### Whole points of the parts

Rule: [Whole points of the parts](../functional/calculation-engine.md#whole-points-of-the-parts). The code is in `d2r-core`, `statistics::shares`. A caller gives the exact value of each line as an integer over a common denominator, the unit. So no decimal is lost before the sharing, and no floating-point number is used.

| Function or type | What it does |
|---|---|
| `shares::shared(exact, unit)` | rounds each part down, then gives the missing points to the largest decimals. The sum of the parts is the sum of the exact values, rounded down |
| `shares::shared_lines` | the same for the lines of a `Detail` |
| `shares::shared_to(exact, unit, total)` | the same for a given total. It returns `None` when the parts cannot reach this total |
| `shares::Steps` | the lines of a value computed in several steps. Each line keeps its exact value and its whole number after the last step. It holds one bound for a statistic, two for a damage |
| `Steps::of`, `Steps::scaled`, `Steps::raised`, `Steps::and` | the steps: a first share, a multiplication and a division, lines that are a percent of the whole, the sum of two values |
| `Steps::bounds` | the value of the game after the last step |
| `shares::shared_ranges(exact, unit)` | the whole points of several damages. Each damage has a minimum and a maximum. The sum of the minimums is rounded down once, and so is the sum of the maximums. No minimum goes above its maximum |
| `Steps::exact`, `Steps::rounded_to(bounds)` | `exact` gives the exact value with its unit. `rounded_to` keeps the lines and gives them the whole value of `shared_ranges`. It shares the points as `Steps::shared` does |
| `Steps::shared`, `Steps::shared_at(value)` | the lines shown. `shared_at` calls `shared_to` once, with the exact values and the value of the game. Without a result, it keeps the lines of the steps |
| `DamageSteps`, `in_whole_points` (`statistics::damage`) | a damage before its lines are shown, then its conversion into a `Damage` |
| `StatTotals::in_eighths` | a statistic before its part per level is rounded down, in eighths of a point (`EIGHTHS`) |
| `Bonuses::from` | the bonuses of the items by source. The sources share the points of each statistic per level. All the details of the statistics start from it |
| `StatTotals::all_in_eighths`, `Bonuses::steps` | the first gives all the statistics of a source in eighths of a point. The second computes the lines of a value twice, from these eighths and from the whole points of the sources |

| Value | Unit of its exact lines |
|---|---|
| a statistic per level (`Bonuses::from`) | 8 |
| life, mana, stamina (`Base::breakdown`) | 100 × 256 × 8 × 8. A line can multiply two statistics in eighths |
| attack rating (`attack_rating`) | 100 × 8 × 8 |
| percents of the defense (`raised_defense`) | 100 |
| physical damage (`physical`), damage of an element (`elemental`) | 100 |
| poison (`poison`) | 100 × 256 |
| the damages of a hit with the part of the weapon (`part_of_the_hit`) | the one of the damage × 128 × 100 |
| a part of the physical damage dealt as an element (`Caster::part_of`) | 100 × 100 |
| the damage of an aura around its bearer (`Caster::around`) | the one of the own damage of the skill, × 100 |
| the own damage of a skill (`Cast::raised`) | 100 for the synergies × 100 for the percents × the unit of `Count::whole_points`, then × 100 for Concentration |
| an advanced statistic (`advanced_lines`) | the one of `shown_fraction`: 128 for a percentage of 128ths, otherwise 1 |

`Count::whole_points` turns the lines of a skill, in 256ths of a point, into points:

| Variant of `Count` | Steps |
|---|---|
| `Once` | over 256 |
| `Frames`, `PerSecond` | multiplied by the number of frames or of hits, then over 256 |
| `WholePoints` | over 256, multiplied by the first formula of the screen, then over the second one |

| Test | What it checks |
|---|---|
| the tests of `shares.rs` | the example of the rule, equal decimals, whole, empty and negative parts, every list of four parts from −12 to 12 over the units 1 to 7, a single share after several steps, the share at each step, and every list of three ranges from 0 to 11 over the units 1 to 5 |
| `the_lines_of_every_detail_of_every_reference_save_add_up_to_its_value` (`tests/details_add_up.rs`) | the details of every reference character and of its mercenary: both weapon sets, no aura, the auras of the others, then each aura of the character, and every skill selected. It also computes the exact lines of the spells and of the auras again: a whole line does not change, and the others stay less than one point from their exact value. Only Holy Shock and Sanctuary keep the share at each step. A damage is computed again only when each of its lines comes from the skill or from a synergy. A line for an aura, for a mastery or for the percent of an item leaves it out. The physical damage and the poison are not computed again |
| `the_other_skills_give_the_whole_percent_of_every_synergy_of_the_game` (`spell_damage.rs`) | the synergies of every skill of every class add up to their percent |

### Damage of the character

Rules: [Damage of the character](../functional/calculation-engine.md#damage-of-the-character). All these functions are in `d2r-core`, `statistics::damage`, unless a module is named.

| Function or type | What it does |
|---|---|
| `character_damage(kind, character, weapon_set)` | the damages of the character with a `WeaponSet`. It returns `None` with a usable weapon in each hand ([Two weapons in hand](#two-weapons-in-hand)). Served as `CharacterStats.damage` |
| `placement::attributes::character_counted_items` | the active items the character can use |
| `placement::attributes::character_detailed_totals` | the statistics of these items, by source |
| `hands` | the two hand slots of a weapon set |
| `in_hands` | the weapon on each of the two slots, among the items that count. It also fills `Weapon.alone`, from all the items of the wearer |
| `Weapon.alone` | whether the other hand holds nothing. An item that does not count still fills this hand |
| `held_weapons` | the usable weapon of each hand of the character |
| `character_weapons` | the weapons of `held_weapons` when there are two |
| `sheet_totals` | the bonuses of the items for the values that the sheet gives once. With two weapons, it calls `character_sheet_totals`. Otherwise it calls `character_detailed_totals` ([Two weapons in hand](#two-weapons-in-hand)) |
| `sheet_totals_of_the_mercenary` | the same for the mercenary, with `mercenary_sheet_totals` and `mercenary_items_detailed_totals` |
| `mercenary_damage(kind, character)` | the damages of the mercenary. It returns `None` with a usable weapon in each hand ([Two weapons of a mercenary](#two-weapons-of-a-mercenary)). It also returns `None` without a mercenary of known type and experience. Served as `MercenaryStats.damage` |
| `mercenary_held_weapons` | the usable weapon of each hand of the mercenary |
| `mercenary_weapons` | the weapons of `mercenary_held_weapons` when there are two |
| `mercenary_weapon_damage` | the damages of the mercenary with a given weapon, or with bare hands. An argument holds what the active auras give |
| `mercenary_damage_with` | the same computation as `mercenary_damage`, with the active auras |
| `weapon_damage` | the damages of the character with a given weapon, or with bare hands. An argument holds what the passive skills, the masteries and the active auras give |
| `shield_damage` | the physical damage of the character that hits with its shield ([Smite](#smite-and-the-kicks)) |
| `kick_damage` | the damages of a kick of the character, with or without boots ([Smite and the kicks](#smite-and-the-kicks)) |
| `Weapon::damage` | the base damage of a weapon: the columns of one or of two hands, then the ethereal bonus (`codec_tables::ethereal_value`). Its argument tells whether the wearer holds a `1or2handed` sword in one hand |
| `Weapon::attribute_bonuses` | `StrBonus` and `DexBonus` of a weapon |
| `BARE_HANDS_DAMAGE`, `BARE_HANDS_BONUSES` | the damage and the attribute bonuses of a character or of a mercenary without a usable weapon. A mercenary adds this damage to that of its type. No table of the game gives them |
| `Wearer` | what the computation needs besides the items: level, attributes, own damage, attribute bonuses, weapon, statistics of the passive skills, of the masteries, of the active auras and of the active skills with a duration |
| `damages` | the damages of a `Wearer`. `mercenary_weapon_damage` calls it too |
| `with_elements` | adds the elemental damages of a `Wearer` to a physical damage. `damages` and `kick_damage` call it |
| `percent_of_the_items` | the enhanced damage of the items other than the weapon. `physical` and `kick_base` call it |
| `physical` | the physical damage. It adds the normal damage (`item_normaldamage`) after the percents. The line of a source includes its normal damage |
| `ELEMENTS` | the fire, the cold and the lightning, with the names of their statistics: minimum, maximum and percent |
| `elemental` | the fire, cold or lightning damage. It raises the sum of the items once by the percents of the items and of the skills. It then adds the damage of the auras |
| `poison` | the poison damage. For a character, it raises the sum of the items by `passive_pois_mastery`. It reads the lengths in `SourceTotals.poison_lengths`. It averages them with `mean_length` |
| `poison_lengths` (`describe::stats`) | the lengths of the poisons in a list of statistics, one per source. The list is not summed yet |
| `mean_length` (`describe::stats`) | the average of these lengths, in whole frames. `describe_properties` of the same module uses it for the card of an item |
| `enhanced_of_the_wearer` | what the enhanced damage of an item other than the weapon gives to a bound (the minimum or the maximum). It gives nothing when the item adds damage to this bound |

`Damage.detail` holds the parts of a damage. It is a list of `DamagePart { source, min, max }`. `source` is the source of the part. `min` and `max` are what this source gives to the minimum and to the maximum.

`physical`, `elemental` and `poison` apply the same rules to every wearer:

- a character with bare hands;
- a character with one weapon or with two;
- a mercenary with bare hands;
- a mercenary with one weapon or with two.

Two rules depend on the wearer.

The first rule is the [percent of an element](#percent-of-an-element) that the items can give. It counts for a character only.

The second rule is the [two-handed sword of a Barbarian](../functional/calculation-engine.md#two-handed-sword-of-a-barbarian). The caller of `Weapon::damage` chooses the hands:

| Wearer | Function | A `1or2handed` sword is held in one hand |
|---|---|---|
| Barbarian | `weapon_damage` | when `Weapon.alone` is false |
| character of another class | `weapon_damage` | never |
| mercenary | `mercenary_weapon_damage` | always |

An item that the Barbarian cannot use still fills his other hand. `Weapon.alone` is then false. So `in_hands` receives two lists: all the items of the wearer, and the items that count. It looks in the first list for a worn item (`Mode::Equipped`) in the other hand.

These tests check this choice:

| Test | File | What it pins |
|---|---|---|
| `the_two_handed_sword_of_the_reference_barbarian_has_the_damage_the_game_shows` | `src/statistics/with_skills.rs` | Picsou with Shadowfang, as the game shows: 116–230 alone, 93–204 with a shield, 92–198 with a shield he cannot use |
| `a_two_handed_sword_has_its_damage_in_both_hands_unless_a_barbarian_holds_an_item_in_the_other` | `src/statistics/damage.rs` | the cases of the other hand, for a Barbarian, a Paladin and a Warlock |
| `an_item_a_barbarian_cannot_use_keeps_his_two_handed_sword_in_one_hand` | `src/statistics/damage.rs` | a shield, a weapon and a grimoire he cannot use. The same shield in the other weapon set, then beside the sword of a Paladin |
| `an_item_of_unknown_base_keeps_the_two_handed_sword_of_a_barbarian_in_one_hand` | `src/statistics/damage.rs` | an item whose code names no base of the tables, in each hand. A choice of the application, without a capture of the game |
| `an_item_that_is_not_worn_leaves_the_other_hand_of_a_barbarian_empty` | `src/statistics/damage.rs` | a stored item that keeps the number of a hand |
| `a_two_handed_sword_of_a_barbarian_follows_the_other_hand_of_its_weapon_set` | `src/statistics/damage.rs` | a sword in each weapon set, one with a shield and one alone |
| `a_two_handed_sword_beside_another_weapon_has_its_damage_in_one_hand` | `src/statistics/two_weapons.rs` | a second weapon in the other hand |
| `a_two_handed_sword_beside_an_unusable_weapon_has_one_damage_in_one_hand` | `src/statistics/two_weapons.rs` | a weapon he cannot use in the other hand: one damage, that of the sword |
| `a_two_handed_sword_of_a_barbarian_mercenary_keeps_its_damage_in_one_hand` | `src/statistics/damage.rs` | the mercenary of act 5 with the sword alone |

`damages` leaves out the magic damage of the items. `DamageKind::Magic` is only for the [values of a selected skill](#values-of-a-selected-skill).

These tests of `d2r-core` pin the damages that the game shows:

| Test | File | What it pins |
|---|---|---|
| `a_mercenary_without_a_weapon_adds_its_type_to_the_bare_hands_raised_by_its_strength` | `src/statistics/damage.rs` | a naked desert mercenary (type 34) of level 94, without its aura: 208–232 |
| `a_mercenary_without_a_weapon_follows_its_level` | `src/statistics/damage.rs` | a naked desert mercenary of level 86: 175–198 |
| `the_might_of_a_mercenary_raises_its_own_damage_even_dead` | `tests/auras_on_the_sheet.rs` | the mercenary of Lydia with its Might, alive then dead: 357–399 |
| `the_skill_damage_of_an_element_on_a_weapon_counts_for_both_weapons` | `src/statistics/two_weapons.rs` | the elemental damage of each claw of Anjali: cold 18–54 and lightning 2–23 |
| `the_masteries_of_the_reference_sorceress_raise_the_elemental_damage_of_her_items` | `src/statistics/with_skills.rs` | Ilda with her masteries: 74–449 |
| `the_damages_of_valhara_and_of_her_mercenary_are_those_of_the_game` | `tests/auras_on_the_sheet.rs` | Valhara and her mercenary, in town and outside |
| `the_poisons_of_a_character_add_up_over_the_mean_of_their_lengths` | `tests/auras_on_the_sheet.rs` | one, two, then three poisons with bare hands: 15, 82 and 133, as the game shows |
| `the_poison_of_a_charm_is_in_the_damage_of_the_game` | `tests/auras_on_the_sheet.rs` | Valhara with one more poison charm: 944–6327 |
| `the_poisons_in_the_sockets_of_a_weapon_add_up_over_the_mean_of_their_lengths` | `tests/auras_on_the_sheet.rs` | a desert mercenary of level 90: 191–215 without a weapon, 391–430 with a Trident that holds a Tal rune and a Perfect Emerald. The poison of this Trident is 176 |

Two more tests cover the poisons of one item:

| Test | File | What it pins |
|---|---|---|
| `the_poisons_of_one_item_add_up_over_the_mean_of_their_lengths` | `src/describe/described_item.rs` | the poison line on the card of a Trident. The game shows the first case: a Tal rune and a Perfect Emerald |
| `every_poison_of_every_item_has_its_length_in_the_mean` | `tests/auras_on_the_sheet.rs` | the two cases to check in the game. In the first, an item has a poison of its own and one in a socket. In the second, an item with two poisons is worn with another poison |

`a_mercenary_without_a_weapon_adds_its_type_to_the_bare_hands_raised_by_its_strength` builds its mercenary. The game shows 208–232 for the mercenary of Lydia. Both have the same level and the same strength.

The two tests on Valhara add up the damages of every kind, as the line of the game does.

### Percent of an element

Rules: [Percent of an element](../functional/calculation-engine.md#percent-of-an-element). The functions `elemental` and `poison` of `d2r-core` `statistics::damage` apply this percent. The percents come from these places:

- `Wearer.skill_damage` tells whether the percents of the items count. `weapon_damage` sets it to `true` for a character. `mercenary_weapon_damage` sets it to `false` ([Elements of a mercenary](../functional/calculation-engine.md#elements-of-a-mercenary)).
- `Wearer::percent_of_items` reads the percent of the items in `DetailedTotals.total`. It returns 0 for a mercenary. The line of this percent is a `Source::Percent`. The API serves this line with the kind `percent`. The line of the enhanced damage, in the physical damage, has the same kind. The kind of the `DamageLine` tells the two lines apart.
- `Wearer.skills` holds what the passive skills, the masteries, the active auras and the active skills with a duration give. `elemental` reads two things in it:
  - The percents of Fire Mastery and of Lightning Mastery. Their lines are `Source::Skill`.
  - The elemental damage of the auras and of the active skills, such as Enchant. Their lines are `Source::Aura` and `Source::Skill`. The percents raise this damage together with the damage of the items.
- `auras::auras_at` counts the percent a first time in the damage of an aura that the character bears ([rule](../functional/calculation-engine.md#percent-of-the-element-of-an-aura)):
  - `skill_bonuses::percent_of(kind, character, weapon_set, levels, stat)` adds up the percents of the items and of the passive skills. The percent is 0 for an aura that a mercenary bears.
  - `skill_formulas::evaluate_with_percent` gives this percent to the symbols `enms` and `exms`.
- `poison` reads the percent of the items only. This percent raises the poison of the items and the poison of Venom. `poison` reads the poison of Venom in `Wearer.skills`. No skill that counts gives `passive_pois_mastery`:
  - In `skills.txt`, only Blade Sentinel (Assassin) names this statistic. The name is in the column `passivestat10`. The formula is `stat('passive_pois_mastery'.accr)`.
  - Blade Sentinel is not a passive skill. Its column `passive` is empty. It summons a `bladecreeper` (column `summon`).
  - `passives::passive_bonuses` keeps only the skills whose `passive` is 1. So it leaves Blade Sentinel out.
  - The row of Blade Sentinel also names the statistics of the fire, the lightning and the cold. They do not count either.

These tests pin the rule. A test without a file name is in `src/statistics/damage.rs`.

| Test | What it pins |
|---|---|
| `the_fire_skill_damage_of_an_item_raises_the_fire_damage_as_the_game_shows_it` | the fire damage of Eikrud: 23–73 |
| `the_poison_skill_damage_raises_the_poison_damage_as_the_game_shows_it` | the poison damage of Urdyl: 218 |
| `the_percent_of_the_element_counts_twice_in_the_damage_that_holy_shock_adds` (`selected_skill.rs`) | the first capture of Azula: the attack rating, each damage and the total. The flat bonuses that give her physical damage are made up |
| `the_percent_of_the_element_counts_twice_in_the_damage_of_enchant` (`selected_skill.rs`) | her capture with Enchant |
| `venom_adds_its_poison_and_gives_its_length_to_the_poison_of_the_items` (`timed_skills.rs`) | the poison of Venom with a percent of the items |
| `the_percent_of_the_element_counts_twice_for_the_other_elemental_auras` (`selected_skill.rs`) | Holy Fire and Holy Freeze |
| `the_skill_damage_of_an_element_raises_the_damage_of_an_aura_twice` (`tests/auras_on_the_sheet.rs`) | Clood with a charm added in memory |
| `the_skill_damage_of_the_character_does_not_raise_the_aura_of_its_mercenary` (`tests/auras_on_the_sheet.rs`) | the Holy Freeze of a mercenary |
| `the_skill_damage_of_an_element_does_not_raise_the_damage_of_a_mercenary` | the four elemental damages of a mercenary, without the percents |

In the last test, the fire and the lightning are those of Durga, as the game shows them. The cold and the poison have made-up values. Their rule is deduced, not seen in the game.

### Mastery of a weapon

Rules: [Mastery of a weapon](../functional/calculation-engine.md#mastery-of-a-weapon). These functions are in `d2r-core`, `statistics`, unless a module is named.

| Function or type | What it does |
|---|---|
| `passives::weapon_mastery` | what the masteries give to a weapon. It keeps the passive skills whose `passiveitype` is the type of the weapon, or a type it descends from |
| `skill_bonuses::SkillBonuses::with` | the bonuses of the skills and of the auras for the hits with a weapon, its masteries included |
| `passives::WeaponMastery` | the result: `attack_rating` and `damage`, one line per skill |
| `CodecTables::is_type` | whether an item type is a given type or descends from it (`itemtypes.txt`) |
| `with_skills::character_with_skills` | the attack rating and the damage with the mastery of the only weapon |
| `two_weapons::character_two_weapons` | the attack rating and the damage with the mastery of each of two weapons |

- `weapon_mastery` turns the attack rating of a mastery (`passive_mastery_melee_th`) into one more `item_tohit_percent`. `character_rating` then computes it like Penetrate.
- `weapon_mastery` turns the damage of a mastery (`passive_mastery_melee_dmg`) into a `damagepercent`, the statistic of the auras. `physical` then adds both to the same sum of percents.
- For a thrown weapon (`Weapon.thrown`), `weapon_mastery` reads `passive_mastery_throw_th` and `passive_mastery_throw_dmg` instead.
- `weapon_mastery` does not read `passivereqweaponcount`.
- The tests of `with_skills.rs` check these cases:
  - one weapon;
  - bare hands;
  - a weapon that the character cannot use;
  - a weapon of another type;
  - a throwing knife;
  - Levitation Mastery (`Levitate` in `skills.txt`).

### Two weapons in hand

Rules: [Two weapons in hand](../functional/calculation-engine.md#two-weapons-in-hand). These functions are in `d2r-core`, `statistics`, unless a module is named.

| Function or type | What it does |
|---|---|
| `two_weapons::character_two_weapons(kind, character, weapon_set, choice)` | the values of the weapon of the right hand, then of the left hand. `None` without a usable weapon in each hand |
| `two_weapons::with_hands_exchanged(kind, character, exchanged)` | a copy of the character with the two weapons of a weapon set exchanged, for the simulation. It does nothing for a set without a usable weapon in each hand |
| `two_weapons::HeldWeapon` | the result for a weapon: its index in the items of the wearer, `attack_rating`, `damage` and `with_skills` |
| `two_weapons::HeldWeaponWithSkills` | `attack_rating` and `damage` with the skills. Each one is `None` when no skill changes it |
| `damage::character_weapons` | the usable weapon of each hand of the character |
| `placement::attributes::character_hit_totals` | the statistics of the items that count for the hits of a weapon. It leaves out the statistics of the other weapon that act on the hits |
| `damage::sheet_totals`, `damage::sheet_totals_of_the_mercenary` | the statistics of the items for [what the sheet gives once](../functional/calculation-engine.md#what-the-sheet-gives-once): the advanced statistics and the attack speed |
| `placement::attributes::character_sheet_totals`, `mercenary_sheet_totals` | the statistics of the items without those of the left weapon that act on the hits. The left weapon keeps those that `StatDef::acts_by_itself` finds |
| `StatDef::acts_by_itself` of `codec_tables` | whether a statistic is a chance to cast (`descfunc` 15) or a reanimation (`descfunc` 23). The column `descfunc` of `itemstatcost.txt` chooses the form of the text |
| `StatDef.damage_related` of `codec_tables` | whether a statistic acts on the hits: the column `damagerelated` of `itemstatcost.txt` |
| `passives::weapon_mastery` | the [mastery](#mastery-of-a-weapon) of each weapon |
| `damage::weapon_damage` | the damages of a weapon: without the skills, then with them |
| `d2r-app` `WeaponStats::new` | the values of the API. Served as `CharacterStats.twoWeapons` |

- `character_hit_totals` first leaves out the statistics of the other weapon that act on the hits. It then computes the values per level.
- `character_hit_totals` keeps the percents of an element of the other weapon. Their `damagerelated` is empty.
- `totals_without` of `placement::attributes` does the work of the two rules, that of the hits and that of the sheet. Its last argument tells which statistics leave.
- `character_with_skills` and `mercenary_with_skills` keep the statistics of both weapons for their single attack rating.
- `held_weapon` keeps the damages with the skills only when they differ from the damages without them.
- With two weapons, `attack::character_attack_rating` counts the statistics of both weapons.
- The tests of `two_weapons.rs` check the capture of Picsou and the examples of the rule.
- `character_scan::statistics_with` of `d2r-app` calls `with_hands_exchanged` once, before any computation. `SheetChoice.exchanged_hands` holds the parameters `exchangedHands1` and `exchangedHands2`. The items are described from the real character, so their records keep their real slots. The snapshot is not changed.
- `the_captures_of_picsou_follow_the_exchange_of_his_two_weapons` checks the exchange against the captures. `exchanged_hands_change_the_values_of_their_weapon_set_alone` of `read_queries.rs` checks that nothing else changes.
- `both_weapons_give_their_chances_to_cast_and_their_reanimations` of `advanced.rs` checks the exception, for a character and for a mercenary.

### Two weapons of a mercenary

Rules: [Two weapons of a mercenary](../functional/calculation-engine.md#two-weapons-of-a-mercenary). These functions are in `d2r-core`, `statistics`, unless a module is named. [Two weapons in hand](#two-weapons-in-hand) describes `HeldWeapon` and `character_hit_totals`.

| Function or type | What it does |
|---|---|
| `two_weapons::mercenary_two_weapons(kind, character, weapon_set, choice)` | the values of the sword of the right hand, then of the left hand |
| `damage::mercenary_weapons` | the usable weapon of each hand of the mercenary |
| `placement::attributes::mercenary_hit_totals` | the same as `character_hit_totals`, for each sword of the mercenary |
| `damage::mercenary_weapon_damage` | the damages of the mercenary with a sword |
| `auras::available_mercenary_auras` | the auras that act on the mercenary |
| `auras::aura_bonuses` | what the active auras give |
| `attack::mercenary_rating` | the attack rating of a mercenary for any `Bonuses`: its items alone, or its items and the active auras |
| `d2r-app` `MercenaryWeaponStats::new` | the values of the API for a sword. It takes one `HeldWeapon` per weapon set of the character. Served as `MercenaryStats.twoWeapons` |

- `mercenary_two_weapons` returns `None` in two cases:
  - the mercenary has no usable weapon in one of its hands;
  - there is no mercenary of known type and experience.
- The mercenary has one weapon set. The argument `weapon_set` is that of the character. It changes the auras of the character.
- The `with_skills` of a sword counts the active auras. It counts no other skill.
- `d2r-app` calls `mercenary_two_weapons` once per weapon set of the character, with the [same choice of auras](#auras-that-act-on-a-character). Only `with_skills` can differ between the two calls.
- The test `an_aura_of_a_weapon_set_of_the_character_changes_the_swords_of_its_mercenary` of `character_scan.rs` checks this difference.
- With two swords, `damage::mercenary_damage` returns `None`.
- With two swords, `attack::mercenary_attack_rating` counts the statistics of both.
- Three tests check the rule of the right hand: `the_right_sword_of_a_mercenary_alone_gives_what_acts_on_the_hits`, `with_two_swords_the_attack_speed_of_a_mercenary_counts_that_of_the_right_hand` and `a_skill_of_a_mercenary_adds_to_what_its_right_sword_gives_to_the_hits`.
- The test `each_of_the_two_swords_of_a_mercenary_has_its_own_values_and_no_single_damage` of `character_scan.rs` checks the example of the mercenary. It changes a copy of Picsou in memory.

### Defense of the character

Rules: [Defense of the character](../functional/calculation-engine.md#defense-of-the-character). These functions are in `d2r-core`, `statistics::defense`, unless a module is named.

| Function or type | What it does |
|---|---|
| `character_defense(kind, character, weapon_set, dexterity)` | the defense of the character with a `WeaponSet`. `dexterity` is its dexterity with the items of this set. Served as `CharacterStats.defense` |
| `Defense` | the result: `base`, `with_items` and `detail`, the lines by source |
| `placement::attributes::character_source_stats` | the statistics of each source of the items that count for the character with this weapon set. The values per level are not resolved |
| `Wearer` | what the computation needs besides the statistics: its own defense (0 for a character), its level, its dexterity without and with the items, its items |
| `Wearer::defense` | the computation shared with the mercenary. It lists the lines, then adds them up. A new source of defense is one more line of this list |
| `Wearer::item_lines` | what each source gives: the own defense of an armour raised by its enhanced defense, its flat defense and its defense per level |

### Attack rating of the character

Rules: [Attack rating of the character](../functional/calculation-engine.md#attack-rating-of-the-character). These functions are in `d2r-core`, `statistics::attack`, unless a module is named.

| Function or type | What it does |
|---|---|
| `character_attack_rating(kind, character, weapon_set)` | the attack rating of the character with a `WeaponSet`. Served as `CharacterStats.attackRating` |
| `AttackRating` | the result: `base`, `with_items` and `detail`, the lines by source |
| `ClassDef.to_hit_factor` of `skills_and_classes` | the bonus of the class. An unknown class has none |
| `placement::attributes::character_detailed_totals` | the statistics of the items that count, in total and by source. The values per level are already in their statistic |
| `base_attack_rating` | the base: the own points of the wearer and its dexterity without items |
| `PER_DEXTERITY`, `DEXTERITY_WITHOUT_RATING` | the 5 and the 7 of the formula. No table of the game gives them |
| `attack_rating` | the total and the lines. The mercenary shares it. A new source of attack rating is one more line of its list. A source that is a skill has its percent in a line of its own |
| `character_rating` | the attack rating of the character for any `Bonuses`: its items alone, or its items and its skills |

### Attack rating of the mercenary

Rules: [Attack rating of the mercenary](../functional/calculation-engine.md#attack-rating-of-the-mercenary). These functions are in `d2r-core`, `statistics::attack`, unless a module is named.

| Function or type | What it does |
|---|---|
| `mercenary_attack_rating(kind, character)` | the attack rating of the mercenary. `None` without a mercenary of known type and experience. Served as `MercenaryStats.attackRating` |
| `MercenaryAttributes.attack_rating` of `mercenaries` | the attack rating of its type at its level. `Mercenaries::attributes` gives it |
| `placement::attributes::mercenary_items_detailed_totals` | the statistics of the items of the mercenary, in total and by source |

### Advanced statistics

`d2r-core` `statistics/advanced.rs` gives the lines of [Advanced statistics](../functional/calculation-engine.md#advanced-statistics).

| Function or type | What it does |
|---|---|
| `statistics::advanced::character_advanced_lines` | the lines of a character, for a weapon set and a language |
| `statistics::advanced::mercenary_advanced_lines` | the lines of its mercenary. None without a mercenary of known type and experience |
| `AdvancedLine` | a line: `stat` (the name in `itemstatcost.txt`), `layer` (the parameter), `value`, `text`, `numbered`, `detail` |
| `CodecTables::advanced_stats` | the statistics with an `advdisplay`, in the order of the rows |
| `StatTotals::layers` | the sums of a statistic, one per parameter |
| `ItemDescriber::shown_sign` | the factor, 1 or -1, that gives a value the sign of its text. The total chooses the factor. The line and all its parts share it |
| `ItemDescriber::summed_stat_text` | the text of a sum. None for a statistic by time or without text. Such a statistic gives no line |
| `d2r-app` `AdvancedStatLine::new` | a line of the API, its sources named. Served as `CharacterStats.advanced` (one list per weapon set) and `MercenaryStats.advanced` |
| `shares::shared_lines`, `statistics::detail` | the first shares the points of the sum between the parts ([Whole points of the parts](#whole-points-of-the-parts)). The second leaves out the parts at 0 |

- The texts are in the language of the items. `character_scan` of `d2r-app` passes `Languages.items` to `character_advanced_lines` and to `mercenary_advanced_lines`.
- The lines are built from the sources of `Bonuses` of `statistics`. `Bonuses::from` takes them from the `DetailedTotals` of `placement::attributes`. For a character, `damage::sheet_totals` gives these totals. `character_statistics`, `character_breakdown` and `character_with_skills` read it too, so the attack speed is the same everywhere.
- For a mercenary, `damage::sheet_totals_of_the_mercenary` gives them. `mercenary_statistics`, `mercenary_breakdown` and `mercenary_with_skills` read it too. `Bonuses::and_skills` adds the [passive skills](#passive-skills-in-the-statistics).
- `value` and the parts are in the unit of the text. For `item_howl` (monsters that flee), the save counts in 128ths and the text shows a percentage.
- `shown_value` of `describe/stat.rs` converts such a value. It does so when the `descfunc` of the statistic is 5 or 10. This column of `itemstatcost.txt` chooses the form of the text. The text and the lines both use it.
- `shown_sign` of `describe/stat.rs` gives the sign of the lines. The text already has its sign, so it does not use this function. The factor is -1 in two cases:
  - the string of the game contains `-%d`. The minus is written before the number. This is the case of `item_fractionaltargetac` (defense of the target), `passive_fire_pierce`, `passive_ltng_pierce`, `passive_cold_pierce`, `passive_pois_pierce`, `passive_mag_pierce` and `passive_dmg_pierce` (resistances of the enemy);
  - the `descfunc` is 29 and the sum is negative. The text then drops the minus. This is the case of `damageresist`. A sum of -10 gives "Physical Damage Received Increased by 10%" and the value 10.
- The tests `the_right_claw_alone_gives_what_acts_on_the_hits_of_the_reference_assassin` and `a_weapon_gives_what_acts_on_the_hits_in_the_right_hand_only` check the captures of Anjali and of Picsou. `a_weapon_alone_gives_what_acts_on_the_hits_in_either_hand` checks a single weapon.
- The test `the_value_and_the_sources_of_every_line_have_the_sign_and_the_number_of_its_text` compares each line that shows a number with its text. It covers the advanced statistics whose text shows a number, both kinds of game and both languages.

### Resistances

**Where the scrolls are read**: `Character.anya_scrolls` (`d2r-save` `read_quests`):

- after the `Woo!` marker of the `.d2s` come a version (4 bytes) and a size (2 bytes), then 96 bytes of quest data per difficulty;
- the 16-bit word of "Prison of Ice" (act 5, quest 3) is at offset 74 of each difficulty (`Character.quests[difficulty][23]`);
- the scroll read is bit 7 of that word (`0x0080`). It is a flag of this quest, not bit 0 "completed";
- same layout in versions 97 to 105;
- on Eikar, bits 7 to 10 are all set.

**How they count**: `anya_resistance` (`d2r-core` `statistics`) gives 10 per scroll read, whatever its difficulty. `Base.quest_resistance` holds the total. The values and their details use this total in the three difficulties. The test `the_resistances_of_the_reference_paladins_are_those_of_the_game` pins what the game shows for two characters:

- Baltazar: the four resistances in the three difficulties;
- Clood: lightning in Nightmare, cold and poison in Normal and in Nightmare.

## Quests and waypoints

| Rule | Crate | Module, function or type | What it does |
|---|---|---|---|
| Quest word | `d2r-core` | `quest_status` | reads the bits of a quest word |
| Quest state | `d2r-core` | `quest_status::quest_status`, `QuestState` | gives the state of a quest: `done`, `started` or `notStarted` |
| Reward not collected yet | `d2r-core` | `QuestReward` | the reward to collect: `imbue`, `socket`, `personalize`, `pending` or `scroll` |
| What each quest gives | front end | texts `quests.rewardOf.<id>` | one text per quest, in each language |
| Waypoints | `d2r-game-data` | `quest_names`, `waypoint_act` | the names of the quests and waypoints, and the act of a waypoint |
| Waypoints | `d2r-app` | `QuestAct::all` | groups the quests and the waypoints by act. Served as `CharacterDetail.quests` |

Names of the bits in the code:

| Bit | Constant |
|---|---|
| 0 | `COMPLETED` |
| 1 | `REQUIREMENTS_MET` |
| 2 | `RECEIVED` |
| 7 | `SCROLL_READ` |
| 12 | `CLOSED` |
| 13 | `DONE_IN_CURRENT_GAME` |

## Skills

| Rule | Crate | Function, type or field | What it does |
|---|---|---|---|
| Layout of the skill trees | `d2r-game-data` | `skills_and_classes::class_skill_tree`, `SkillTreeCell` | the 30 skills of a class with their tree, row, column, prerequisites and required level |
| Layout of the skill trees | `d2r-game-data` | `CLASS_CODES` | the 8 class codes, in the order of the column `charclass` |
| Order of the skills in a save | `d2r-game-data` | `skills_and_classes::class_skill_ids` | the identifiers of the skills of a class, in the order of the save |
| Names | `d2r-game-data` | `skills_and_classes::skill_name`, `tree_name` | the name of a skill, and the name of a tree |
| Icon of a skill | front end | `SkillTreeCell.icon`, files of `frontend/src/assets/skills/` | the name of the icon file, and the files |
| Damage element of a skill | `d2r-game-data` | `skills_and_classes::SkillElement`, `skill_element` | the element of a skill. Served as `SkillCell.element` and `ItemSkillLine.element` |
| Level of a skill of the class | `d2r-core` | `statistics::skills::character_skills` | the levels of the skills of a character. Served as `CharacterSkills.class`: one `CharacterSkill { skill_id, level: SkillLevel }` per skill, in the order of the save |
| Level of a skill of the class | `d2r-core` | `SkillLevel` | `base` is the points invested (from `Character.skills`), `with_items` the level with the items, `detail` the lines of the detail |
| Level of a skill of the class | `d2r-core` | `placement::attributes::character_source_stats` | the raw statistics of each source of the active items |
| Skills from items outside the class | | `CharacterSkills.items` | their lines. A line whose `aura` is true is an item aura |
| Item auras | | `CharacterSkills.auras`, `ItemSkillLine.aura` | the auras of the items of the character |
| Item auras of the mercenary | `d2r-core` | `statistics::skills::mercenary_item_auras` | the auras of the items of the mercenary. Served as `MercenaryInfo.auras` |
| Skill bonuses of the items | | `CharacterSkills.bonuses`, `SkillTrees.bonuses` | the lines of the summary |
| Formulas of a skill | `d2r-game-data` | `skills_and_classes::skill_effects`, `skill_effects::SkillEffects` | the parameters of a skill, its attack rating, its elemental damage, its passive statistics and those of its aura ([below](#formulas-of-a-skill)) |
| Damage of a missile | `d2r-game-data` | `missiles::Missiles`, `missiles::Missile` | the damage of a missile by level ([below](#damage-of-a-missile)) |
| Skills of the two buttons | `d2r-core` | `statistics::usable_skills::usable_skills`, `statistics::button_choice::ChosenButtons::of` | the skills that a character can put on a button, and those that its buttons hold ([below](#skills-of-the-two-buttons)) |
| Skills of the mercenary | `d2r-core` | `statistics::mercenary_skills`, `statistics::selected_skill::mercenary_selected_skill` | the skills of a mercenary and their values ([below](#skills-of-the-mercenary)) |
| Values of a selected skill | `d2r-core` | `statistics::selected_skill::character_selected_skill` | the attack rating and the damages of a selected skill, spells included ([below](#values-of-a-selected-skill)) |

Kinds of the skill bonuses in the API: `allSkills`, `classSkills`, `tree`, `elementSkills`, `skill`, `otherSkill`, `aura`.

### Formulas of a skill

The rule is in [business-rules.md](../functional/calculation-engine.md#formulas-of-a-skill). The code is in three modules of `d2r-game-data`: `skill_effects`, `skill_formulas` and `skill_screen`. `statistics::passives` reads the formulas of the passive skills (see [below](#passive-skills-in-the-statistics)). `statistics::auras` reads those of the auras (see [below](#auras-that-act-on-a-character)).

| Rule | Function or field | What it does |
|---|---|---|
| Columns of a skill | `SkillEffects.numbers` | a `SkillNumbers`, the numbers that the formulas use |
| Columns of a skill | `SkillNumbers.params` | `Param1` to `Param20` |
| Columns of a skill | `SkillNumbers.to_hit` | `ToHit` and `LevToHit`. `None` when the skill has a `ToHitCalc` |
| Columns of a skill | `SkillNumbers.damage` | an `ElementalDamage`: `min` (`EMin…`), `max` (`EMax…`), `hit_shift` (`HitShift`), `synergy` (`EDmgSymPerCalc`) |
| Columns of a skill | `SkillNumbers.calcs` | `calc1` to `calc10` |
| Columns of a skill | `SkillEffects.element_length` | `ELen`…: the length of the elemental damage, for the [poison of a selected skill](#damage-of-a-selected-spell) |
| Columns of a skill | `SkillEffects.passive`, `passive_state`, `passive_item_type`, `passive_weapon_count` | `passive`, `passivestate`, `passiveitype`, `passivereqweaponcount` |
| Columns of a skill | `SkillEffects.passive_stats` | one `StatFormula` per `passivestat…` that is not empty, with its `passivecalc…` |
| Columns of a skill | `SkillEffects.aura`, `aura_state`, `aura_filter` | `aura`, `aurastate`, `aurafilter` |
| Columns of a skill | `SkillEffects.aura_stats` | one `StatFormula` per `aurastat…` that is not empty, with its `aurastatcalc…` |
| Symbols of a formula | `skill_formulas::evaluate` | reads the formula once, from left to right. It calculates on the way, with 64-bit whole numbers |
| Symbols of a formula | `skill_formulas::evaluate_with_params`, `Named` | the same, for a formula that names a parameter of a skill or of a missile. The caller gives these parameters. `evaluate` gives none |
| Symbols of a formula | `Reader::operand` | the end of the formula closes a parenthesis left open |
| Symbols of a formula | `FormulaLevel` | `with_items` is `lvl`, `base` is `blvl` |
| Symbols of a formula | `Reader::choice`, `Reader::comparison` | `a ? b : c`, then `<` and `>` |
| Symbols of a formula | `Reader::calc` | `clc1` to `clc9` and `clc0`. It calculates the formula without its own text in the numbers |
| What the character screen shows for a skill | `skill_screen::SkillScreen`, fields `attack_rating` and `damage` | the numbers of `descatt` and of `descdam`. `None` for an empty cell |
| What the character screen shows for a skill | `SkillScreen.damage_formulas` | `ddam calc1` and `ddam calc2` |
| What the character screen shows for a skill | `SkillScreen.missile` | `descmissile1` |
| What the character screen shows for a skill | `SkillScreen.missile_with_mastery` | whether one of `desccalca1` to `desccalca6` holds `m1nm` |
| What the character screen shows for a skill | `SkillsAndClasses::skill_screen` | the `SkillScreen` of a skill. It is empty for a skill without a row in `skilldesc.txt` |
| Elemental damage of a skill | `skill_formulas::DamageByLevel`, `BRACKETS` | the damage at level 1 and the five amounts per level. `BRACKETS` holds the levels of each amount |
| Elemental damage of a skill | `DamageByLevel::in_256ths` | the damage at a level, in 256ths of a point. The skills, the spells and the missiles use it |
| Elemental damage of a skill | `Reader::damage`, `Reader::synergy` | the damage in 256ths of a point, and the percentage of the other skills |
| Formulas left out | `skill_formulas::evaluate`, `StatFormula::value` | give `None` |

- `evaluate` also gives `None` in these cases:
  - a division by zero;
  - a result beyond 64 bits;
  - a parameter the skill does not have;
  - a skill the caller does not know;
  - a numbered formula that uses itself, alone or through another one;
  - a numbered formula that is empty.
- `evaluate` calculates both values of `a ? b : c`. When one of them gives `None`, the whole formula gives `None`.
- `evaluate` calculates at any level. The caller leaves out a skill of level 0.
- The formula of a synergy cannot use the damage, the attack rating nor the numbered formulas of its skill. In this case, it gives `None`. So a damage never depends on itself.
- The caller gives the levels of the other skills through `skill_level`. `statistics::passives` knows none of them. For such a caller, the damage of a skill with a synergy is `None`.
- `aura` is also true for three weapon masteries of the Barbarian, and for some skills of no class. A caller that wants the auras of the Paladin also checks `SkillDef.class_id`.

Tests, in the three modules:

| Test | File | What it checks |
|---|---|---|
| `every_formula_of_the_passive_skills_and_of_the_auras_is_evaluated_but_these` | `skill_effects.rs` | the exact list of the formulas left out, and the number of the others, in both kinds of game |
| `every_formula_of_a_row_marked_as_an_aura_is_evaluated_but_these` | `skill_effects.rs` | the same for every row with `aura` at 1. The rows of no class count too |
| `every_numbered_column_of_the_tables_is_read` | `skill_effects.rs` | the numbers of the columns `Param…`, `calc…`, `passivestat…`, `passivecalc…`, `aurastat…`, `aurastatcalc…`, `EMinLev…`, `EMaxLev…`, `MinLevDam…`, `MaxLevDam…` and `ELevLen…` |
| `no_formula_of_the_game_stops_the_evaluation` | `skill_effects.rs` | every formula of every `calc` column goes through `evaluate`, at low, high and absurd levels |
| `the_values_of_skills_of_the_game_at_some_levels` | `skill_effects.rs` | the values of the examples of the rule |
| `fanaticism_gives_a_percentage_of_attack_rating` | `skill_effects.rs` | the example of Fanaticism of the rule |
| `thorns_returns_a_damage_in_whole_points` | `skill_effects.rs` | the example of Thorns of the rule |
| `holy_fire_adds_fire_damage_to_the_attacks` | `skill_effects.rs` | the examples of Holy Fire of the rule |
| `holy_freeze_adds_cold_damage_to_the_attacks` | `skill_effects.rs` | the examples of Holy Freeze of the rule |
| `holy_shock_adds_lightning_damage_to_the_attacks` | `skill_effects.rs` | the examples of Holy Shock of the rule |
| `the_damage_of_a_skill_grows_by_another_amount_in_each_bracket_of_levels` | `skill_formulas.rs` | the first and the last level of each bracket |
| `a_pair_of_digits_names_two_parameters_that_follow_each_other` | `skill_formulas.rs` | the seven pairs of digits |
| `a_condition_chooses_between_two_values` | `skill_formulas.rs` | both values of a condition, one condition in another |
| `a_formula_can_use_the_numbered_formulas_of_its_skill` | `skill_formulas.rs` | the numbered formulas, and those that use themselves |
| `every_damage_formula_of_the_active_skills_is_evaluated_but_these` | `skill_screen.rs` | the exact list of the damage formulas left out, and the number of the others, in both kinds of game |
| `the_damage_formulas_of_berserk_zeal_strafe_and_jab_at_some_levels` | `skill_screen.rs` | the examples of the rule |
| `the_damage_formulas_of_the_warlock_use_the_formulas_of_the_skill` | `skill_screen.rs` | Echoing Strike and Mirrored Blades, whose formulas use `clc5` and `clc6` |

### Skills of the two buttons

Rules: [Skills of the two buttons](../functional/calculation-engine.md#skills-of-the-two-buttons). These functions are in `d2r-core`, unless a module is named.

| Rule | Function or type | What it does |
|---|---|---|
| Skills that a character can use | `statistics::usable_skills::usable_skills(kind, character, weapon_set)` | the `UsableSkill` of a weapon set, in the order of the rule |
| Skills that a character can use | `UsableSkill` | a skill: its identifier and the fields below |
| Skills that a character can use | `UsableSkill.level` | a `FormulaLevel`: the points and the level with the items |
| Skills that a character can use | `UsableSkill.place` | its place in the skill trees (`SkillTreeCell`) |
| Skills that a character can use | `UsableSkill.aura`, `UsableSkill.buttons` | whether it is an aura, and the buttons that accept it |
| Skills that a character can use | `usable_skills::ATTACK` | the identifier of Attack |
| Buttons that accept a skill | `d2r-game-data` `skill_buttons::AcceptedButtons`, `SkillsAndClasses::accepted_buttons(id)` | the columns `leftskill` and `rightskill` |
| Skill that a button holds | `statistics::button_choice::ChosenButtons::of(usable, saved, asked)` | the two skills of a weapon set |
| Skill that a button holds | `button_choice::AskedButtons` | the skills that the user asks for. `None` stands for the skill of the save |
| Aura of the buttons | `ChosenButtons::own_aura(usable)` | the aura of the right button, for `AuraChoice.own` |
| Skills of the buttons in the API | `d2r-app` `skill_buttons_dto::HeldSkills::of_each_set(kind, character, asked)` | the usable skills and the skills of the buttons for each weapon set, without their values |
| Skills of the buttons in the API | `HeldSkills::own_aura` | the active aura of the character |
| Skills of the buttons in the API | `HeldSkills::with_values(auras, timed, names)` | the `SkillButtons` of the API with their values. `timed` holds the `TimedSkill`s of the weapon set. They give the state of Holy Shield for Smite, and the active shape |
| Auras of the items in the API | `SkillButtons.auras` | the `ItemAura`s of the API: the [auras of the items](#values-of-a-selected-skill) that `character_item_auras` gives, with their name and their icon |
| Choices of the user | `d2r-app` `sheet_choice::SheetChoice` | what a request chooses: the auras, the skills of the buttons, the skill of the mercenary and the skills with a duration |

- `usable_skills` takes the levels of `skills::character_skills`, those of the Skills tab.
- `UsableSkill.level` is `None` for Attack, Throw and Left Hand Throw. `UsableSkill.place` is `None` for a skill that is not of the class.
- Throw and Left Hand Throw are usable when `selected_skill::holds_a_weapon_to_throw` is true. This function checks that the character holds the weapon that the skill asks for. It reads the weapons only, not the damage.
- `ChosenButtons::of` and `own_aura` are pure. They work on one weapon set. `saved` is an element of `Character.skill_buttons`.
- `character_scan::wearers` calls `HeldSkills::own_aura`, then `HeldSkills::with_values`. The aura of the buttons comes first, because it changes the values of the skills themselves.
- The save holds unsigned words. A word that does not fit in an identifier names no skill.

| Test | File | What it checks |
|---|---|---|
| the tests of `usable_skills.rs` | `src/statistics/usable_skills.rs` | the skills of the class and of the items, the thrown weapons, the skills left out |
| the tests of `skill_buttons.rs` | `d2r-game-data` `src/skill_buttons.rs` | the two columns. For every class skill of both kinds of game: no button for a passive skill, no left button for an aura |
| the tests of `button_choice.rs` | `src/statistics/button_choice.rs` | each branch of the diagram, and the own aura |
| the four tests of the reference characters | `tests/button_choice_reference_saves.rs` | the examples of the rule. The aura of Baltazar counts in every value of his weapon set I, those of his mercenary included. It does not count with his weapon set II |

### Values of a selected skill

Rules: [Values of a selected skill](../functional/calculation-engine.md#values-of-a-selected-skill). These functions are in `d2r-core`, `statistics`, unless a module is named. `d2r-app` `skill_buttons_dto` calls them.

| Function or type | What it does |
|---|---|
| `selected_skill::character_selected_skill(kind, character, weapon_set, choice, skill_id)` | the values of a skill. `None` for a skill whose calculation is not known, or that the character does not have |
| `selected_skill::selected_skill(attacker, choice, skill_id)` | the calculation itself. A character and its mercenary share it. `attacker::Attacker` gives what differs. The function is private |
| `selected_skill::character_item_auras(kind, character, weapon_set, choice)` | the active auras of the items, when they deal damage around the character. The result is a list of `ItemAura`, with `skill_id`, `level` and `values` |
| `selected_skill::SelectedSkill` | the result. Its variants are in the next four rows |
| `SelectedSkill::OtherWeaponNeeded` | the weapon condition is not met |
| `SelectedSkill::Hits` | a skill that hits with a weapon |
| `SelectedSkill::Spell` | a spell, with its damages |
| `SelectedSkill::Lasting` | a spell shown per second |
| `lasting_damage::LastingSpell`, field `per_second` | the damage per second |
| `LastingSpell.hit` | the damage at once of a spell that leaves a missile |
| `selected_skill::SkillHits`, fields `weapons` and `converted` | one `SkillHit` per weapon, and the `ConvertedPart` |
| `SkillHits.own_damage` | the damage of the skill itself, for Leap Attack, Charged Strike, Lightning Strike and the javelins of the Amazon. It is a `Damage` of any type, with its detail. It is shown apart, and `weapons` does not hold it |
| `selected_skill::SkillHit`, field `index` | the index, in the items, of the weapon, of the shield or of the boots |
| `SkillHit.attack_rating`, `SkillHit.damage` | the two values. Each one is `None` when the game shows none or when a part of it is not known |
| `selected_skill::ConvertedPart` | the part of the physical damage that the skill turns into another damage: its `kind` and its `percent` |
| `selected_skill::used_weapons` | the weapons that the skill uses, or none when the condition is not met |
| `shapes::Shape` | `Werewolf` or `Werebear`. `Shape::ALL` holds them in order, the default one first |
| `shapes::possible_shapes(kind, character, weapon_set, skill_id)` | the shapes in which the character can use the skill, the default one first. Empty for a skill without a shape |
| `shapes::shape_bonuses` | what the active shape gives. Without an active shape that the skill accepts, the first possible shape counts. `None` when the character has no skill of an accepted shape: the selected skill, spell or not, then has no value |
| `d2r-game-data` `skill_use::SkillUse`, `SkillsAndClasses::skill_use` | the columns of `skills.txt` that tell how a skill uses a weapon |
| `d2r-game-data` `skill_screen::SkillScreen` | `descatt`, `descdam`, the formulas of the damage, the formula of the converted part (`converted_percent`) and the missile of the description |
| `skill_bonuses::SkillBonuses` | what the passive skills, the masteries and the auras give. `with_skills` and `two_weapons` use it too |
| `attack::character_rating`, `damage::weapon_damage` | the attack rating and the damages from the bonuses |
| `ItemBase.throw_damage` of `codec_tables` | `minmisdam` and `maxmisdam` of `weapons.txt` |
| `shield_and_boots::character_strike` | the values of Smite and of the kicks ([below](#smite-and-the-kicks)) |
| `d2r-app` `skill_buttons_dto::SkillValues::new(selected, names)` | the `SkillValues` of the API. Each variant of `SelectedSkill` has its `SkillValuesKind`. The kind is `None` without a value |

- `character_item_auras` keeps the auras of `CharacterSkills.auras` whose `descdam` is `AROUND_THE_BEARER`. It then calls `Caster::around` at the level of the items. The detail names the aura with `Source::Skill`.
- `auras::auras_at` gives `character_item_auras` the auras that the choice offers. An aura that is not offered, such as Sanctuary, always acts.
- `AuraChoice::own_with` gives the aura of the right button. When it is the same aura, `character_item_auras` compares the two levels.
- The selected skill is one more source of bonuses, `Source::Skill`. It gives `item_tohit_percent`, `damagepercent`, `mindamage` and `maxdamage`.
- `damage::physical` adds the flat damage of a skill to the sum of the flat damages. The percents raise it.
- `elemental_parts` gives the three damages of Vengeance. `PARTS` holds each element with its formula. `Caster::part_of` calculates one of them.
- A spell with `SkillUse.needs_weapon` gives `OtherWeaponNeeded` without its weapon. Only Blade Warp does. The test `blade_warp_has_no_value_with_a_weapon_that_the_character_cannot_use` covers a weapon whose requirements are not met.
- `used_weapons` asks for two weapons when `weapsel` is 3 and the table names the types of the other hand. Otherwise, one weapon is enough.
- `SkillUse::accepts_bare_hands` tells whether a character without a weapon can use a skill. It reads the types of weapons of the skill. `selected_skill` calls it when `used_weapons` gives bare hands. It does not call it for a mercenary.
- `WHOLE_WEAPON` is the `SrcDam` of a skill that keeps the whole damage of the weapon. `SkillPercents.weapon_part` holds the part, over `WHOLE_WEAPON`.
- `part_of_the_hit` takes the part of the whole points of each damage. The physical damage already has its percents, its rounding and its normal damage. `shares::shared_ranges` then rounds the sum down once. `joined` then adds the own damage of the skill. It does so for each calculation that adds this damage, such as the blades and the arrows.
- For `WEAPON_AS_ITS_ELEMENT`, `selected_skill` follows these steps:
  1. It removes the percent of the element from the totals of the items.
  2. It keeps the physical damage and the damage of the element.
  3. It joins the own damage.
  4. It calls `part_of_the_hit`, as for Multiple Shot. The own damage then has the part too.
- `Cast::raised` looks at `DamageByLevel.steps` of the minimum. When they are all 0, the lines of the synergies add 0 to the minimum. The spells, the own damages of the skills and the missiles all use `Cast::raised`.
- For `OWN_DAMAGE_RAISED`, `damage::physical` gets the lines of the own damage as flat damages (`mindamage`, `maxdamage`). The percents then raise them. The part of the weapon comes before these percents:
  1. `Attacker::damage_before_percents` gives the damage that the percents raise. `damage::raised_lines` holds its lines.
  2. The skill gives what the part takes away as a negative `mindamage` and `maxdamage`.
  3. `part_of_the_hit` gets the normal damage (`damage::normal_damage`) in its `normal` argument. For the physical damage, it takes the part of this normal damage only.
- `SkillPercents.of_the_whole` holds the percent of `ddam calc1`. `part_of_the_hit` applies this percent to the whole damage and to each line.
- `converted_percent` is the formula beside the text `Convphy2elemalt` or `Convphy2magalt` of a description. The game swaps the two names. `Convphy2elemalt` says "to Magic Damage". So the kind comes from the element of the skill. A skill without an element gives magic damage.
- A `damage` that is there is complete. `Spell` never holds a part of a damage.

Some constants of `selected_skill` name a calculation, a number of `descdam`:

| Constant | Number | What the calculation gives |
|---|---|---|
| `EXPLOSION_ADDED` | 6 | the damage of the weapon and that of the explosion of the missile |
| `ELEMENT_APART` | 17 | the own damage goes into `SkillHits.own_damage`, as for `OWN_DAMAGE_APART` |
| `CHARGES_APART` | 18 | the damage of the weapon, without a charge |
| `CHARGES_OF_EACH_WEAPON` | 20 | the damage of each weapon, without a charge |
| `WEAPON_AS_ITS_ELEMENT` | 21 | the damage of the thrown weapon and the own damage, as the element of the skill |
| `OWN_DAMAGE_THROWN` | 22 | the damage of the thrown weapon. The own damage goes into `SkillHits.own_damage`, as for `ELEMENT_APART` |
| `OWN_DAMAGE_ALONE` | 23 | the own damage alone |
| `OWN_DAMAGE_OF_A_BLADE` | 24 | the same as `OWN_DAMAGE_ADDED`, for Blade Fury |
| `AROUND_THE_BEARER` | 25 | the damage of an aura around its bearer, given by `Caster::around` |
| `OWN_DAMAGE_RAISED` | 28 | a part of the damage of the weapon, and the own damage. The percents raise both |

A skill of `OWN_DAMAGE_ALONE` or of `AROUND_THE_BEARER` gives `Hits` when it has a `descatt`, and `Spell` when it has none:

- Rabies has a `descatt`, so it gives `Hits`.
- Blood Boil has none, so it gives `Spell`.
- The auras have none, so they give `Spell`.

| Test | File | What it pins |
|---|---|---|
| `the_plain_attack_has_the_values_of_the_sheet_that_the_game_shows` | `tests/selected_skill_reference_saves.rs` | the plain attack of Picsou, Valhara and Clood, as the captures show it |
| `berserk_of_the_reference_barbarian_hits_with_each_of_its_two_weapons`, and the tests of Strafe, of Zeal, of Vengeance and of the arrows | `tests/selected_skill_reference_saves.rs` | the other examples of the rule |
| `multiple_shot_of_the_reference_amazon_keeps_a_part_of_her_whole_damage` | `tests/selected_skill_reference_saves.rs` | the two captures of Multiple Shot of Valhara: her weapon set I, then her weapon set II with Fanaticism. Also her weapon set II without an aura |
| `a_skill_keeps_a_part_of_the_whole_damage_rounded_down_once`, `a_part_of_the_whole_damage_counts_the_normal_damage_and_the_poison`, `a_kind_of_which_the_part_has_no_point_is_left_out` | `src/statistics/selected_skill.rs` | the first capture in memory with its lines, then the normal damage and the poison, then a type of damage at 0 |
| `the_part_of_the_weapon_is_taken_after_the_percents`, `the_lines_of_a_part_add_up_when_their_exact_values_exceed_it` | `src/statistics/selected_skill.rs` | the second capture in memory, then a detail whose exact lines exceed the value of the game |
| `blade_shield_with_bare_hands_has_the_damage_that_the_game_shows`, `the_blades_of_the_assassin_add_their_own_damage_to_a_part_of_that_of_the_weapon` | `src/statistics/selected_skill.rs` | the capture of Blade Shield, in memory, then the three skills of blades with a claw |
| `echoing_strike_raises_its_own_damage_with_a_part_of_that_of_the_weapon`, `the_percent_of_the_screen_of_echoing_strike_applies_to_its_whole_damage` | `src/statistics/selected_skill.rs` | the capture of Echoing Strike, in memory with its lines, then the percent of `ddam calc1` |
| `charged_strike_has_the_two_values_that_the_game_shows`, `lightning_bolt_has_the_damage_that_the_game_shows`, `the_lightning_of_an_aura_counts_in_lightning_bolt` | `src/statistics/selected_skill.rs` | the four captures, in memory, then the lightning of an aura |
| `the_javelins_have_the_two_values_that_the_game_shows`, `the_own_damage_of_the_skill_of_a_javelin_is_apart_from_that_of_the_throw`, `the_poison_of_the_items_does_not_change_the_own_poison_of_a_javelin` | `src/statistics/selected_skill.rs` | the captures of Lightning Fury, of Plague Javelin and of Lightning Strike, in memory, then the three javelins, and a poison on the items |
| `berserk_with_bare_hands_has_the_values_that_the_game_shows` | `tests/selected_skill_reference_saves.rs` | the captures of Attack and of Berserk of Picsou with both hands empty |
| `a_skill_that_asks_for_a_kind_of_weapon_does_not_work_with_bare_hands` | `src/statistics/selected_skill.rs` | the skills of four classes that work with bare hands, and a weapon that the character cannot use |
| `the_synergies_only_raise_a_minimum_that_grows_with_the_level` | `tests/spell_damage_reference_saves.rs` | the captures of Lightning, of Charged Bolt and of Nova of Ilda |
| `the_skills_whose_minimum_never_grows_have_a_minimum_of_one_point_of_lightning`, `the_missiles_with_a_synergy_and_a_minimum_that_never_grows_have_one_point_of_lightning` | `src/statistics/spell_damage.rs`, `d2r-game-data` `src/missiles.rs` | the lists of the skills and of the missiles whose minimum never grows |
| `the_charges_of_the_reference_assassin` | `tests/selected_skill_reference_saves.rs` | Fists of Fire, Claws of Thunder, Blades of Ice and Royal Strike of Anjali |
| `dragon_claw_and_tiger_strike_of_the_reference_assassin` | `tests/selected_skill_reference_saves.rs` | the captures of Dragon Claw and of Tiger Strike of Anjali |
| `the_damage_of_holy_freeze_and_of_holy_shock_that_the_game_shows`, `the_damage_of_holy_fire_that_its_tooltip_shows` | `tests/selected_skill_reference_saves.rs` | the captures of the auras of Clood and of Qarom |
| `the_damage_of_holy_fire_that_the_game_shows_with_one_more_point_in_resist_fire` | `tests/selected_skill_reference_saves.rs` | Holy Fire of Clood, with the 6 points of the reference save, then with the 7 points that he had in the game |
| `an_aura_has_the_damage_that_it_deals_around_its_bearer`, `an_aura_that_an_item_gives_to_another_class_has_no_synergy` | `src/statistics/selected_skill.rs` | the doubled maximum, the percent of the element, Sanctuary, an aura without a synergy |
| `an_aura_of_the_items_has_its_damage_around_the_character_with_each_weapon_set`, `the_highest_level_of_an_aura_of_the_items_and_of_the_right_button_acts`, `sanctuary_of_an_item_always_acts` | `src/statistics/selected_skill.rs` | the auras of the items: their level, the choice, the button |
| `holy_shock_of_the_items_around_the_reference_sorceress` | `tests/spell_damage_reference_saves.rs` | the example of Ilda |
| `the_class_skills_that_have_a_value_are_these` | `src/statistics/selected_skill.rs` | what each class skill gives, by number of `descdam`. It is a weapon, a shield, boots, a spell, a damage per second, an attack rating alone or nothing |
| the tests of `selected_skill.rs` | `src/statistics/selected_skill.rs` | each number of `descdam` and of `descatt`, the weapon condition, the shapes, the thrown weapons, the skills without a value |
| the tests of `shapes.rs` | `src/statistics/shapes.rs` | every class skill that asks for a shape, with and without it, Fire Claws in each shape and without a choice, the skills of one shape, Shock Wave, the possible shapes |
| the tests of `skill_use.rs` | `d2r-game-data` `src/skill_use.rs` | the reading of the columns |

#### Smite and the kicks

The rule is in [business-rules.md](../functional/calculation-engine.md#smite-and-the-kicks). The code is in `statistics::shield_and_boots`, private to `statistics`. `character_selected_skill` calls `character_strike` for the numbers `SMITE`, `KICK` and `FIRE_KICK` of `descdam`.

| Rule | Function or type | What it does |
|---|---|---|
| Smite and the kicks | `character_strike(kind, character, weapon_set, choice, skill_id)` | the value of the skill, always with one `SkillHit`. `OtherWeaponNeeded` for Smite without a shield that counts |
| Smite | `Strike::smite` | the damage of the shield. `None` when a weapon in hand gives one of `DAMAGES_OF_A_WEAPON` |
| A kick | `Strike::kick` | the attack rating, then the damages. No damage with ethereal boots |
| Attack rating of a kick | `Strike::kick_rating` | puts back the `item_tohit_percent` of one weapon, the first of `Strike.weapons`. It calls `character_totals_without_weapons`, which then leaves out the `damagerelated` statistics of the other weapon alone |
| Damages of a kick | `Strike::kick_damages` | calls `damage::kick_damage`. It keeps the physical damage alone for Dragon Talon and Dragon Flight. For Dragon Tail, it adds the fire of the skill with `spell_damage::joined` |
| Boots and attributes | `damage::kick_damage` | the physical damage, then the elemental damages. It rounds the damage of the boots and the damage of the attributes apart, then adds them |
| Base of the attributes | `damage::kick_base` | the damage of the strength and of the dexterity, with the percents of the skills and of the items. The line before the percents has `Source::Base`. The percent of the items has `Source::Percent`, and each skill keeps its own source |
| Shield or boots that hit | `Strike::striker` | the shield or the boots among `attributes::character_counted_items` |
| Steps of the damage of Smite | `Strike::physical` | the physical damage. `None` for an ethereal item, or without a damage. It calls `damage::shield_damage` with `Weapon::shield_or_boots` in the place of the weapon |
| Flat damage of the items and Smite | `Wearer.flat_damage` of `damage` | tells whether the flat damage of the items counts. `damage::shield_damage` alone sets it to `false`. The normal damage does not depend on it |
| Holy Shield counts for Smite alone | `selected_skill::holy_shield_changes(kind, skill_id)` | true when the calculation of the skill is `SMITE`. `HeldSkills::with_values` then puts the state of Holy Shield in `SkillButton.holyShield` of the API |
| Damage of Holy Shield | `holy_shield_damage` | the `Caster::own_damages` of Holy Shield, as `mindamage` and `maxdamage` of its own `Source::Skill`. `Strike::smite` always calls it. It gives none when Holy Shield is not active |
| Kick damage of the items | `add_kick_damage` | adds `item_kickdamage` to the flat damage of each source |
| Weapons in hand | `attributes::character_totals_without_weapons` | the bonuses of the items, without the `damagerelated` statistics of the weapons |

- `SkillBonuses::without_weapon` gives the passive skills and the auras. The masteries of the weapons are left out.
- `SkillHit.index` is the index of the shield or of the boots. It is `None` for a kick without boots that count.
- The damages of the shield and of the boots are `ItemBase.one_hand_damage` (`mindam`, `maxdam` of `armor.txt`), with `strength_bonus` and `dexterity_bonus`.

| Test | File | What it checks |
|---|---|---|
| the tests of `shield_and_boots.rs` | `src/statistics/shield_and_boots.rs` | the steps, Holy Shield, the auras, the items and the weapons that count or not, the cases without a value, the damage of the attributes, the fire of Dragon Tail and the elements of the items, the two captures with a character in memory |
| `smite_of_the_reference_paladin_with_his_shield` | `tests/selected_skill_reference_saves.rs` | the example of Smite, with and without Holy Shield |
| `the_flat_damage_of_the_items_does_not_count_for_smite` | `src/statistics/shield_and_boots.rs` | the two captures of Smite, with and without the charm |
| `the_percents_of_smite_raise_the_damage_of_holy_shield` | `src/statistics/shield_and_boots.rs` | the capture of Smite with Holy Shield active |
| `the_damage_of_holy_fire_that_its_tooltip_shows_without_a_charm` | `tests/selected_skill_reference_saves.rs` | Holy Fire 28 of the second capture |
| `the_kicks_of_the_reference_assassin` | `tests/selected_skill_reference_saves.rs` | Dragon Talon and Dragon Tail of Anjali, with each weapon set. The captures of the game show those of the set II |
| `the_kicks_with_the_boots_of_the_reference_paladin` | `tests/selected_skill_reference_saves.rs` | the three kicks, given to Qarom by an amulet added in memory |

#### Damage of a selected spell

The rule is in [business-rules.md](../functional/calculation-engine.md#damage-of-a-selected-spell). The code is in `statistics::spell_damage`, private to `statistics`.

| Rule | Function or type | What it does |
|---|---|---|
| Damage of a selected spell | `Caster::own_damages(skill_id, level, with_concentration)` | the damages that a skill deals by itself: the physical one, then the one of the element. Those at 0 are left out. `None` when a part is not calculated |
| Damage of an aura around its bearer | `Caster::around(skill_id, level)` | the damages of `Caster::own_damages`, raised by `SkillScreen.damage_formulas`. `ddam calc1` raises the minimum and `ddam calc2` the maximum. They apply to the whole points of one hit (`Steps::scaled`). `None` when a formula is not calculated |
| Own damage of a skill that uses the weapon | `joined(weapon, own)` | the damages of the weapon and the own ones, one for each kind. `None` for a poison in both |
| Steps of the calculation | `Cast::raised` | the steps, for one damage of the table (`TableDamage`). Concentration applies to the result of `Count::whole_points` |
| Steps of the calculation | `Cast::synergies` | the percent of a synergy formula, then the part of each skill. It first calculates the formula with all the points. It then calculates it once per skill, with the points of this skill alone |
| Vengeance | `Caster::part_of(physical, element, source, share)` | turns a percent of a physical damage into the damage of an element. The percents of this element raise it |
| Percent of the element of a spell | `Caster::percents` | the percent of the items, then what each passive skill gives |
| Blessed Hammer and Concentration | `Caster::concentration`, `Cast::eighths` | `concentration` gives the active Concentration and the whole percent that the skill takes. `eighths` gives the number of eighths that the skill takes (`clc1`) |
| Lines of the detail of a spell | `Source::Skill`, `Source::Synergy`, `Source::Percent`, `Source::Aura` | the lines. `Source::Synergy` holds the points invested in another skill |

- `Caster::of` takes the levels, the passive skills and the auras of `SkillBonuses`.
- The physical damage of the table is `SkillUse.own_damage`.
- `DamageLine` of `d2r-app` writes `DamageKind::Magic` as the kind `magic`. Only the values of `skillButtons` hold it.
- `SourceNames::name` writes `Source::Synergy` as the kind `synergy`. It gives the name of the skill, and the points invested in it in the field `points`.

| Test | File | What it checks |
|---|---|---|
| `the_synergies_then_the_percents_of_the_element_raise_the_damage_of_a_spell` | `src/statistics/spell_damage.rs` | the order of the steps, and the lines of the detail |
| `concentration_raises_blessed_hammer_by_half_its_percent` | `src/statistics/spell_damage.rs` | Blessed Hammer with Concentration and its lines, with Might, without an aura. Half of the percent is rounded down |
| `an_even_percent_of_concentration_raises_the_whole_points_of_blessed_hammer` | `src/statistics/spell_damage.rs` | an even percent. Its half has no remainder, so only the points are rounded down first |
| `a_synergy_that_is_not_evaluated_gives_no_value_rather_than_a_wrong_one` | `src/statistics/spell_damage.rs` | an unknown symbol, an unknown skill |
| `the_own_damage_of_a_skill_joins_that_of_the_items_in_one_damage_of_its_kind` | `src/statistics/selected_skill.rs` | the sum of the two damages and its lines |
| the tests of the reference characters | `tests/spell_damage_reference_saves.rs` | the examples of the rule, and the arrows of Lydia with a bow that she can use |

#### Damage per second of a spell

The rule is in [business-rules.md](../functional/calculation-engine.md#damage-per-second-of-a-spell). The code is in `statistics::lasting_damage` and in `statistics::spell_damage`.

| Rule | Function or type | What it does |
|---|---|---|
| Damage per second of a spell | `Lasting::of(calculation)` | how a number of `descdam` counts: `Hits` with the times per second (8 and 9), or `Missile` (27). `None` for another number |
| Damage per second of a spell | `Lasting::spell` | the `LastingSpell` of a skill at a level |
| Spell that hits with its own damage | `Caster::per_second(skill_id, level, hits)` | the damage of the element of the skill, times `hits` |
| Spell that leaves a missile | `Caster::missile_per_second(skill_id, level)` | the damage per second of the missile, then the damage at once of the skill |
| Spell that leaves a missile | `Cast::factor` | the value of `ddam calc1` or `ddam calc2`: 1 without a formula, `None` for 0 |
| Spell that leaves a missile | `Caster::param` | the parameters of the skills and of the missiles that a formula names |
| Steps of the calculation | `Count` | how many times a damage counts, and its whole points: `Once`, `Frames` (a poison), `PerSecond`, `WholePoints` (Abyss) |

- The missile gets the element of the skill. A test checks that the table gives the same one.
- `Damage.frames` is the length of a poison. It is `None` for a damage per second. `Damage::seconds` gives this length in whole seconds.

| Test | File | What it checks |
|---|---|---|
| `the_descriptions_of_the_skills_give_the_hits_per_second` | `src/statistics/lasting_damage.rs` | the formulas of the descriptions, where 12 and 75 come from |
| `the_missile_has_its_own_synergy_and_the_percent_of_its_element` | `src/statistics/lasting_damage.rs` | Miasma Bolt and Miasma Chains |
| `the_formulas_of_the_screen_turn_the_hits_of_abyss_into_a_damage_per_second` | `src/statistics/lasting_damage.rs` | Abyss, rounded down twice |
| `rabies_has_an_attack_rating_and_its_poison_alone` | `src/statistics/lasting_damage.rs` | Rabies, with a poison on the items |
| `flame_wave_of_the_reference_warlock` | `tests/spell_damage_reference_saves.rs` | Flame Wave of Eikar with each weapon set |

### Skills of the mercenary

Rules: [Skills of the mercenary](../functional/calculation-engine.md#skills-of-the-mercenary). These functions are in `d2r-core`, `statistics`, unless a module is named.

| Rule | Function or type | What it does |
|---|---|---|
| Skills of each type | `MercenaryDef.skills` of `mercenaries` | the names of `Skill1` to `Skill6`, empty where the type has none |
| Level of a skill | `MercenaryAttributes.skill_levels` of `mercenaries` | the base levels, parallel to `MercenaryDef.skills` |
| Level of a skill | `mercenary_skills::mercenary_skill_at(kind, skills, character, position)` | one skill with its level and its detail. `skills::mercenary_skill` calls it for the variant skill |
| Skills of a mercenary | `mercenary_skills::mercenary_skills(kind, character)` | all of them, as `CharacterSkill` |
| Attack skill and aura | `mercenary_skills::ShownMercenarySkills::of(kind, character, asked)` | `attack`, `default_attack` and `aura`. An aura is a skill whose `SkillEffects.aura` is true |
| Default skill | `mercenary_skills::default_attack(skills, attacks)` | the first skill whose `SkillScreen.damage` (`descdam`) is filled, otherwise the first one |
| Values of a skill | `selected_skill::mercenary_selected_skill(kind, character, weapon_set, choice, skill_id)` | a `SelectedSkill`. `None` for a skill that the mercenary does not have. Attack is one of them |
| Values of a skill | `attacker::Attacker` | the levels, the items, the weapons, the attack rating and the damage of the wearer |
| No synergy, no mastery | `skill_bonuses::SkillBonuses::of_the_mercenary` | the skills are in `CharacterSkills.items`, not in `class`. The synergies and the masteries of the class then find nothing |
| Weapon of a skill | `Held.of_a_mercenary` of `selected_skill` | any weapon of a mercenary is of an accepted type |
| Percent of an element | `Caster.is_mercenary` of `spell_damage` | `Cast::elemental` gives `None` when the items of a mercenary have a percent of the element |
| Skills in the API | `d2r-app` `mercenary_skills_dto::MercenarySkills::new` | served as `MercenaryStats.skills` |
| Choice of the skill | `SheetChoice.mercenary_skill`, from the parameter `mercenarySkill` | the skill asked for |

| Test | File | What it checks |
|---|---|---|
| the tests of `attacker.rs` | `src/statistics/attacker.rs` | Jab, Bash, Frenzy, Fire Arrow, Fire Bolt and Holy Freeze of a mercenary, by hand. The damage keeps every line of the damage of the sheet |
| the tests of `mercenary_skills.rs` | `src/statistics/mercenary_skills.rs` | the levels, the default skill, the choice, the aura. Every skill of `hireling.txt` is a skill of `skills.txt` |
| `jab_of_the_reference_mercenaries`, `holy_freeze_around_the_reference_mercenaries` | `tests/selected_skill_reference_saves.rs` | the examples of the rule |
| the tests of `mercenary_skills_dto.rs` | `d2r-app` `src/scan/mercenary_skills_dto.rs` | the JSON |
| `the_mercenary_shows_the_skill_chosen_among_its_own` | `d2r-app` `src/scan/character_scan.rs` | the choice of a request |

### Damage of a missile

The rule is in [business-rules.md](../functional/calculation-engine.md#damage-of-a-missile). The code is in the module `missiles` of `d2r-game-data`. `statistics::spell_damage` of `d2r-core` uses it for the [damage per second of a spell](#damage-per-second-of-a-spell).

| Rule | Function or field | What it does |
|---|---|---|
| Damage of a missile | `Missiles::game(kind)` | the missiles of a kind of game |
| Damage of a missile | `Missiles::missile(name)` | one missile by its name, in upper or lower case. `None` for an unknown name |
| Columns of a missile | `Missile.physical_min`, `physical_max` | two `DamageByLevel` of `skill_formulas` (`MinDamage`…, `MaxDamage`…) |
| Columns of a missile | `Missile.elemental` | an `ElementalDamage` of `skill_formulas`, as for a skill. Its `hit_shift` also counts for the physical damage |
| Columns of a missile | `Missile.element`, `source_damage`, `skill` | `EType`, `SrcDamage`, `Skill`, as the table writes them |
| Columns of a missile | `Missile.range` | `Range`, without the double quotes around it. The formula of the range is not calculated |
| Columns of a missile | `Missile.params` | `Param1` to `Param5` |
| Damage of a missile at a level | `Missile::physical_damage(level)`, `Missile::elemental_damage(level)` | a `MissileDamage` in 256ths of a point, without the synergy. `None` beyond 64 bits |
| Damage of a missile at a level | `MissileDamage::whole_points` | the same damage in whole points. A caller that adds a synergy adds it before |
| Length of the elemental damage of a missile | `Missile.length`, `Missile::elemental_length(level)` | the length in frames. `ELevLen3` fills the last three brackets of a `DamageByLevel` |

The damage and the length use the same `DamageByLevel::at` as the skills. The levels of the brackets are written once, in `BRACKETS`.

### Passive skills in the statistics

Rules: [Passive skills in the statistics](../functional/calculation-engine.md#passive-skills-in-the-statistics). These functions are in `d2r-core`, `statistics`, unless a module is named.

| Function or type | What it does |
|---|---|
| `with_skills::character_with_skills(kind, character, weapon_set, choice, language)` | the values that the skills and the auras of an `AuraChoice` change with a `WeaponSet`. `None` when they change none |
| `with_skills::WithSkills` | the result: `life`, `mana`, `stamina`, `resistances`, `max_resistances`, `defense`, `attack_rating`, `damage` and `advanced` |
| `with_skills::mercenary_with_skills(kind, character, weapon_set, choice, language)` | the same for its mercenary, with its passive skill |
| `with_skills::ValueWithSkills` | a value and its `detail`. `changed` gives none when no line comes from a skill |
| `passives::passive_bonuses` | the skills that count, each with its statistics. It reads the levels of `timed_skills::levels_with`: first the skills of the class, then those of the items. For a mercenary, it reads those of `timed_skills::mercenary_skills_with`. These levels count an active Battle Command |
| `passives::OF_THE_POINTS` | `manarecoverybonus`, the statistic of Warmth. A skill that gives it counts its invested points (`SkillLevel.base`), not its level with the items. `Source::Skill` then holds these points as its level |
| `Bonuses` | the total of the bonuses and what each source gives. `Bonuses::from` takes the items, `and_skills` adds the skills |
| `Source::Skill` | the source of a line: the identifier of the skill and its level |
| `with_skills::raised_defense` | the defense with the skills, from the lines of `defense::character_defense` or of `defense::mercenary_defense` |
| `Maximum`, `MaximumPercent` | the computation of a maximum, and what its percent applies to |
| `d2r-app` `StatsWithSkills::new` | the values of the API, with the names of their sources. Served as `CharacterStats.withSkills` and `MercenaryStats.withSkills`, one element per weapon set of the character |
| `d2r-app` `SourceNames.skill` | the name of a skill in the item language. The line holds this name in `name` and the level in `level` |

**Lines of the passive skills.** Rules: [Lines of the passive skills](../functional/calculation-engine.md#lines-of-the-passive-skills).

| Function or type | What it does |
|---|---|
| `passive_lines::character_passive_lines(kind, character, weapon_set, choice, language)` | the skills with a line, as `PassiveSkillLines { skill_id, level, lines }` |
| `passive_lines::counted_passives(kind, character, weapon_set, choice)` | the passive skills that count, each one with its statistics. The `AuraChoice` tells whether Battle Command raises their levels. It checks the weapons with `damage::held_weapons`. `passive_chances` reads it too |
| `passive_lines::LINES` | the statistics that give a line, each one with the formula of its line in `skilldesc.txt` |
| `passives::passive_statistics` | the statistics of the passive skills whose type of weapon counts, each with the level that counts. `passive_bonuses` and `weapon_mastery` read it too |
| `SkillUse.weapon_types` | the types of weapon of the two hands. The second one makes Weapon Block ask for two claws |
| `SkillsAndClasses::skill_description` | the lines of the description of a skill, as `DescriptionLine { text_key, formula }` of the module `skill_description` of `d2r-game-data` |
| `d2r-app` `PassiveSkill::new` | the skill of the API, with its name. Served as `CharacterStats.passiveSkills`, one list per weapon set |

A line of `skilldesc.txt` names its value by a symbol of `skillcalc.txt`, such as `macr`. `skill_formulas` does not evaluate these symbols. So the value comes from the statistic of `skills.txt`, and the description only gives the text.

**Critical strike and pierce.** Rules: [Critical strike and pierce](../functional/calculation-engine.md#critical-strike-and-pierce).

| Function or type | What it does |
|---|---|
| `passive_chances::character_passive_chances(kind, character, weapon_set, choice, language, advanced)` | the chances, as a list of `PassiveChance { kind, value, text, rolls, weapon }`. It takes the advanced lines of the items and gives back those that no chance counts |
| `Hits` | the hits with one of two weapons, or all the hits of the character: the Deadly Strike and the pierce of the items that count for them |
| `passive_chances::lines_of` | the lines of a kind: one per `Hits`, or a single one when both have the same value by the same skills |
| `passive_chances::chance` | a chance from its rolls: the whole value, the part of each roll and the text |
| `passive_chances::capped` | the chance of a roll: the sum of its sources, at most 100, closed by a line `Source::Cap` |
| `Roll` | a roll: its `chance`, its `value` in the whole chance and its `detail` |
| `d2r-app` `PassiveChance::new` | the chance of the API, its sources named. Served as `CharacterStats.passiveChances`, one list per weapon set |

- `character_passive_chances` reads the two weapons with `damage::character_weapons`, the right hand first. It keeps the skills of each weapon by their `passiveitype`.
- The items of the right hand come from the lines `advanced`. Those of the left hand come from `character_hit_totals`, without the right weapon.
- `weapon` is the index of the item. It is `None` without two weapons, and on a single line for both. `PassiveChance::new` makes a `ChanceWeapon { name, itemId }` of it.
- Only a `CriticalStrike` or a `Pierce` of the right hand takes the line of the items away. A `ThrownCriticalStrike` does not.
- The computation only uses integers. `chance` keeps the product of the failed chances and the matching power of 100.
- The part of the items is the `detail` of their `AdvancedLine`. So the statistic per level counts, with the same parts as in the advanced statistics.
- `advanced_lines` does not know the chances. The mercenary and the values with the skills use this function too.
- No passive skill and no aura gives `item_deadlystrike` or `item_pierce`. So the advanced lines of `WithSkills` never hold them.
- `LINES` does not name the four statistics of the chances. So no line of a skill repeats a chance. It does not name `velocitypercent` (speed of movement) either. `advanced::speed_lines` shows the speed of Increased Speed.

What `WithSkills` holds when no skill changes a value:

| Field | Without a change |
|---|---|
| `life`, `mana`, `stamina`, `defense`, `attack_rating`, `damage` | the field is `None`. With two weapons, `damage` is always `None` |
| `resistances`, `max_resistances` | the field is never `None`. Each of its four elements is `None` without a change |
| `advanced` | the line is not in the list |

When an element of the resistances is without a change:

- `max_resistances`: no skill raises the maximum.
- `resistances`: the detail is the same with and without the skills, in the three difficulties.

A skill that raises only a maximum can therefore change a resistance.

What the percent of a maximum applies to:

| Value | Percent | Applies to |
|---|---|---|
| `MaximumPercent::Whole` | the percents of Increased Stamina and of Vigor, added up | the base value and the flat bonus of the items, without the part from the vitality of the items |
| `MaximumPercent::BaseAndPoints` | the percent of the life, the percent of the mana | the base value and the flat bonus of the items, without the bonus per character level, the life from the vitality of the items nor the mana from their energy |

`StatTotals::without_per_level` leaves out the bonus per character level.

The character and its mercenary share this computation (`Base::with` and `Base::breakdown`).

These tests pin the percent of the life and of the mana:

| Test | What it checks |
|---|---|
| `the_percent_of_the_life_counts_the_points_of_the_items` | the life of Eikrud |
| `a_mercenary_has_the_values_of_its_type_and_level_then_those_of_its_items` | the life of a mercenary |
| `the_percent_of_the_mana_counts_the_points_of_the_items` | the mana of Picsou |
| `statistics_of_the_reference_warlock` | the mana of Eikar |

Eikrud is not a reference save. The test builds him in memory.

- The code computes the values again, with the skills among the sources. It uses the functions of the values with the items:
  - `Base::breakdown` for the stamina and the resistances;
  - `character_defense` or `mercenary_defense` for the defense, before `raised_defense` adds the skills;
  - `character_rating` or `mercenary_rating` for the attack rating;
  - `weapon_damage` or `mercenary_damage_with` for the damage. The code keeps the result only when it differs from the damage without the skills;
  - `advanced_lines` for the advanced statistics.
- `raised_defense` adds one line per skill to the lines of `character_defense`, or of `mercenary_defense`. This new line is the percent of the skill, applied to the sum of the lines of the defense. The percents add up. The new lines share the points of the sum.
- A statistic that the sheet does not read changes nothing. No list names the skills left out.
- `passive_bonuses` and `weapon_mastery` leave out a statistic whose formula has no value.
- For a new value that a skill can change, add a field to `WithSkills`. For a new kind of skill, give one more source to `Bonuses::and_skills`.

| Test | File | What it checks |
|---|---|---|
| `the_passive_skills_of_the_classes_that_count_are_these` | `passives.rs` | the exact list of the passive skills that ask for no weapon, with their statistics, in both kinds of game |
| `only_the_invested_points_of_warmth_count` | `passives.rs` | Warmth with 1 and 5 points that the items raise, then without a point |
| `only_the_invested_points_of_warmth_count_in_the_regeneration_of_mana`, `warmth_and_the_masteries_change_the_advanced_lines_of_the_reference_sorceress` | `with_skills.rs` | the captures of Azula, in memory, and of Ilda |
| `the_skills_listed_are_these_in_both_kinds_of_game` | `passive_lines.rs` | the exact list of the passive skills with a line, in both kinds of game |
| the tests of `passive_lines_reference_saves.rs` | `d2r-core/tests/` | the lines of Valhara, Picsou and Anjali with each weapon set |
| `the_skills_that_give_a_chance_are_these_in_both_kinds_of_game` | `passive_chances.rs` | the exact list of the skills that give a chance of critical strike or of pierce, in both kinds of game |
| the tests of `passive_chances_reference_saves.rs` | `d2r-core/tests/` | the chances of Valhara, Lydia, Picsou, Anjali and Qarom. The parts add up on every reference save |
| the tests of the reference characters | `with_skills.rs` | the examples of the rule: Lydia, Valhara, Ilda and Picsou |

### Auras that act on a character

Rules: [Auras that act on a character](../functional/calculation-engine.md#auras-that-act-on-a-character). The code is the module `statistics::auras` of `d2r-core`. `with_skills` and `two_weapons` call it with an `AuraChoice`. The function `wearers` of `d2r-app` `character_scan` gives them the choice of the request. The aura of the character itself is that of its right button. Without a choice, the other auras are those of the default choice.

| Rule | Function or type | What it does |
|---|---|---|
| Where the auras come from | `available_auras(kind, character, weapon_set, choice)` | the `AvailableAura` of the four origins, in the order of `AuraOrigin` |
| Where the auras come from | `AuraOrigin` | `Own`, `Item`, `Mercenary` or `MercenaryItem` |
| Where the auras come from | `AvailableAura` | `skill_id`, `origin`, `level` and `totals`, the statistics it gives |
| Where the auras come from | `skills::mercenary_skill` | the skill of the mercenary and its level, from `mercenary_variant_skill_level` |
| Auras that act on the mercenary | `available_mercenary_auras(kind, character, weapon_set, choice)` | the `AvailableAura` that act on the mercenary. The auras it bears come first |
| Auras that act on the mercenary | `with_skills::mercenary_with_skills(kind, character, weapon_set, choice, language)` | a `WithSkills`: the values of the mercenary that the auras and its passive skill change |
| Auras that act on the mercenary | `two_weapons::mercenary_two_weapons(kind, character, weapon_set, choice)` | the values of each sword. `HeldWeapon.with_skills` holds the values with the auras |
| Auras that act on the mercenary | `AuraOrigin::bearer` | who bears an aura: the character or its mercenary |
| Auras that help | `helps_allies`, `ALLIES` | tests the bit of `SkillEffects.aura_filter` |
| What an aura gives | `totals_of` | the statistics for the bearer or for an ally |
| What an aura gives | `character_level` | the level of another skill of the character, 0 without a point |
| Statistics that count | `SHEET_STATS` | the names of the statistics kept |
| Several auras | `AuraChoice` | the auras switched on |
| Several auras | `AuraChoice`, field `own` | the aura of the character itself, with the weapon set I then with the weapon set II. Each weapon set has at most one |
| Several auras | `AuraChoice`, field `others` | the other auras, a set of pairs of origin and skill |
| Auras counted by default | `AuraChoice::by_default(available)` | the default choice of the auras of the items and of the mercenary. `own` holds no aura. `auras_dto::aura_choice` then puts the aura of the buttons in `own`. `others` holds the auras of `available` whose origin is not `Own` |
| Auras counted by default | `AuraChoice::default()` | the empty choice |
| Several auras | `active_auras(available, choice, weapon_set)` | the auras switched on with a weapon set, each skill once, at its highest level |
| How an active aura changes a value | `aura_bonuses(available, choice, weapon_set)` | the active auras, each one a `Source::Aura` with its `StatTotals` |
| How an active aura changes a value | `Source::Aura` | the source of a line: the identifier of the skill, its level and its `AuraOrigin` |
| What an aura gives when it is not active | `permanent_bonuses(tables, skills, levels, active)` | the statistics of Blessed Aim and of the resistance auras, each one as a `Source::PassiveAura`. An aura of `active` gives nothing here |
| What an aura gives when it is not active | `Source::PassiveAura` | the source of a line: the identifier of the skill, its level with the items and the points invested |

Where the values take the auras:

| Value | Code |
|---|---|
| attack rating | `attack::character_rating` or `attack::mercenary_rating`, through `Bonuses::and_skills` |
| physical damage, elemental damage | `damage::weapon_damage` or `damage::mercenary_weapon_damage`, then `physical` and `elemental` |
| defense | `with_skills::raised_defense`, from the lines of `character_defense` or of `mercenary_defense` |
| resistances, maximum resistances | `Base::breakdown`, through `Bonuses::and_skills` |
| maximum stamina | `Maximum`: `MaximumPercent::Whole` holds the names of its two statistics |
| advanced statistics | `advanced_lines`, through `Bonuses::and_skills` |

- `AvailableAura.level` is a `SkillLevel`. Its `detail` names the items that give the level. For `Own` and `Item`, they are items of the character. For the two other origins, they are items of the mercenary.
- The argument `weapon_set` of `available_mercenary_auras` is that of the character. It changes the auras of the character.
- `mercenary_with_skills` returns `None` in two cases:
  - neither the auras nor the passive skill change a value;
  - there is no mercenary of known type and experience.
- With two swords, the `damage` of `mercenary_with_skills` is `None`.
- `NOT_FOR_A_MERCENARY` holds `staminarecoverybonus` (stamina recovery) and `manarecoverybonus` (mana regeneration). `mercenary_with_skills` leaves out the lines of these two advanced statistics.
- At the same level, `active_auras` keeps the first aura of the list. The list starts with the auras that the wearer bears. So these auras win.
- `available_auras` and `available_mercenary_auras` both call `auras_at` with the levels of `levels_with` and `mercenary_skills_with`. `SkillBonuses` calls it with the same levels. So a list and the detail of a value show the same level when Battle Command is active. An `AuraOrigin` has the same meaning in the two functions. `Own` is always the character. So the same `AuraChoice` works for both.
- `available_auras` and `available_mercenary_auras` may return different auras. Only `available_mercenary_auras` returns the Holy Freeze of a mercenary. An `AuraOption` reaches the character when `available_auras` returns its aura. It reaches the mercenary when `available_mercenary_auras` returns its aura.
- `available_mercenary_auras` leaves out an aura whose statistics are all in `NOT_FOR_A_MERCENARY` of `with_skills`, such as Meditation. Without a known mercenary, it returns no aura. The test `an_aura_is_available_to_a_wearer_when_it_changes_a_value_of_its_sheet` compares both functions with the values of the sheets, for every aura of the game.
- An aura without a statistic to keep is not returned. So `totals` is never empty.
- `passives::passive_bonuses` reads only the skills with `passive` at 1. Blessed Aim, Resist Fire, Resist Cold and Resist Lightning have an empty `passive`. `permanent_bonuses` reads them instead.
- Three skills have both `aura` and `passive` at 1: Blade Mastery, Axe Mastery and Mace Mastery (127, 128, 129). `passives` counts them as masteries. Their `passivestate` is filled and their `aurafilter` is empty. So `totals_of` returns nothing for them, and `available_auras` leaves them out.
- `permanent_bonuses` reads the skills with `aura` at 1 and a filled `passivestate`. It also reads Blade Mastery, Axe Mastery and Mace Mastery. `SHEET_STATS` holds none of their statistics, so they give nothing here. The formulas of the four auras read the points only (`blvl`). So an aura without a point gives nothing. Its result has the form that `Bonuses::and_skills` takes.
- `SHEET_STATS` of `auras` holds `item_maxhp_percent`. No origin gives Oak Sage, the only aura with this statistic. So no aura changes the life. `WithSkills.life` only holds what the [skills with a duration](#skills-with-a-duration) change.
- `d2r-app` `SourceNames::name` names a `Source::Aura` like a `Source::Skill`. It adds the origin. `auras_dto::origin_text` writes it.
- `SourceNames::name` also names a `Source::PassiveAura` like a `Source::Skill`. It adds the points invested. `SourceLine` serves them as `passiveAuraPoints`. This field tells a client that the line is the bonus of an aura that is not active.
- `DamageSourceLine` does not have this field `passiveAuraPoints`. `character_with_skills` and `character_two_weapons` also give the result of `permanent_bonuses` to the computation of the damages. This result holds no statistic of a damage. So it adds no line to the damages.
- `character_with_skills` and `character_two_weapons` add the result of `permanent_bonuses` to the passive skills. The mercenary has none.
- Among the skills, only the auras change a maximum resistance. They change it active or not.
- `changed_values` compares the parts of each resistance with its parts without the skills. A maximum can hold a resistance back. A skill that raises this maximum then changes the resistance too. When the skill raises only the maximum, the detail of the resistance has no line of this skill.
- `wearers` keeps the lists of `available_auras` and `available_mercenary_auras` for the two weapon sets in an `AvailableAuras`. `auras_dto::aura_choice` builds the `AuraChoice` from all these lists. `AuraOption::all` makes `CharacterDetail.auras` from the same lists. It leaves out the origin `Own`.
- `Snapshot.read_characters` keeps each character as read. So a new computation for another choice does not read the save again. A character whose save could not be read is not there.
- `read_queries::character` takes a `SheetChoice`. For the default one, it gives the statistics of the snapshot. For another one, it calls `character_scan::statistics_with`. This function gives the statistics, and the auras with their levels.
- `auras_dto::aura_choice(available, keys, own, timed)` makes the `AuraChoice`:
  - `keys` is the text of the parameter `auras`. The function keeps the auras whose key is in the text.
  - The function ignores an unknown key. `own:<skill>` is one of them.
  - Without a text, the function keeps the default choice.
  - `own` is the aura of the buttons, `HeldSkills::own_aura`, for each weapon set.
  - `timed` holds the [skills with a duration](#skills-with-a-duration) that the user chose.
- `character_scan::statistics_with` computes the statistics for this choice. It describes the items of the character again. The names of the sources need these items. The scan and this function share `described_items`, `with_names` and `wearers`.
- With two weapons, `WithSkills.attack_rating` holds the passive skills and the auras. It does not hold the masteries of the weapons. The rating of each weapon is in `HeldWeaponWithSkills`.

| Test | What it checks |
|---|---|
| `the_auras_that_help_the_allies_are_these` | the exact list of the auras that help, in both kinds of game, and that `srvdofunc` gives the same list |
| `the_statistics_of_the_auras_that_are_left_out_are_these` | the exact list of the statistics left out |
| `an_aura_that_items_give_as_a_skill_is_an_aura_of_the_character` | Concentration 3 without a point: for a Paladin by `item_singleskill`, for an Amazon by `item_nonclassskill` |
| `the_aura_or_the_passive_skill_of_a_mercenary_is_always_its_second_skill` | no other skill of `hireling.txt` is an aura or a passive skill. Iron Skin is the only passive skill |
| `iron_skin_of_a_barbarian_mercenary_raises_its_whole_defense` (`tests/auras_on_the_sheet.rs`) | the defense of a Barbarian with Iron Skin, without an aura, then with Defiance |
| `iron_skin_raises_the_defense_of_a_mercenary_like_the_game` (`tests/auras_on_the_sheet.rs`) | the three defenses that the game shows for a Barbarian of level 91: without an item, with one armour, then with a helm too |
| `a_barbarian_mercenary_without_a_weapon_hits_like_in_the_game` (`tests/auras_on_the_sheet.rs`) | the damage that the game shows for the same Barbarian with bare hands |
| `each_sword_of_a_barbarian_mercenary_hits_like_in_the_game` (`tests/auras_on_the_sheet.rs`) | the two damages that the game shows for the same Barbarian with two swords |
| `the_poison_of_the_helm_of_a_barbarian_mercenary_counts_for_its_two_swords` (`tests/auras_on_the_sheet.rs`) | the damages and the defense that the game shows for the same Barbarian with Wormskull |
| `a_bonus_to_all_skills_raises_the_iron_skin_of_a_mercenary` (`tests/auras_on_the_sheet.rs`) | the defense of the same Barbarian with +1, then +2 to all skills, and its other values with a Harlequin Crest |
| `the_points_of_the_character_do_not_count_for_an_aura_of_its_mercenary` | the points of the character in a skill are not those of its mercenary |
| the tests of the reference characters | the examples of the rule: Baltazar, Qarom, Clood, Valhara, Ilda, Lydia and Picsou. No aura helps Picsou |
| `some_auras_give_a_statistic_all_the_time_by_the_points_of_the_character` | `permanent_bonuses` for Baltazar, Qarom and Clood |
| `the_passive_bonus_of_an_aura_is_written_like_a_skill_with_the_points_invested` (`statistics_dto.rs`) | the line of the API for a level that differs from the points |
| `holy_fire_adds_the_damage_of_its_tooltip` (`tests/auras_on_the_sheet.rs`) | the fire damage of Holy Fire 29 for Qarom, as read in the game |
| `the_auras_give_what_the_tooltips_of_the_game_show` | the active part and the other part of Blessed Aim, Resist Fire, Resist Cold, Resist Lightning and Salvation, as read in the game |
| `blessed_aim_raises_the_attack_rating_by_its_points_when_it_is_not_active` (`tests/auras_on_the_sheet.rs`) | 1050 for Baltazar without Blessed Aim |
| `a_resistance_aura_raises_the_maximum_by_half_its_points_when_it_is_not_active` (`tests/auras_on_the_sheet.rs`) | the maximums of Qarom, with and without the active aura, and those of Clood without it |
| `an_active_resistance_aura_replaces_what_it_gives_when_it_is_not_active` (`tests/auras_on_the_sheet.rs`) | the fire resistance of Clood with Resist Fire active and two more charms: 81 in Nightmare and 72 in Hell, as in the game |
| `a_higher_maximum_raises_a_resistance_that_the_maximum_held_back` (`tests/auras_on_the_sheet.rs`) | the fire resistance of Qarom in Normal |
| `each_weapon_set_has_its_own_aura_of_the_character_and_the_same_other_auras` | the field `own` of `AuraChoice` with each weapon set |
| `by_default_every_aura_is_active_but_those_of_the_character_itself` | `AuraChoice::by_default` |
| `by_default_every_aura_counts_in_the_values_with_the_skills` (`character_scan.rs`) | the options and the values of Valhara and of her mercenary with the default choice |
| `an_option_is_written_once_with_its_level_for_each_weapon_set_and_its_items` (`auras_dto.rs`) | the options of the API |
| `each_item_that_gives_an_aura_is_a_source_of_its_own` (`auras_dto.rs`) | two items of the same name, the own set bonuses of an item, the bonuses of a whole set |
| `the_auras_to_switch_on_are_not_those_of_the_character_itself` (`character_scan.rs`) | the options of Qarom, without his own auras |
| `a_choice_holds_the_auras_that_its_keys_name_and_the_own_one_of_each_weapon_set` (`auras_dto.rs`) | the choice read from the keys, and the keys ignored |
| `the_values_with_the_skills_count_the_auras_chosen` (`read_queries.rs`) | the values of Valhara, of her mercenary and of Baltazar for several choices. The keys of the default choice give the default values |
| `the_buttons_hold_the_skills_chosen_with_their_values` (`read_queries.rs`) | the skills asked for by Qarom and Baltazar, Holy Shield, the aura of the right button in the values, and the skills ignored |
| `dragon_tail_holds_its_kick_and_its_fire_apart` (`read_queries.rs`) | the kick of Anjali: one hit, with a physical line, a fire line, a cold line and a lightning line |
| the tests of `skill_buttons_dto.rs` | the JSON of each kind of values, the usable skills, the shapes and Holy Shield |
| the tests of `tests/auras_on_the_sheet.rs` | the values that the auras change on the reference characters and on their mercenaries. With an empty choice, only the passive skills, the masteries and the bonuses of the auras that are not active change a value |

The tooltip of an aura can show a half point, such as 3.5. The sheet of the game rounds it down. The code does the same. The test `the_auras_give_what_the_tooltips_of_the_game_show` covers this case.

### Skills with a duration

Rules: [Skills with a duration](../functional/calculation-engine.md#skills-with-a-duration). The code is the module `statistics::timed_skills` of `d2r-core`. The chosen skills are the field `timed` of `AuraChoice`. It holds the `TimedSkillId` of each line chosen. A chosen skill can have no effect, for example when it excludes another one. The function `active` gives those that count. The field is empty by default. The parameter `timedSkills` of the request fills it. The items of the mercenary cast skills too. The field `mercenary_timed` holds the ones chosen.

| Rule | Function or type | What it does |
|---|---|---|
| Which skills can be active | `TIMED_SKILLS` | the names of the skills with a value on the sheet |
| Which skills can be active | `available_timed_skills(kind, character, choice)` | two lists of `TimedSkill`, for the weapon set I shown, then for the set II. A `TimedSkill` holds `skill_id`, `level`, `weapon_set`, `item`, `reaches_the_mercenary`, `excludes`, `group`, `asks_for` and `active` |
| Which skills can be active | `TimedSkillOption` of `timed_skills_dto` (`d2r-app`), field `timedSkills` of `CharacterStats` | the same for the API, with the name, the icon and `chosen` |
| Which skills can be active | `holds_what_it_asks_for` | whether the character holds the shield or the weapon that the skill asks for. The weapon set shown counts. `passive_lines::has_both_weapons` checks the two weapons of Frenzy |
| Skills that the items cast or hold in charges | `CharacterSkills.casts` of `statistics::skills` | an `ItemCast` per statistic of an item that counts: `skill_id`, `level`, `trigger`, `chance` and `source`. An item without a charge left gives none. `item_casts` reads them in the statistics that already give the levels of the skills |
| Skills that the items cast or hold in charges | `CastTrigger::of_stat` | the statistics that count, and what casts the skill |
| Skills that the items cast or hold in charges | `TimedSkillId`, `TimedSkill::id` | the name of a line: `skill_id` and `of_an_item`. It is written `60` or `60i` |
| Skills that the items cast or hold in charges | `of_the_character`, `of_the_items` | the line of the character and the line of the items for a skill |
| Skills that the items cast or hold in charges | `TimedSkillItem` of `timed_skills_dto` | the item for the API |
| Choice of the active skills | `SheetChoice::timed_skills_of`, `SheetChoice.timed_skills`, from the parameter `timedSkills` | reads each `TimedSkillId` of the text. It ignores a text that has another form. `aura_choice` puts them in `AuraChoice.timed` |
| Weapon set that gives the level | `of_both_sets`, `given_skills` | the levels with each weapon set, then the lines at their highest level, in the order of the list. `TimedSkill.weapon_set` is the set that gives this level. When both sets give the same level, it is the set shown |
| Weapon set that gives the level | `TimedCaster::totals` | reads the levels of the other skills in this set. `TimedCaster.percent` gives the percents of a damage, with the set shown |
| What each skill gives | `SHEET_STATS` | the statistics that the sheet has a value for |
| What each skill gives | `TimedCaster::bonuses` | what each active skill gives to the character. Each skill has its own `Source::Skill` |
| What each skill gives | `own_statistics` | the `aurastat…` of the skill. The `passivestat…` replace them when the state goes to the enemies, or when there is no `aurastat…` (Blaze). `SkillEffects.aura_target_state` holds `auratargetstate` |
| What each skill gives | `spell_damage::param_of` | the parameters of another skill or of a missile, for a formula such as `skill('Shape Shifting'.ln34)`. `evaluate_with_params` reads them |
| Charges | `CHARGED`, `HIGHEST_CHARGE` | the two skills with charges, and the formula of the highest number |
| Exclusions | `States::game(kind).group(state)` | the group of a state in `states.txt`. `TimedSkill.group` holds it. The API serves it as `group` of `TimedSkillOption` |
| Exclusions | `active` | the skills of the choice that count. Among those that exclude each other, the first one counts. A skill that asks for a shape does not count without it |
| Battle Command | `levels_with`, `mercenary_skills_with` | the levels of the skills of the character, and those of its mercenary. An active Battle Command raises them |
| Reaching the mercenary | `TimedCaster::bonuses_of_the_mercenary` | what the active skills give to the mercenary. They are the skills of the character that reach it and the skills that its items cast. A skill that comes from both counts once, at its highest level |
| Skills that the items of the mercenary cast | `skills::mercenary_item_casts` | the `ItemCast`s of the items that the mercenary can use, without the charges |
| Skills that the items of the mercenary cast | `available_mercenary_timed_skills(kind, character, choice)` | their list of `TimedSkill`. `listed` and `active` make it, as for the character. They do not look at the hands |
| Skills that the items of the mercenary cast | `casts_of_the_mercenary` | the levels that the formulas read. They hold these casts alone. So no point of the character counts in a formula |
| Skills that the items of the mercenary cast | `SheetChoice.mercenary_timed_skills`, from the parameter `mercenaryTimedSkills`, and the field `mercenaryTimedSkills` of `CharacterStats` | the choice and the list for the API |
| How a value changes | `SkillBonuses` | adds the active skills after the auras. `with_skills`, `two_weapons` and `selected_skill` read it |
| Life and mana | `Maximum::percent_line` | the percent of one source. Each skill has its own line. The items share the line `Source::Percent` |
| Defense of Berserk | `raised_defense` of `with_skills` | applies `armor_override_percent` last |
| Poison of Venom | `poison` of `statistics/damage.rs` | adds the poison of the skill. Every poison then takes the length of this one |
| Length of a poison | `Damage.frames`, `Damage::seconds`, `Damage::tenths` | the exact length, its whole seconds, and its tenths of a second under one second. `DamageLine` serves them as `seconds` and `tenths` |
| Speeds of the skills | `advanced::speed_lines`, `SPEEDS` | the two lines of the speeds. They count the passive skills, the active auras and the active skills. `character_with_skills` and `mercenary_with_skills` add them to `WithSkills.advanced` |
| Selected skill | `SkillBonuses::keep_for_the_shape`, `shapes::shape_bonuses` | the active shape counts once, at its own level. The skills of the other shape do not count |
| Selected skill | `holy_shield_damage` of `shield_and_boots` | an active Holy Shield counts for Smite at its own level |

- `WithSkills.life` and `WithSkills.mana` hold the maximums that the active skills change. `StatsWithSkills` serves them as `life` and `mana`.
- `available_timed_skills` counts an active Battle Command in the levels. The sources of the values hold the same levels.
- `holds_what_it_asks_for` reads the items only for a skill that asks for one. The scan of every save calls it.
- `shapes::active_shape_of` gives the active shape, when the selected skill asks for it. `HeldSkills::with_values` uses it for `SkillButton.shape`.
- `Source::Skill` holds neither the weapon set nor the item. A reader finds them in the active `TimedSkill` of the same `skill_id`. For the mercenary, this skill is in the list of the character (`timedSkills`) or in the list of its items (`mercenaryTimedSkills`).
- `character_with_skills` calculates the levels of the other weapon set only when `AuraChoice.timed` is not empty.
- `counted_level` and `counted_level_of_the_mercenary` give the level at which a skill counts. An active Battle Command raises this level. The fields `level` of `SkillButton`, `MercenaryAttack` and `MercenaryAuraSkill` hold it.
- These lists do not count Battle Command: the skill trees (`skills::character_skills`), the skills to choose for a button (`usable_skills`) and the skills of the mercenary (`mercenary_skills`).

| Test | Where | What it checks |
|---|---|---|
| `the_skills_of_a_state_that_do_not_count_are_these` | `timed_skills.rs` | the exact list of the class skills that put a state but are left out, in both kinds of game |
| `every_skill_of_the_list_changes_a_value` | `timed_skills.rs` | each skill of the list gives a part of a value, in both kinds of game |
| `each_skill_gives_its_statistics_at_level_1_and_at_level_20` | `timed_skills.rs` | the exact statistics of each skill of the list, in both kinds of game |
| `the_list_tells_which_skills_count_at_their_levels`, `a_chosen_skill_without_its_shape_or_excluded_does_not_count` | `timed_skills.rs` | the levels and the field `active` of the list |
| the other tests of `timed_skills.rs` | `src/statistics/timed_skills.rs` | the weapon set that gives the level, the speeds, the exclusions, the shapes, the skills of the items, the items in hand, the charges, Enchant, Venom, the hexes, the selected skills, Battle Command |
| `the_items_give_the_skills_that_they_cast_or_hold_in_charges` | `skills.rs` | the statistics that count, the charges left and the fixed level |
| `the_skills_that_the_items_cast_are_offered_and_count` | `read_queries.rs` (`d2r-app`) | the lines of the items of a reference save, and the value of one of them |
| `the_values_with_the_skills_count_the_skills_with_a_duration_chosen` | `read_queries.rs` (`d2r-app`) | the choice of a request changes the values of the character and of its mercenary |
| the tests of `timed_skills_on_the_sheet.rs` | `d2r-core/tests/` | the examples on the reference saves, and a choice that changes nothing |
| the tests of `details_add_up.rs` | `d2r-core/tests/` | the details add up on every reference save, with each active skill, then with all of them |

## Collection

The catalogue is the module `collection_catalogue` of `d2r-core`. It is pure domain. `Catalogue::game` builds it once per kind of game, from the embedded tables and lists.

| Type or function | What it does |
|---|---|
| `Catalogue::build(&CatalogueTables)` | builds the catalogue from the uniques and sets, the codec tables, the runewords and the strings |
| `Catalogue::game(GameKind)` | the catalogue of a kind of game, built on first use. It holds everything the tables count. `Warlock` leaves out the list of the Expansion, and `Expansion` the list of Reign of the Warlock |
| `Catalogue::without(&KindOnlyList)` | a copy of the catalogue without the entries of the list |
| `Catalogue::entries()` | every entry: uniques, set items, runes, runewords |
| `Catalogue::entry(key)` | the entry of a key, none if the catalogue has none |
| `Catalogue::key_of(&DescribedItem, Language)` | the key of the entry of a described item, none for an item the catalogue does not hold |
| `Catalogue::key_of_saved(&Item, &UniquesAndSets, &Runewords)` | the same key for an item as a save holds it (`d2r_save::item::Item`), without describing it. Used for the modes the scan does not show |
| `CatalogueEntry` | `key`, `name_key` (key of the name in the strings), `name` (`Localized`, the name in every language), `code` (the base, for the picture; none for a runeword), `kind` |
| `EntryKind` | the category with its identifiers and sub-group: `Unique { id, family, item_type }`, `SetItem { id, set_key, set_name }`, `Rune`, `Runeword { name_id, runes }` (`runes`: the codes of its runes, `r01` to `r33`, in the order they go into the item) |
| `KindOnlyList::parse(text, &Catalogue)` | reads a list of what only exists in one kind of game. It checks each line against the catalogue given, and gives a `ListError` otherwise |
| `KindOnlyList::contains(key)` | whether the list names a key |
| `UniqueFamily` | `Weapons`, `Armour`, `JewelleryAndCharms` |
| `Localized::text(Language)` | a name in a language, without gender tags nor colour codes (`text_format::plain`) |

### What the collection counts

| Category | Read by | What it reads |
|---|---|---|
| uniques | `UniquesAndSets::uniques()` | `UniqueDef`, by `*ID`, with `chronicle_disabled` (`disableChronicle`) |
| set items | `UniquesAndSets::set_items()` | `SetItemDef`, by `*ID`, with `chronicle_disabled` |
| runes | `CodecTables::items_of(Category::Rune)` | the base items of the category, by code |
| runewords | `Runewords::all()` | `RunewordDef`, in the order of `runes.txt`, with `complete`, `name_id` (the string id of its name), `runes` (the non-empty columns `Rune1` to `Rune6`) and `properties` (`T1Code1` to `T1Code7`) |

### Rows left out of the collection

`collected_base` (`collection_catalogue.rs`) keeps a unique or a set item when all of these hold:

1. `CodecTables::item` knows its base;
2. that base is not a quest item (`ItemBase.quest_item`, below);
3. `chronicle_disabled` is not set, or the base is a charm (`ItemBase.charm`).

The runewords are filtered on `RunewordDef.complete`.

`parse_items` of `codec_tables.rs` reads `ItemBase.quest_item` from the column `quest` of `weapons.txt`, `armor.txt` and `misc.txt`. It is true when the column is not 0.

`ItemBase.quest_item` is not `ItemBase.misc_item`:

| Field | Quest items it covers |
|---|---|
| `misc_item` | only the 14 codes of `REAL_QUEST_ITEMS`, which it hides from the item lists. It hides none of the bases of a unique |
| `quest_item` | every row whose `quest` is not 0, such as the Horadric Staff (`hst`) or the Horadric Cube (`box`) |

Tests:

- `a_row_whose_base_is_a_quest_item_is_left_out` of `collection_catalogue/tests.rs`, on small tables;
- `the_catalogue_of_the_tables_leaves_out_the_quest_items_and_what_the_chronicle_leaves_out_but_the_twelve_charms` of the same file, on the game tables: the identifiers left out;
- `reads_every_column_of_an_item` of `codec_tables.rs` reads the column `quest`.

### Groups of the catalogue

| Category | Key | Identifiers |
|---|---|---|
| uniques | `unique:<*ID>` | `id`; `family` from `ItemBase.category` (`UniqueFamily::of`); `item_type` is `ItemBase.type_code` |
| set items | `set:<*ID>` | `id`; `set_key` is the column `set`; `set_name` from `UniquesAndSets::set_name_key` |
| runes | `rune:<code>` (`r01` … `r33`) | the code |
| runewords | `runeword:<English name, normalized>` (`search::normalize`: lower case, no accents), such as `runeword:spirit` | `name_id`, the identifier of its name in `item-runes.json`, what a save and the game's Chronicle hold |

The keys `unique:` and `set:` are those of the grouping of the search results (`group_key` of `d2r-app` `scan/item_search.rs`). The grouping key of a runeword is another one (see [Copies of a runeword](#copies-of-a-runeword)):

- it adds the category of the base;
- it uses the name in the item language.

So it never equals the catalogue key. A row of the results holds the catalogue key in another field, `ItemGroup.catalogue_key`.

### One catalogue per kind of game

The two lists are files of `backend/crates/d2r-core/donnees/collection/`, embedded with `include_str!`:

| File | Constant | Catalogue that leaves it out |
|---|---|---|
| `reign-of-the-warlock-only.txt` | `WARLOCK_ONLY_LIST` | `EXPANSION_CATALOGUE`, the one of `GameKind::Expansion` |
| `expansion-only.txt` | `EXPANSION_ONLY_LIST` | `WARLOCK_CATALOGUE`, the one of `GameKind::Warlock` |

Both catalogues come from `TABLES_CATALOGUE`. `Catalogue::build` makes this catalogue from the game tables of Reign of the Warlock (`::game(GameKind::Warlock)`). Only these tables have `disableChronicle`. `tables_catalogue_without` reads a list against the catalogue (`KindOnlyList::parse`) and gives `TABLES_CATALOGUE.without(&list)`.

The charm exception of `collected_base` applies to both catalogues. All these sunder charms have `disableChronicle` set, so only the lists tell them apart:

- the original ones: `unique:401` to `unique:406`;
- the renewed ones: `unique:427`, `unique:433` to `unique:437`.

The format of a list:

| Line | Meaning |
|---|---|
| empty, or starting with `#` | ignored |
| `<key> <English name>` | an entry: its catalogue key, one space, then the English name of the entry (`Localized::text(Language::En)`) |

The English name guards against an identifier that moved to another row.

`KindOnlyList::parse` refuses a list at its first wrong line, numbered from 1:

| `ListError` | Line |
|---|---|
| `Malformed { line }` | no name after the key |
| `UnknownKey { line, key }` | a key the catalogue does not hold |
| `WrongName { line, key, expected }` | a name that is not the English name of the entry |
| `Duplicate { line, key }` | a key already listed |

The catalogue of each kind of game stops the application on a `ListError` of its list. A wrong embedded list cannot ship: the test `the_embedded_lists_are_valid` of `collection_catalogue/kind_only_list.rs` and the tests that build both catalogues fail first.

A key can leave the catalogue of a mode, such as `unique:401` in Reign of the Warlock:

| Case | What happens | Test |
|---|---|---|
| a find recorded under that key | kept in the file, counted nowhere | `a_find_the_catalogue_of_the_mode_no_longer_holds_stays_in_the_file_and_is_not_counted` of `collection/collection_service/scan_tests.rs` |
| a find of the Chronicle on that row | ignored, and counted in the `DEBUG` log line of the take-over | `a_find_of_the_chronicle_outside_the_catalogue_is_ignored_and_counted_in_the_logs` of `collection/collection_service/tests.rs`, whose Chronicle reports row 401 |

### An item and its entry

`Catalogue::key_of` looks, in this order, at `DescribedItem.unique_id`, `set_item_id`, then `runeword` and finally `code`:

| Item | Lookup |
|---|---|
| unique | the entry `unique:<unique_id>` |
| set item | the entry `set:<set_item_id>` |
| runeword | its `name`, normalized, among the names of the runewords in the language of the description. `DescribedItem` holds no runeword identifier |
| any other item | the entry `rune:<code>`, which only runes have |

Two searches use `key_of`. So both give the same key to an item:

- the item search, for `ItemGroup.catalogue_key` (`search_items` of `d2r-app` `scan/item_search.rs`);
- the search of the catalogue, to count the copies of an entry (`copies` of `d2r-app` `collection/catalogue_search.rs`).

`Catalogue::key_of_saved` gives the same key from the saved item, in the same order:

| Saved item (`Item`) | Lookup |
|---|---|
| `quality` `QualityData::Unique { row }`, a row `UniquesAndSets::unique` knows | the entry `unique:<row>`. The row of a unique is its identifier (`*ID`) |
| `quality` `QualityData::Set { row }`, a row `UniquesAndSets::set_item` knows | the entry `set:<row>` |
| `flags.is_runeword()` | the runeword `Runewords::runeword(runeword_id)`, then the entry whose `EntryKind::Runeword.name_id` is its `name_id`. None without `runeword_id`, or for an unknown one |
| any other item, a unique or set row the tables do not know included | the entry `rune:<code>` |

A unique or set row the tables do not know falls through to the last case. The describer gives no `unique_id` nor `set_item_id` for such an item either.

Tests:

| File | What it checks |
|---|---|
| `collection_catalogue/tests.rs` | small tables for each rule; the game tables for the counts of each kind of game, the rows left out, the entries each kind of game leaves out, the runes of a runeword and the unique names of the runewords; `key_of_saved` gives the key of `key_of` for each kind of item, in both kinds of game and every language |
| `d2r-core` `tests/collection_keys_reference_saves.rs` | every item of the reference saves (`backend/testdata/saves/`), socketed items included: `key_of_saved` gives the key of `key_of` on its description, in both kinds of game and every language, and the four categories occur |
| `collection_catalogue/kind_only_list.rs` | the format of a list and each `ListError`, and that both embedded lists are valid |

### One global collection per game mode

The module `collection` of `d2r-app` holds the collection of a game mode. It is pure and without I/O. The port `CollectionStore` (`collection::collection_store`) keeps the collection.

| Type or function | What it does |
|---|---|
| `LoadedCollection` | what the store gives for a `GameMode`: `NotStarted`, `Started(Collection)`, or `Unreadable { reason }` (kept, never overwritten silently) |
| `CollectionStore::load(mode)`, `save(mode, &Collection)` | reads the collection of a mode, and writes it in place of the one kept. A mode never touches another |
| `Collection::start(at)` | a started collection with nothing found, dated `at` |
| `Collection::started_at()` | its start date |
| `Collection::restore(started_at, finds, rune_counts)` | the collection a store kept (below) |
| `Collection::rune_counts()`, `keep_rune_counts(RuneCounts)` | the numbers of runes of the last recorded scan, none before the first one. `record_scan` replaces them (see [A rune made in the Horadric Cube is not a find](#a-rune-made-in-the-horadric-cube-is-not-a-find)) |

`Collection::restore` takes:

- the start date;
- the finds: a `BTreeMap` from the catalogue key to its `Find`;
- the numbers of runes of the last recorded scan: an `Option<RuneCounts>`, none when the store kept none.

`d2r-infra` `JsonCollectionStore` is the adapter of `CollectionStore`. It keeps one file per mode in the folder `collection/` of the data folder (format in [storage.md](storage.md#collections)).

| Case | `load` gives | What the file becomes |
|---|---|---|
| no file | `NotStarted` | nothing is created |
| a file read whole | `Started`, rebuilt through `Collection::restore` with the finds and the numbers of runes (`runeCounts`, none when the file has no such field) | untouched |
| a file that cannot be read | `Unreadable { reason }`, the reason preceded by the path, logged as a warning | untouched: neither rewritten nor deleted |

### A find

| Type or function | What it does |
|---|---|
| `Find` | `found_at` (a `Timestamp`), `origin`, `novelty` |
| `Collection::find(key)` | the find of a catalogue key (`unique:<id>`, `set:<id>`, `rune:<code>`, `runeword:<name>`), none when never found |
| `Collection::finds()` | every find with its key, sorted by key |

The finds are held in a private map, keyed by the catalogue key. Only `record` and `clear_novelties` change them.

### Origins of a find

| Origin | Built by | Date |
|---|---|---|
| `Origin::Chronicle { source }` | `Sighting::chronicle(key, source, minutes)` | `chronicle_date(minutes)` |
| `Origin::Scan` | `Sighting::scan(key, at)` | `at` |
| `Origin::FoundBefore` | `Sighting::found_before(key, at)` | `at`, the take-over |

- `source` is an `Option<NonZeroU16>`: the 16-bit identifier of the Chronicle (`ChronicleFind.source` of `d2r_save::chronicle`), kept as is. 0 becomes none.
- `chronicle_date(minutes)` turns the `u32` minutes of the Chronicle (`ChronicleFind.minutes`) into a `Timestamp`.
- A `Timestamp` counts milliseconds since 1970 UTC. It is the instant type of the clock and of the histories.
- Both values are UTC. The local time is only added when a date is shown (`Clock::local_date_time`).

### The Chronicle is the reference

`Collection::record(sighting, recording)` returns what it changed (`Recorded`):

| The find kept | Sighting | `Recorded` |
|---|---|---|
| none | any | `New` |
| `Scan` or `FoundBefore` | `Chronicle` | `Updated`: `found_at` and `origin` replaced, `novelty` kept |
| `Scan` or `FoundBefore` | `Scan` or `FoundBefore` | `Unchanged` |
| `Chronicle` | any | `Unchanged` |

### A find is never removed

`Collection` has no operation that removes a find.

### Novelties

| Operation | What it does |
|---|---|
| `record(…, Recording::AfterStart)` | a new find is a novelty |
| `record(…, Recording::TakeOver)` | a new find is not a novelty: the take-over records all its finds with it, those of the Chronicle and those dated the take-over |
| `Collection::novelties(&Catalogue)` | the number of novelties among the entries of the catalogue given: a find whose key `Catalogue::entry` does not know is not counted |
| `Collection::clear_novelties()` | no find is a novelty any more, whatever its key |

Tests:

- `collection/mode_collection.rs`: the rules above;
- `testing/collection_store.rs`: the fake `FakeCollectionStore`;
- `d2r-infra` `json_collection_store.rs`: the files, read back, unreadable, failed writes.

### The global collection starts by itself

The use case is `CollectionService` of `d2r-app` `collection/collection_service.rs`. No route starts a collection: `record_scan` does it, after each scan (see [Finds after a scan](#finds-after-a-scan)).

| Type or function | What it does |
|---|---|
| `CollectionService { store, dated, clock, known, dated_collections }` | the store of the collections (`CollectionStore`), the store of the dated collections (`DatedCollectionStore`), the clock that dates the start (`Clock`), the collections known in memory (`&Mutex<KnownCollections>`, below) and the [`datedCollections`](configuration.md#datedcollections) setting |
| `CollectionService::record_scan(&Snapshot)` | for each mode, starts its collection or records the finds of the scan in it |
| `CollectionService::take_over(&Seen)` | the global collection of a mode, started at `clock.now()` and filled by the take-over (below) |
| `Snapshot.game_modes` | the modes of all the saves the scan found, every folder included. A mode has saves when it is in this list |

Every service over the store shares the collections known in memory. Their lock makes a change read, change, then write a collection. Two changes never cross.

`record_seen` takes the lock, then:

| The collection in memory (`CollectionStore::load` the first time) | The mode has saves | Result | Written |
|---|---|---|---|
| `NotStarted` | yes | `take_over`, then `Started` in memory | yes. On failure, kept in memory and marked unsaved |
| `NotStarted` | no | nothing | no |
| `Started(_)` | yes or no | the finds of the scan recorded | when something changed |
| `Unreadable { reason }` | yes or no | nothing: never overwritten | no |

The log of the start: `INFO` `Global collection of <mode> started by take-over: <n> finds from the Chronicle, <n> found before` (category `collection`).

The API answers only one refusal of `CollectionService`: that of `mark_seen` (`collection/collection_error_reports.rs`, `ToErrorReport`):

| `CollectionError` | Code | Message (en / fr) |
|---|---|---|
| `Unwritable` | [`IO_ERROR`](api.md#io-error) (500) | `The collection could not be written.` / `La collection n'a pas pu être écrite.` |

The reason of a failed write stays in the logs.

### Taking over what exists

`take_over` fills the new collection with `Recording::TakeOver`. It reads what the scan saw of the mode (`Seen`, see [Finds after a scan](#finds-after-a-scan)) and the catalogue `Catalogue::game(mode.game_kind)`:

1. It reads each `StashChronicle` of `Seen.chronicles`:
   - `Err(ReadError)`: logged (`WARN`), skipped;
   - `Ok(Chronicle)`: each find recorded with `Sighting::chronicle(key, source, minutes)`.
2. It reads each key of `Seen.held` and records it with `Sighting::found_before(key, now)`. For the mode shown, the keys come from `Snapshot.items` with their socketed items at every depth (`with_socketed`, `DescribedItem.socketed`), by `Catalogue::key_of(item, Snapshot.languages.items)`. For a mode not shown, they come from `ModeEntries.held`.
3. When `Seen.every_save_read` is true, it keeps the number of each rune held (`keep_rune_counts`).

`chronicle_keys` gives the key of a find of the Chronicle:

| Find | Key |
|---|---|
| `Chronicle.set_items` | `set:<id>` |
| `Chronicle.uniques` | `unique:<id>` |
| `Chronicle.runewords` | the entry whose `EntryKind::Runeword.name_id` is the identifier |

A find without an entry is counted, and the count is logged (`DEBUG`).

Each count of the log adds one per `Recorded::New`. An entry seen twice, or already given by the Chronicle, counts once.

What the snapshot carries for it:

| Field | Filled by | Content |
|---|---|---|
| `Snapshot.chronicles` | `Walk::stash` of `scan/snapshot.rs` | one `StashChronicle { stash_id, chronicle }` per shared stash of the mode shown that has a Chronicle tab, in the order of `Snapshot.stashes` |
| `Snapshot.other_modes` | `scan_saves_and_characters` of `scan/snapshot.rs` | one `ModeEntries` per mode not shown (see [The modes not shown](#the-modes-not-shown)). Its take-over reads it too |
| `ScannedStash.chronicle` | `scan_stash` of `scan/stash_scan.rs` | the Chronicle tab (`TabKind::Chronicle`) of the stash: `Ok(StashTab.chronicle)`, `Err(StashTab.error)`, or none without a Chronicle tab. Its error is not that of the stash (`StashInfo.error`) |

The Chronicle comes from the tabs the parse cache keeps (`ReadFile<Vec<StashTab>>`). No file is read again.

`Snapshot.items` holds the listed items only. No hidden miscellaneous item is in the catalogue, so the setting [`showMiscItems`](configuration.md#showmiscitems) does not change the take-over.

Tests:

| File | What it checks |
|---|---|
| `collection/collection_service/tests.rs` | built snapshots for each rule of the take-over: Chronicle, socketed items, catalogue of the kind of game, logs, an unreadable collection, the lock |
| `collection/collection_service/tests.rs` | the reference saves (the figures are below the table) |
| `collection/collection_service/scan_tests.rs`, `other_mode_tests.rs` | the start at the first scan that finds saves of a mode, shown or not, without novelties and with the numbers of runes; no start for a mode without saves; a start that cannot be written, kept and written at the next scan |
| `collection/collection_error_reports.rs` | the code and the messages of each `CollectionError` |
| `scan/stash_scan.rs`, `scan/snapshot.rs` | the Chronicle of a stash, read or not, and the Chronicles of the mode shown in the snapshot |

What the reference saves give in `collection/collection_service/tests.rs`:

- Reign of the Warlock softcore gives 509 finds from the Chronicle: its 126 set items, 363 uniques and 20 runewords. They are all in the catalogue.
- It also gives 51 items found before: 33 runes, 8 runewords, 2 set items and 8 uniques.
- The finds are the same with [`showMiscItems`](configuration.md#showmiscitems).
- The other modes are taken over with no find, whether the mode is shown or not.

### Finds after a scan

The use case is `CollectionService::record_scan(&Snapshot)` of `d2r-app` `collection/collection_service.rs`. The facade runs it after each scan (see [architecture.md](architecture.md)).

`KnownCollections` keeps the collections in memory. Every service shares it through `CollectionService.known`:

| Type or field | What it holds |
|---|---|
| `CollectionService { store, dated, clock, known, dated_collections }` | the store of the collections (`CollectionStore`), the store of the dated collections (`DatedCollectionStore`), the clock that dates the start (`Clock`), the collections known in memory (`&Mutex<KnownCollections>`) and the [`datedCollections`](configuration.md#datedcollections) setting. Its lock makes the changes one at a time |
| `KnownCollections` | by `GameMode`: the collection (`LoadedCollection`) and whether its last write failed. The collection is first as `CollectionStore::load` gave it the first time it was asked, then as changed since. Also by `GameMode`, the dated collection as a `KnownDated`: the `LoadedDatedCollection`, whether its last write failed and whether its last keep as a trophy failed. `KnownDated` also tells whether the last scan could not resume it (`resume_postponed`, see [The pause of a dated collection](#the-pause-of-a-dated-collection)) |

- The store is read once per mode for the whole run of the application.
- `record_scan`, `novelties` and `mark_seen` work on the copy in memory and write each change.
- An unreadable collection stays unreadable until the application restarts. The adapter logs its `WARN` once per run.

`record_scan` records every mode, one after the other. It records each mode through `record_seen(mode, at, has_saves, seen)`. `at` is `Snapshot.scanned_at`. `has_saves` tells that `Snapshot.game_modes` holds the mode. The modes, in this order:

1. the mode shown, `Snapshot.game_mode`;
2. each mode not shown, `ModeEntries.game_mode` of `Snapshot.other_modes`, in the order of `GameMode::ALL`.

`record_seen` takes the lock, then:

| `KnownCollections` holds for the mode | What happens |
|---|---|
| `NotStarted`, the mode has saves | `take_over` (see [The global collection starts by itself](#the-global-collection-starts-by-itself)) |
| `NotStarted` without saves, or `Unreadable` | nothing. What the scan saw of the mode is not even gathered (`seen` is not called) |
| `Started(collection)` | `record_finds` with `Recording::AfterStart` (below) |

For a started collection, `record_finds`:

1. records each Chronicle of the mode, then each key held, with the same mapping as the take-over;
2. records the items with `Sighting::scan(key, at)`;
3. records the runes only when `recorded_runes` lets them (see [A rune made in the Horadric Cube is not a find](#a-rune-made-in-the-horadric-cube-is-not-a-find)).

What the scan saw of a mode is a `Seen`:

| Field | Mode shown: `Seen::shown(&Snapshot)` | Mode not shown: `Seen::not_shown(&ModeEntries)` |
|---|---|---|
| `mode` | `Snapshot.game_mode` | `ModeEntries.game_mode` |
| `held` | `held_entries(snapshot, catalogue)`: the keys of `Snapshot.items` with their socketed items, by `Catalogue::key_of` on their descriptions | `ModeEntries.held`: the keys of the saved items, by `Catalogue::key_of_saved` |
| `chronicles` | `Snapshot.chronicles` | `ModeEntries.chronicles` |
| `every_save_read` | `every_save_read(snapshot)` | `ModeEntries.every_save_read` |

`record_finds` is shared with `take_over`. It walks the keys of `Seen.held`. Its argument `held` turns a key into a `Sighting`, or into none, and `record_finds` records each `Sighting`. In the take-over, every key gives a `Sighting`. `record_finds` returns `RecordedFinds`:

| Field | Counts |
|---|---|
| `from_chronicle` | `Recorded::New` from the Chronicle |
| `updated` | `Recorded::Updated` from the Chronicle: a find of origin `Scan` or `FoundBefore` that took the date and source of the Chronicle |
| `from_items` | `Recorded::New` from the items |

The write:

| Case | `CollectionStore::save` | Then |
|---|---|---|
| a new or an updated find | yes | on failure, the collection marked unsaved |
| new numbers of runes kept (`keep_rune_counts`) | yes | the same |
| nothing new, the last write failed | yes | written again |
| nothing new, the same numbers of runes, nothing unsaved | no | |

The log of a failed write:

| Case | Level |
|---|---|
| the first failed write after a scan | `ERROR` |
| the next failed writes after a scan, while the collection stays unsaved | `DEBUG` (`still cannot be written`) |
| the failed write of a take-over | `ERROR`, then `DEBUG` at the next scans while it stays unsaved |
| a failure of `mark_seen` | always `ERROR`, as the user asked for it |
| an unreadable `StashChronicle` after a scan | `DEBUG` |
| an unreadable `StashChronicle` in the take-over | `WARN` |

- The next failures go to `DEBUG` because, with the live scan, a disk that keeps refusing would otherwise write an error every few seconds.
- The first successful write ends the streak: `unsaved` is false again. A successful `mark_seen` ends it too.

The date of a find of the scan is `Snapshot.scanned_at`, the end of the scan, not the clock, in every mode.

#### The modes not shown

The scan describes only the saves of the mode shown. For each other mode, `scan_saves_and_characters` of `scan/snapshot.rs` fills a `ModeEntries` of `scan/mode_entries.rs`:

- from the saves it has already read: the parse cache, so no file is read twice;
- without describing their items.

| Field of `ModeEntries` | Content |
|---|---|
| `game_mode` | the mode |
| `held` | each key of `Catalogue::game(game_kind)` a listed item holds, with how many of it |
| `chronicles` | one `StashChronicle` per shared stash of the mode with a Chronicle tab, as `scan_stash` gives it |
| `every_save_read` | what `every_save_read` gives for the mode shown, below |
| `identities` | the `ItemIdentities` of its items, for its dated collection (below) |

What `Walk::see` adds for each save whose mode is known and not shown:

| Save | `ModeEntries` function | What it adds |
|---|---|---|
| a character | `add_character(&Character, bytes, MiscItems)` | its items, and those of its mercenary, its corpse and its golem (`Character.items`, `merc_items`, `corpse_items`, `golem_items`), one each |
| a shared stash of the saves folder | `add_stash(stash_id, Option<(&[StashTab], bytes)>, MiscItems)` | the items of its normal tabs, the stacks of its materials tab and its Chronicle tab (below) |

`bytes` is the content of the save file. The content hash of an item of identifier 0 is read from it.

`add_character` sets `every_save_read` false when `Character.item_error` is set.

`add_stash` adds:

- the items of its normal tabs, one each;
- the stacks of its materials tab, by their quantity: `stack_size`, otherwise `quantity`, otherwise 1. An empty stack adds nothing;
- its Chronicle tab: `Ok`, or `Err` with the error of the tab. That error is not the error of the stash.

`add_stash` sets `every_save_read` false when the file could not be read, or when a normal or materials tab has an error.

- Each item adds its key (`Catalogue::key_of_saved` with the tables of the `ItemDescriber`). Then it adds the key of each item socketed in it, at every depth, one each (`with_socketed`).
- A hidden item is skipped, socketed items included, as `MiscItems::hides` hides it from `Snapshot.items`.
- An unknown tab adds nothing.
- A character whose save cannot be read has an unknown mode. It is scanned in the mode shown, and sets `every_save_read` false in every `ModeEntries`: it may be of any mode.
- When the saves folder is missing, each `ModeEntries` is empty with `every_save_read` false.

Tests:

| File | What it checks |
|---|---|
| `scan/mode_entries.rs` | built characters and stashes: the four lists of a character, socketed items, the catalogue of the mode, a hidden item, the stacks, an unknown tab, the errors of the saves and of the tabs, the Chronicle read, empty or with its error, the identities of the items |
| `scan/item_identities.rs` | built characters and stashes: the four lists of a character, socketed items at every depth, an item of identifier 0 known by its content, the compact items left out, the entries of the listed items only |
| `scan/snapshot.rs` | the reference saves of three modes: each mode not shown holds the keys and the Chronicles its own scan gives when shown; each mode, shown or not, holds the same identities, those of every listed or hidden item among them; a character of unknown mode, a shared stash that cannot be read, a missing saves folder |
| `collection/collection_service/other_mode_tests.rs` | a started collection of a mode not shown records its entries dated the scan and logs them; a mode not shown whose saves are seen is taken over, with its numbers of runes only when every save was read; a mode without saves gets no collection; the mode shown and two others each record their own; the Chronicle of a mode not shown comes first; its runes follow the Horadric Cube and wait for a scan that reads every save |
| `facade/tests/collection_commands.rs` | Lydia and the softcore shared stash, the Expansion hardcore shown: the collection of Reign of the Warlock softcore gets the same 509 finds from the Chronicle and 40 from the items as when it is shown |

#### Identities of the items

`ItemIdentities` of `scan/item_identities.rs` keeps the identities of the items of one mode, for its dated collection (TASK-86). The mode shown has its own in `Snapshot.identities`, filled by `Walk::scan`. Each other mode has its own in `ModeEntries.identities`, filled by `Walk::see`. `Snapshot::identities_of(mode)` gives those of any mode. It gives none for a mode the snapshot does not hold.

| Field | Content |
|---|---|
| `all` | the `ItemIdentity` of every complete item, socketed items included at every depth. Hidden and ignored items count. A compact item has no identity |
| `held` | one `SeenItem` per catalogue entry held by a complete item: its key (`Catalogue::key_of_saved`) and the identity of the item. A hidden or ignored item holds no entry, socketed items included |

- A character gives the items of `numbered_items::character_items`: its own, those of its mercenary, its corpses and its golem.
- A shared stash gives the items of `numbered_items::stash_items`: those of its normal tabs and of its materials tab.
- The move buffer holds references to items that stay in their saves. Its items are therefore already in `all`.
- A rune is compact. It enters the dated collection only through the numbers of runes.

### A rune made in the Horadric Cube is not a find

The cube recipe is `cube_upgrade(code) -> Option<(String, u32)>` of `d2r-core` `rune_upgrades.rs`. For a rune code `rNN`, it gives the code of the rank just below, and how many of it one rune takes:

| Rune | Runes of the rank below it takes |
|---|---|
| `r01` to `r21` | 3 |
| from `r22` | 2 |

It gives none for `r01` (El), and for a code that is not `r` followed by a number. The quantities are constants, deduced from the game: `cubemain.txt` is not embedded.

The numbers and the deduction are `RuneCounts` of `d2r-app` `collection/rune_counts.rs`:

| Type or function | What it does |
|---|---|
| `RuneCounts` | the number (`u64`) of each rune held, by code. A rune not held is not listed |
| `RuneCounts::restore(BTreeMap<String, u64>)`, `counts()` | built from the numbers a store or a count gives. `counts()` gives each code with its number, sorted by code |
| `RuneCounts::gains(&before) -> Vec<(String, RuneGain)>` | each rune more numerous than in `before`, by code: `RuneGain::PickedUp` when the number gained is more than `made_in_cube` can explain, `RuneGain::MadeInCube` otherwise |
| `made_in_cube(code, before, now)` | the most runes `code` the cube can have made (below). 0 for El |

`made_in_cube` computes:

1. the runes of the rank below held before;
2. plus those the cube made at that rank: a recursive call, for runes upgraded in a row;
3. minus the runes of the rank below held now (`saturating_sub`: a rank that rose gives 0);
4. divided by the number one upgrade takes.

What `CollectionService::record_scan` does with them, in `collection/collection_service.rs`:

1. `held_runes(&Seen.held)` counts the runes among the keys the recording walks: each catalogue key held, with its socketed items, and how many of it (below). A key `rune:<code>` counts for its code.
2. `Seen.every_save_read` says whether every save was read (below).
3. `recorded_runes(name, collection, held, every_save_read, catalogue, mode)` gives the codes of the runes recorded. `name` starts its log line: `Collection` or `Dated collection`. The runes recorded, by case:

| `Collection::rune_counts()` | `every_save_read` | Runes recorded |
|---|---|---|
| none | any | every rune held (none: `records` lets every key through) |
| some | false | none: the numbers kept wait for a scan that reads every save |
| some | true | the codes `RuneGain::PickedUp` of `held.gains(before)`. Each `RuneGain::MadeInCube` whose `rune:<code>` is not a find yet is logged at `INFO` |

4. `records(runes, key)`: a key `rune:<code>` is recorded only when `runes` is none or holds `code`. Any other key is always recorded.
5. When `every_save_read` holds and the numbers differ from those kept, `keep_rune_counts(held)` keeps them, and the collection is written (see the write table of [Finds after a scan](#finds-after-a-scan)).

How many of a key `held_runes` counts:

| Mode | Item | Count |
|---|---|---|
| shown | a stack of the materials tab (`StashRunes`, `StashGems` or `StashMaterials`) | its `quantity`, by `units` of `scan/stash_scan.rs` |
| shown | any other item | 1 |
| shown | a socketed item | 1 |
| not shown | the saved stacks | the same count (see [The modes not shown](#the-modes-not-shown)) |

What `Seen.every_save_read` is:

| Mode | `every_save_read` |
|---|---|
| shown | `every_save_read(snapshot)`: `Snapshot.root_exists`, and no `CharacterInfo.error` nor `StashInfo.error` (a save that cannot be read, or one of its items) |
| not shown | `ModeEntries.every_save_read` |

The view does not change. A rune taken as made in the cube has no find. So `collection_view` gives it `EntryState::Missing`, `find` null and `copies` `[]`, like any entry never found (see [States of an entry](#states-of-an-entry)).

Tests:

| File | What it checks |
|---|---|
| `d2r-core` `rune_upgrades.rs` | 3 runes up to Pul, 2 from Um, none for El and for what is not a rune code |
| `collection/rune_counts.rs` | a rune picked up, a rune made from the runes just below, more new runes than the lost ones can make, runes lost further below through each rank between, runes upgraded in a row, El, the runes that did not rise |
| `collection/collection_service/rune_tests.rs` | the first scan records every rune and keeps the numbers (a stack counts its quantity, a socketed rune one); 2 Ist into a Gul is not recorded and is logged; a Gul picked up is; 3 Ist lost and 2 Gul gained records the Gul; a rune made in the cube stays missing until one is picked up; a rune found and made again logs nothing; the runes taken from a stack; a character, a shared stash or the saves folder that cannot be read: no rune recorded, the numbers kept, and the next complete scan decides; without numbers, a scan that missed a save records every rune and keeps none |
| `d2r-infra` `json_collection_store.rs` | `runeCounts` written and read back, a file without it read without numbers and written back without it, a negative number refused |

### Novelties consulted

| Function | What it does |
|---|---|
| `CollectionService::novelties(GameMode) -> usize` | `Collection::novelties(Catalogue::game(game_kind))` of the collection in memory. 0 for `NotStarted` and `Unreadable` |
| `CollectionService::mark_seen(GameMode) -> Result<usize, CollectionError>` | clears the novelties of a mode (below) |

`mark_seen` acts when the collection is started and has novelties among the entries of the catalogue of the mode:

1. It runs `Collection::clear_novelties()` on a copy.
2. It writes the copy, then keeps it in memory.
3. It returns that number of novelties.

Otherwise, it returns `Ok(0)` without writing. A failed write is `CollectionError::Unwritable`, logged at `ERROR`, and the novelties stay.

Tests:

| File | What it checks |
|---|---|
| `collection/collection_service/scan_tests.rs` | built snapshots: a new item between two scans, an item gone that stays found, a scan find later given by the Chronicle, a Chronicle that only updates, the Expansion without Chronicle, an unreadable Chronicle, the items of the mode shown in its collection only, the take-over at the first scan without novelties and with the numbers of runes, unreadable (read once), a failed write then its retry, one `ERROR` per streak of failed writes, a take-over that cannot be written then written at the next scan, nothing written when nothing changes, the novelties counted and cleared, a failed clearing |
| `facade/tests/collection_commands.rs` | the step after each scan: the reference saves Lydia and the softcore shared stash give 509 finds from the Chronicle and 40 from the items, all novelties, and the started collection of a mode without saves keeps that it holds no rune; the same finds when the mode is not shown; the commands of the routes and the scans share the collection kept in memory |
| `facade/tests/favourites_commands.rs` | the step after each scan: a collection that cannot be written does not stop the refresh of the favourite lists |
| `testing/collection_store.rs` | the fake counts its reads and can be made writable again |

### The wall of the collection

The read model is `CollectionService::view(&Snapshot) -> CollectionView` of `d2r-app` `collection/collection_service.rs`:

1. It takes the lock of `KnownCollections`.
2. It reads the collection of `Snapshot.game_mode` from memory. The store is read only the first time the mode is asked.
3. It gives the collection to `collection_view(&LoadedCollection, &Snapshot, &dyn Clock)` of `collection/collection_view.rs`.

It writes nothing and records nothing. The DTOs are in `collection/collection_dto.rs` (see [data-model.md](data-model.md#collection)).

| `LoadedCollection` | `CollectionView` |
|---|---|
| `NotStarted`: no scan found a save of the mode yet | `state` `notStarted`, `total` the number of entries of `Catalogue::game(game_kind)`, `categories` the four categories with their `total` alone |
| `Started(collection)` | `state` `started`, the full wall, `lastFinds` and `progress` |
| `Unreadable { .. }` | `state` `unreadable`, `total` 0, every list empty |

The functions of `collection_view.rs`:

| Function | What it does |
|---|---|
| `collection_view` | the view of each state, above |
| `wall` | each `CatalogueEntry`, in catalogue order, as a `CollectionEntry` (`name` by `Localized::text(languages.items)`, `category` from `CodecTables::item(code)`), sorted by its `EntryKind`, then the four categories |
| `families` | the uniques split by `UniqueFamily`, then by the `Kind` of their `Place`, then each type by `tiers` |
| `Place::of(family, base)` | the place of a unique: its `UniqueFamily`, its `Kind` and the tier of its base (`ItemBase.tier`) |
| `Kind` | the type of a unique (below) |
| `tiers` | the uniques of a type split into one group per tier, sorted normal, exceptional, elite (`Tier` is ordered so). The uniques whose base has no tier stay apart, as the own entries of the type |
| `tier_key` | the key and the text key of a tier |
| `split_by` | a list split by a key, in the order each key first appears: the order of the sub-groups |
| `group` | a `CollectionGroup` with `found` (entries with a find) and `total` summed over its entries and its sub-groups |
| `EntryPicture::of(entry, base)` (`collection_dto.rs`) | the fields that show the picture of an entry: the code and the category of its base, its identifiers and its runes |
| `copies` | the copies of each catalogue key in `Snapshot.items` (below) |
| `origin_labels` | the texts `collection.origin.chronicle`, `collection.origin.scan`, `collection.origin.foundBefore` in `languages.ui` |

The `Kind` of a unique:

| Unique | `Kind` |
|---|---|
| of `UniqueFamily::Weapons` or `UniqueFamily::Armour`, whose base has a non-empty `ui_category` | `Kind::UiCategory(ItemBase.ui_category)` |
| of the jewellery and charms | `Kind::Category(ItemBase.category)` |
| of a weapon or armour base whose type has no `UICategory` (the fallback) | `Kind::Category(ItemBase.category)` |
| of an unknown base | `Kind::Category`, with `Category::Misc` |

`copies` takes each record and the items socketed in it (`with_socketed`, shared with the recording). It keys them by `Catalogue::key_of(item, languages.items)`. A stack of the materials tab is one copy. The numbers of runes count its quantity.

The labels of the wall:

| Group | `key` | `label` |
|---|---|---|
| category | `uniques`, `setItems`, `runes`, `runewords` | the texts `collection.category.<key>` of `d2r-core/translations/<language>.json`, in `languages.ui` |
| family | `weapons`, `armour`, `jewelleryAndCharms` (`family_key`) | the texts `collection.family.<key>`, in `languages.ui` |
| type of weapon or of armour | `ItemBase.ui_category` (`Kind::key_and_label`) | the game string of that key (`StringTable::game().get(key, languages.ui)`, from `item-names.json`), except for body armour (below) |
| type of jewellery, or of a weapon or armour without `UICategory` | `Category::code()` (`helm`, `weap`…) | `scan_labels::category_label(category, languages.ui)`, the labels of the category facet |
| tier | `normal`, `exceptional`, `elite` (`tier_key`) | the texts `tier.normal`, `tier.exceptional`, `tier.elite`, in `languages.ui` |
| set | `EntryKind::SetItem.set_key` | `set_name.text(languages.items)` |

For body armour (`armor`, the constant `BODY_ARMOR`), the label is that of the category `Category::BodyArmor`: `scan_labels::category_label`, text `category.bodyArmor`, "Body armor" / "Armures de corps". It replaces the game's "Armor" / "Armures".

Where the type and the tier come from:

| Value | Read by | Source |
|---|---|---|
| `ItemBase.ui_category` | `parse_items` of `d2r-game-data` `codec_tables.rs`, from the item type of the base | `itemtypes.txt`, column `UICategory` of the row of the `type`. Empty when the type has none |
| `ItemBase.tier` | `codec_tables::tier` | `weapons.txt` / `armor.txt`, columns `normcode`, `ubercode`, `ultracode` |

The tests:

| Test | What it checks |
|---|---|
| `the_ui_category_is_that_of_the_item_type_empty_without_one` (`d2r-game-data` `codec_tables.rs`) | `ItemBase.ui_category` comes from the `UICategory` of the type of the base, not from a parent type, and is empty for a type without one or unknown |
| `every_weapon_and_armour_of_the_game_has_a_ui_category_the_strings_name` (same file) | every weapon base and every armour base (helm, body armour, shield, gloves, boots, belt) of the game has a `UICategory` whose label the game strings hold: a patch that breaks it fails here |
| `the_wall_has_four_categories_and_the_uniques_three_families_split_by_type_then_tier` (`d2r-app` `collection_service/view_tests.rs`) | the types of each family, their order, the tiers of each type with their totals, in both kinds of game |
| `a_weapon_or_an_armour_whose_type_has_no_ui_category_goes_in_the_category_of_its_base` (`d2r-app` `collection_view.rs`) | the fallback: a weapon or armour base with an empty `ui_category` goes to the type of its `Category` (`weap`, `helm`…), a base with one to its `UICategory` |
| `the_body_armour_is_labelled_by_the_body_armour_category_of_the_application` (`d2r-app` `collection_view.rs`) | the body armour type (`armor`) takes the label of the body armour category: "Body armor" / "Armures de corps" |
| `names_are_in_the_language_of_the_items_and_labels_in_that_of_the_interface` (`collection_service/view_tests.rs`) | the French labels: "Armure", every armour type ("Heaumes", "Armures de corps", "Bandeaux", "Démoniste"…), "Haches"… |

### States of an entry

| `Collection::find(key)` | Copies in `Snapshot.items` | `EntryState` | `find` | `copies` |
|---|---|---|---|---|
| none | any | `Missing` | null | `[]` |
| some | at least one | `Owned` | `EntryFind` | the copies |
| some | none | `NotOwned` | `EntryFind` | `[]` |

- A copy is a `CollectionCopy`. It holds the `SetOwner` fields of the `ItemRecord` that lies in the save, and `socketed_in`.
- `socketed_in` is the `DescribedItem.name` of that record when the copy is one of its socketed items, at any depth.
- The copies are sorted by `(archived, search::sort_text(owner_name))`, as `unique_info` does.
- `EntryFind.source` is `chronicle_sources::source_name(source, languages.items)` for `Origin::Chronicle { source: Some(_) }`. It is null for a source the strings do not know, and for the other origins.

### Search of the catalogue

`CollectionService::search_catalogue(&Snapshot, text) -> Vec<CatalogueMatch>` finds the entries of the catalogue by their name. The function behind it is `search_catalogue` of `d2r-app` `collection/catalogue_search.rs`:

1. `copies` counts the copies of each entry in `Snapshot.items`. It gives a `Copies` per entry. Its field `all` counts every copy. Its field `socketed` counts the copies in a socket.
2. `d2r_core::collection_catalogue::search_names` finds the entries, in the kind of game and in the item language of the snapshot.
3. Each entry becomes a `CatalogueMatch`. `EntryPicture::of` gives the fields that show its picture, as on the wall.

`copies` takes each record and the items socketed in it (`with_socketed`). `Catalogue::key_of(item, languages.items)` gives the key of each one:

- An item of `Snapshot.items` counts `units(record)`: 1, or the quantity of a stack of the materials tab.
- An item in a socket counts 1, in `all` and in `socketed`.
- `key_of` gives a runeword one key, whatever its base. The key of its row in the results (`group_key`) adds the category of the base. So the copies of a runeword are the copies of all its rows.
- `Snapshot.items` leaves out the hidden items. No entry of the catalogue is a hidden item.

The state comes from `EntryState::of(found, held)`. The wall uses the same function.

| `LoadedCollection` | `state` |
|---|---|
| `Started(collection)` | the result of `EntryState::of` |
| `NotStarted`, `Unreadable { .. }` | none |

- `found` is true when the collection has a find of the entry.
- `held` is true when `copies` has the key of the entry. So one pass over `Snapshot.items` serves the counts and the state.

Tests:

| File | What it checks |
|---|---|
| `collection/collection_service/catalogue_tests.rs` | the cases of the search, listed below |
| `collection/catalogue_dto.rs` | the JSON names of the DTO |
| `facade/tests/collection_commands.rs` | the search on the mode shown, then on another mode |

The cases of `catalogue_tests.rs`:

- each kind of entry;
- the copies of a runeword in several bases and in French;
- a stack of runes;
- the copies in a socket;
- the three states;
- a collection not started or unreadable;
- the reference saves: the count of an entry is the total of the groups of `search_items` with its `catalogue_key`;
- the reference saves, with the items in English then in French: the `catalogue_key` of an item is the same in both languages.

The comparison with `search_items` has three limits:

- `search_items` lists no item in a socket. In the reference saves, one entry other than the runes has such a copy: `unique:424` (Protector's Stone).
- The test leaves out the runes, on both sides. A stack of runes is one item of `search_items` and several copies of its entry.
- The groups `unique:401`, `unique:402` and `unique:406` have no `catalogue_key`. They are three sunder charms of the Expansion. The catalogue of Reign of the Warlock leaves them out.

### Percentages of the collection

| Count | What it counts |
|---|---|
| `found` and `total` of each `CollectionGroup` | the entries of the group and of all its sub-groups |
| `CollectionView.found` | the finds of `Collection::finds()` whose key `Catalogue::entry` knows |
| `CollectionView.novelties` | `Collection::novelties(catalogue)`, the number `CollectionService::novelties` gives |

A key can leave the catalogue: a unique on a quest item, recorded before the catalogue left it out. A find of such a key is counted nowhere, and stays in the file. Tests in `collection/collection_service/view_tests.rs`:

- `a_novelty_the_catalogue_no_longer_holds_is_not_counted`;
- the key `unique:125` of `the_counts_go_up_from_each_entry_to_its_groups_and_ignore_what_the_catalogue_lost`.

### Last finds

`last_finds` (`collection/collection_view.rs`):

1. leaves out the finds of the catalogue whose `Find::origin` is `Origin::FoundBefore`;
2. sorts the others by `(Reverse(found_at), key)`;
3. keeps the first 20 (`LAST_FINDS`), as `RecentFind`.

The other parts of `CollectionView` (`found`, the wall, `progress`, `novelties`) are built from every find of the catalogue, found before included.

### Progress of the collection

`progress`:

1. counts the finds of the catalogue by their local date, in a `BTreeMap` by `(year, month, day)`. The local date is `Clock::local_date_time(found_at)`: the offset of the machine at that instant;
2. gives the running total of each day as a `ProgressPoint` (`date` written `YYYY-MM-DD`).

Tests:

| File | What it checks |
|---|---|
| `collection/collection_service/view_tests.rs` | built snapshots: not started (totals of both catalogues), unreadable, the tree of the wall and its order, a missing entry with its picture, owned and no longer owned with their copies (socketed ones included), the find with its origin and source, the two languages, the counts and a find outside the catalogue, the 20 last finds and those found before left out of them, the progress in two time zones, the view read from memory without writing; the reference saves after their take-over |
| `collection/collection_dto.rs` | the JSON names of every DTO |

### Dated collections

The dated collections live in `d2r-app` `collection/`. The identity of an item lives in `scan/`:

| Module | What it holds |
|---|---|
| `dated_collection` | `DatedCollection`: the finds, the start snapshot, the end date and the pauses (`Pause`). Its methods `record`, `pause` and `resume`. `record` records what a scan saw (`SeenInMode`) |
| `start_snapshot` | `StartSnapshot`: the identities and the numbers of runes of the start. `add` adds the identities of a resume |
| `scan/item_identity` | `ItemIdentity`: the identity of an item |
| `trophy` | `Trophy`: a complete dated collection, read-only |
| `dated_store` | the port `DatedCollectionStore`, `LoadedDatedCollection` and `keep_as_trophy` |
| `dated_service` | the use cases, as methods of `CollectionService`, and their error `DatedCollectionError` |

`collection_service::KnownCollections` keeps the dated collection of each mode in memory, next to its global collection. Its `KnownDated` holds:

- the `LoadedDatedCollection`;
- whether its last write failed (`unsaved`);
- whether its last try to become a trophy failed (`trophy_failing`);
- whether the last scan could not resume it (`resume_postponed`).

`CollectionService` reaches the dated collections through its field `dated` (port `DatedCollectionStore`). Its field `dated_collections` is the setting [`datedCollections`](configuration.md#datedcollections). `SharedCollections::service(clock, dated_collections)` builds it. The facade and the step after each scan pass `Settings::dated_collections` each time.

The facade gives the use cases of the mode shown as functions of `AppFacade`. These functions are in `facade/dated_collections.rs`:

| Function | Use case |
|---|---|
| `start_dated_collection()` | `CollectionService::start_dated` on the snapshot of the current settings |
| `delete_dated_collection()` | `CollectionService::delete_dated` of the mode of the settings, in the data folder |
| `dated_collections()` | `CollectionService::dated_overview` of the mode of the settings |
| `dated_collection()` | `CollectionService::dated_view` |
| `trophy(started_at)` | `CollectionService::trophy_view` |

The inbound port `CollectionCommands` of `d2r-app` `inbound/collection_commands.rs` gives them to the routes. `AppFacade` implements each method with the function above:

| Method of `CollectionCommands` | Function of `AppFacade` | Answer |
|---|---|---|
| `dated_overview()` | `dated_collections()` | `DatedOverview::listing()`, a `DatedCollections` |
| `dated_view()` | `dated_collection()` | `CollectionView` |
| `trophy_view(started_at)` | `trophy(started_at)` | `CollectionView` |
| `start_dated()` | `start_dated_collection()` | `DatedCollectionStarted { started_at }` |
| `delete_dated()` | `delete_dated_collection()` | `DatedCollectionDeleted`, from `DatedDeleted` |

The routes of `d2r-http` `router/collection.rs` call them (see [api.md](api.md#collection)):

| Route | Method | Error codes |
|---|---|---|
| `GET /api/collection?which=dated` | `dated_view()` | [`DATED_COLLECTIONS_TURNED_OFF`](api.md#dated-collections-turned-off), [`DATED_COLLECTION_NOT_FOUND`](api.md#dated-collection-not-found) |
| `GET /api/collection?which=trophy&started=` | `trophy_view(started_at)` | [`DATED_COLLECTIONS_TURNED_OFF`](api.md#dated-collections-turned-off), [`TROPHY_NOT_FOUND`](api.md#trophy-not-found), [`TROPHIES_UNREADABLE`](api.md#trophies-unreadable) |
| `GET /api/collection/dated` | `dated_overview()` | none |
| `POST /api/collection/dated` | `start_dated()` | [`BACKUP_RUNNING`](api.md#backup-running), [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running), [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running), [`DATA_IMPORT_RUNNING`](api.md#data-import-running), [`DATED_COLLECTIONS_TURNED_OFF`](api.md#dated-collections-turned-off), [`DATED_COLLECTION_IN_PROGRESS`](api.md#dated-collection-in-progress), [`DATED_COLLECTION_NOT_TROPHY_YET`](api.md#dated-collection-not-trophy-yet), [`DATED_COLLECTION_UNREADABLE_SAVE`](api.md#dated-collection-unreadable-save), [`DATED_COLLECTION_NO_SAVES`](api.md#dated-collection-no-saves), [`IO_ERROR`](api.md#io-error) |
| `DELETE /api/collection/dated` | `delete_dated()` | [`BACKUP_RUNNING`](api.md#backup-running), [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running), [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running), [`DATA_IMPORT_RUNNING`](api.md#data-import-running), [`DATED_COLLECTIONS_TURNED_OFF`](api.md#dated-collections-turned-off), [`DATED_COLLECTION_NOT_FOUND`](api.md#dated-collection-not-found), [`IO_ERROR`](api.md#io-error) |

`collection/collection_error_reports.rs` maps each `DatedCollectionError` to its code and message:

| `DatedCollectionError` | Code |
|---|---|
| `TurnedOff` | [`DATED_COLLECTIONS_TURNED_OFF`](api.md#dated-collections-turned-off) |
| `InProgress` | [`DATED_COLLECTION_IN_PROGRESS`](api.md#dated-collection-in-progress) |
| `NotTrophyYet` | [`DATED_COLLECTION_NOT_TROPHY_YET`](api.md#dated-collection-not-trophy-yet) |
| `UnreadableSave { save }` | [`DATED_COLLECTION_UNREADABLE_SAVE`](api.md#dated-collection-unreadable-save), the message naming `save` |
| `NoSaves` | [`DATED_COLLECTION_NO_SAVES`](api.md#dated-collection-no-saves) |
| `NotFound` | [`DATED_COLLECTION_NOT_FOUND`](api.md#dated-collection-not-found) |
| `TrophyNotFound` | [`TROPHY_NOT_FOUND`](api.md#trophy-not-found) |
| `TrophiesUnreadable(reason)` | [`TROPHIES_UNREADABLE`](api.md#trophies-unreadable), without the reason |
| `NotSetAside(reason)`, `NotDeleted(reason)`, `Unwritable(reason)` | [`IO_ERROR`](api.md#io-error), without the reason |
| `Blocked(blocked)` | the code of what runs, given by the report of `DatedBlocked` (`collection/dated_blocked_error_reports.rs`) |

The use cases log the refusals and the failures of a start or a deletion. The routes answer them without logging them again (`ApiError::unlogged`).

Tests:

| File | What it checks |
|---|---|
| `collection/collection_service/dated_tests.rs` | built snapshots for each use case below: the start and its refusals, the scans of the mode shown and of a mode not shown, the Chronicle, the runes, the failed writes, the trophy, the novelties, the deletion and its refusals (an unreadable one deleted with the setting off), the overview and the views, `forget_dated` |
| `facade/tests/dated_collections.rs` | Lydia: a start, a scan that sees Eikar come in, the setting turned off (the scan made at once pauses it, the next ones write nothing), turned on again (the scan made at once resumes it), the deletion refused then done; the same use cases through `CollectionCommands`, with a trophy |
| `collection/collection_error_reports.rs` | the code and the en / fr message of each `DatedCollectionError` |
| `d2r-http` `router/collection/tests.rs` | the collection shown by `which` and `started`, their refusals, the overview, the start and the deletion, each refusal answered with its code and not logged again, the answers against the contract (a trophy included, and the start and the deletion refused while each work runs) |
| `collection/dated_collection.rs` | the pause, the resume, the Chronicle dated in a pause |
| `d2r-infra` `json_collection_store/dated.rs` | the pauses written and read back; a complete dated collection kept while the trophies cannot be read, then a trophy once they are repaired |

### Start of a dated collection

`CollectionService::start_dated(snapshot) -> Result<Timestamp, DatedCollectionError>` checks, in this order:

| Check | Error |
|---|---|
| `dated_collections` is false | `TurnedOff` |
| `KnownDated.dated` is `Kept` and complete (`DatedCollection::ended_at` is set) | `NotTrophyYet` |
| `KnownDated.dated` is `Kept`, or `Unreadable` | `InProgress` |
| a character, then a shared stash, of the snapshot has an `error` | `UnreadableSave { save }`: the `id` of the save without its leading `/` (`Lydia`, `Archive/Lydia`, `ModernSharedStashSoftCoreV2.d2i`) |
| `Snapshot.game_modes` does not hold the mode | `NoSaves` |
| `DatedCollectionStore::save_dated` fails | `Unwritable(reason)` |

Before these checks, `AppFacade::start_dated_collection` refuses the start while a backup, a deletion of a backup, a restore of a backup of the collection or an import runs (below).

Each refusal is logged at `INFO`. Otherwise:

- the snapshot is `StartSnapshot::new(Snapshot.identities.all, held_runes(held_entries(snapshot)))`;
- the date is `Clock::now()`;
- the start is logged at `INFO` with the number of identities.

### The start snapshot

`StartSnapshot` holds a `BTreeSet<ItemIdentity>` and a `RuneCounts`. `holds(identity)` tells whether an identity was held at the start.

`ItemIdentity::of(identifier, content_hash)` gives the identity of an item:

| Item | Identity |
|---|---|
| an identifier other than 0 | `Id` |
| the identifier 0 | `Content` |
| a compact item | none |

The content hash is `d2r_core::move_buffer::content_hash` of the bytes of the item.

The identities of a scan come from `ItemIdentities` (see [Identities of the items](#identities-of-the-items)).

### What a dated collection counts

`DatedCollection::record(seen, catalogue) -> DatedRecorded` records nothing when the collection is complete or paused. Otherwise it records, in this order:

1. the `Sighting`s of `seen.chronicle` dated not before `started_at` and outside every `Pause`. `in_pause` tells whether a date falls in a pause: from `from` to `to`, both included, or with no end while the pause lasts;
2. each `SeenItem` of `seen.items` not held at the start (`StartSnapshot::holds` is false for its identity), as `Sighting::scan` at `seen.at`;
3. each rune that `RuneCounts::gains` marks `RuneGain::PickedUp`.

Each one goes through `Collection::record(…, Recording::AfterStart)`, as for the global collection.

`dated_service::record_seen_in` builds the `SeenInMode` of a scan from `collection_service::Seen`:

| Field | Taken from |
|---|---|
| `chronicle` | the readable Chronicles, through `chronicle_keys`, as `Sighting::chronicle` |
| `items` | `Seen.identities.held` |
| `runes` | `held_runes(Seen.held)`, only when `Seen.every_save_read` |

### Runes of a dated collection

`DatedCollection::picked_up` compares the runes held with `Collection::rune_counts`, the numbers of the last recorded scan. `DatedCollection::start` sets them to those of the snapshot.

Before `record`, `record_seen_in` calls `collection_service::recorded_runes("Dated collection", …)` only for its log. The log names each rune not found yet that is taken as made in the Horadric Cube.

### Finds of a dated collection after a scan

`CollectionService::record_scan` calls `record_dated(mode, at, seen)` after `record_seen`, for the mode shown and for each mode of `Snapshot.other_modes`.

`record_dated`:

1. returns at once when the dated collection is not `Kept`;
2. then, by case:

   | Case | What it does | Changed when |
   |---|---|---|
   | `dated_collections` is false | `pause(dated, mode, at)`: `DatedCollection::pause(at)` | the collection was in progress and not paused yet |
   | `dated_collections` is true, `DatedCollection::paused()` | `resume(dated, mode, at, seen, resume_postponed)` (see [The pause of a dated collection](#the-pause-of-a-dated-collection)) | every save was read |
   | otherwise | `record_seen_in`, when the collection is not complete | `DatedRecorded` is not empty |

3. writes it when it changed, or when `unsaved`. A failed write is an `ERROR`, then a `DEBUG` while `unsaved` stays true;
4. calls `keep_as_trophy` (see below) once the collection is written and complete, and `dated_collections` is true.

`Seen` carries `identities`: `Snapshot.identities` for the mode shown, `ModeEntries.identities` for a mode not shown.

### End of a dated collection: the trophy

`DatedCollection::record` sets `ended_at` to `seen.at` when `Collection::found` reaches the size of the catalogue.

`keep_as_trophy(store, mode, dated, failing)` of `dated_store`:

1. builds `Trophy::of(dated)`;
2. `add_trophy`, then `delete_dated`;
3. on a failure, logs an `ERROR`, or a `DEBUG` when `failing`.

`record_dated` passes `KnownDated.trophy_failing`, and sets it after each try. Once the trophy is kept, the dated collection becomes `Absent` in memory. The trophy is logged at `INFO` with its number of finds.

### Novelties of a dated collection

| Function | What it does |
|---|---|
| `CollectionService::novelties(mode)` | `dated_novelties(mode)` first: the novelties of a `Kept` dated collection while `dated_collections`. Otherwise those of the global collection |
| `CollectionService::mark_seen(mode)` | `mark_global_seen`, then `mark_dated_seen` while `dated_collections`. `mark_dated_seen` calls `DatedCollection::clear_novelties`, and writes only when there were some. Returns the sum |

A failed write of `mark_dated_seen` returns `CollectionError::Unwritable`. Its `ERROR` line is the one of `write_dated`.

### Deletion of a dated collection

`CollectionService::delete_dated(mode, data_dir) -> Result<DatedDeleted, DatedCollectionError>`:

| Step | Error |
|---|---|
| `dated_collections` is false, and `KnownDated.dated` is not `Unreadable` | `TurnedOff` (`INFO`) |
| `KnownDated.dated` is `Absent` | `NotFound` (`INFO`) |
| `DatedCollectionStore::set_aside_dated` to `set-aside/YYYYMMDD/dated-collection-<suffix>-HHMMSS.json` | `NotSetAside(reason)` (`ERROR`) |
| `DatedCollectionStore::delete_dated` | `NotDeleted(reason)` (`ERROR`) |

Before these steps, `AppFacade::delete_dated_collection` refuses the deletion while another action runs:

| What runs (`RecordedBackups::idle`) | Error | API code |
|---|---|---|
| a backup of the saves | `DatedCollectionError::Blocked(DatedBlocked { running: None })` | [`BACKUP_RUNNING`](api.md#backup-running) (409) |
| a deletion of a backup | `Blocked`, `running: Some(BackupDeletion)` | [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running) (409) |
| a restore of a backup of the collection | `Blocked`, `running: Some(CollectionRestore)` | [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running) (409) |
| an import of the data | `Blocked`, `running: Some(DataImport)` | [`DATA_IMPORT_RUNNING`](api.md#data-import-running) (409) |

- The start uses the same table. `DatedBlocked.action` (`DatedAction::Start` or `Deletion`) picks the message (`collection/dated_blocked_error_reports.rs`).
- `dated_service::refused_while_running` logs the refusal at `INFO`, as the other refusals of the start or of the deletion.
- `idle` only checks: it registers no work. A restore or an import that starts just after waits for the lock of `KnownCollections`, held by the start and the deletion. A backup that starts just after copies the dated collection from its file, before or after the change.

The file name comes from `backup_copies::set_aside_in_free_file` ([Name of a collection set aside](#name-of-a-collection-set-aside)). The restore of a backup of the collection uses it too. `<suffix>` is `GameMode::backup_suffix`. `DatedDeleted` gives:

- the finds lost, none when the collection could not be read;
- the file set aside, none when the collection had no file.

The deletion is logged at `INFO`.

### Name of a collection set aside

`collection::backup_copies::set_aside_in_free_file(data_dir, clock, name, copy)` chooses the name and lets `copy` write the file. Its callers:

| Caller | `name` | `copy` |
|---|---|---|
| `restore_copy`, the collection | `collection-<suffix>` | `CollectionCopyStore::set_aside` |
| `restore_copy`, the dated collection | `dated-collection-<suffix>` | `DatedCollectionStore::set_aside_dated` |
| `CollectionService::delete_dated` | `dated-collection-<suffix>` | `DatedCollectionStore::set_aside_dated` |
| `DataImport::plan` | `dated-collection-<suffix>` | `DataFolder::set_aside_dated` |

1. It reads the `Clock` once, in local time.
2. It tries `<data folder>/set-aside/YYYYMMDD/<name>-HHMMSS.json`.
3. When `copy` answers `io::ErrorKind::AlreadyExists`, it tries `<name>-HHMMSS-2.json`, then `-3`, and so on, up to `-100` (`LAST_NUMBER`).
4. Any other answer ends the loop. It returns the file tried last with that answer.
5. When `-100` exists too, it returns that file with the `AlreadyExists` refusal. So a store that always answers `AlreadyExists` cannot hang the action.

```mermaid
flowchart TD
    A[Name: name-HHMMSS.json] --> C{copy}
    C -- AlreadyExists, below -100 --> N[Next name: -2, -3…] --> C
    C -- AlreadyExists at -100 --> E
    C -- copied, or no file --> OK[The file tried last is answered and logged]
    C -- other error --> E[Refused: NotSetAside, DatedNotSetAside or WriteFailed]
```

- The three ports create the file only if it does not exist yet. `JsonCollectionStore` opens it with `create_new`. It refuses an existing file with `AlreadyExists`. So the choice of the name and the write cannot race, and no file is overwritten.
- The fakes of `testing` answer `AlreadyExists` for a path already noted.
- The path answered (`setAside`, `datedSetAside`) and the path logged are the file really written.
- `backup::restore` does not use it for the folder of a character. `RestoreService::set_aside` refuses an existing folder with `SetAsideExists`.

### Reading the dated collections

| Function | What it gives |
|---|---|
| `CollectionService::dated_overview(mode) -> DatedOverview` | the overview of the mode (below) |
| `DatedOverview::listing() -> DatedCollections` | the overview as the API serves it (below) |
| `CollectionService::dated_view(snapshot)` | the `CollectionView` of the dated collection, built by `collection_view` as for the global one. `NotFound` when there is none. `TurnedOff` while the setting is false |
| `CollectionService::trophy_view(snapshot, started_at)` | the `CollectionView` of the trophy of that start date. `TrophyNotFound`, or `TrophiesUnreadable(reason)`. `TurnedOff` while the setting is false |
| `KnownCollections::forget_dated(mode)` | forgets the dated collection known in memory: it is read again from the store the next time |

The fields of `DatedOverview`:

| Field | Content |
|---|---|
| `enabled` | the setting |
| `total` | the size of the catalogue of the mode |
| `dated` | `DatedState::Absent`, `InProgress { started_at, found, paused, ended_at }` or `Unreadable` |
| `trophies` | a `TrophySummary { started_at, ended_at, found }` per trophy, or why they cannot be read |

While the setting is false, `dated` is `Absent` and there is no trophy: the trophies are not read.

`DatedOverview::listing()` turns `DatedState` into `DatedCollectionState`:

| `DatedState` | `DatedCollectionState` | Dates and finds |
|---|---|---|
| `Absent` | `none` | no date, 0 found |
| `InProgress` with `ended_at` | `complete` | its start, its end and its finds |
| `InProgress` without `ended_at`, `paused` | `paused` | its start and its finds |
| `InProgress` without `ended_at`, not `paused` | `inProgress` | its start and its finds |
| `Unreadable` | `unreadable` | no date, 0 found |

Unreadable trophies become an empty list, with `trophies_readable` false.

### The setting of the dated collections

The setting is `Settings::dated_collections` of `d2r-app` `settings.rs`. Its key in `settings.json` is [`datedCollections`](configuration.md#datedcollections), `true` by default.

- `AppSettings::update` logs at `INFO` when it changes.
- When the value changes, `SettingsCommands::update_settings` of `AppFacade` scans at once (`ScanTrigger::Change`). So the pause starts, and the resume comes, at the change.

The setting acts through `CollectionService.dated_collections`:

| Use case | While the setting is false |
|---|---|
| `record_dated` | pauses the dated collection in progress, then records nothing |
| `start_dated`, `delete_dated` | `TurnedOff` |
| `novelties`, `mark_seen` | the global collection only |
| `dated_overview` | `enabled` false, nothing else |
| `dated_view`, `trophy_view` | `TurnedOff` |

### The pause of a dated collection

`DatedCollection` keeps its pauses as a `Vec<Pause>`, in order. A `Pause` holds `from` (a `Timestamp`) and `to` (none while it lasts). Only the last pause can still last.

| Function | What it does |
|---|---|
| `DatedCollection::paused()` | whether the last pause has no `to` |
| `DatedCollection::pause(at)` | adds `Pause { from: at, to: None }`. Returns false and changes nothing when the collection is complete or paused already |
| `DatedCollection::resume(at, identities, runes)` | sets `to` of the last pause to `at`. Keeps `runes` as `Collection::rune_counts`. Adds `identities` to the snapshot (`StartSnapshot::add`). Returns the number of identities added, none when the collection is not paused |
| `DatedCollection::pauses()` | the pauses, for the store |

The pause starts at the date of the first scan made with the setting off: `Snapshot.scanned_at`. The scan made at once by a change of the setting keeps that date close to the change.

`dated_service::resume`, called by `record_dated`:

| `Seen.every_save_read` | What it does | Log |
|---|---|---|
| false, `resume_postponed` false | nothing. Sets `resume_postponed` | `INFO` |
| false, `resume_postponed` true | nothing | `DEBUG` |
| true | `DatedCollection::resume(at, Seen.identities.all, held_runes(Seen.held))`. Clears `resume_postponed` | `INFO` with the number of identities added |

The store writes the pauses in the file of the dated collection (see [storage.md](storage.md#dated-collections-and-trophies)). `Trophy::of` does not keep them.

### The routes of the collection

The routes reach the use case through the inbound port `CollectionCommands` (`d2r-app` `inbound/collection_commands.rs`). The facade implements it on the snapshot of the current settings, whose `game_mode` is the mode shown:

| Command | Route | Use case |
|---|---|---|
| `collection()` | `GET /api/collection` | `CollectionService::view` |
| `search_catalogue(text)` | `GET /api/catalogue` | `CollectionService::search_catalogue` (see [Search of the catalogue](#search-of-the-catalogue)) |
| `mark_collection_seen()` | `POST /api/collection/seen` | `CollectionService::mark_seen` of the mode shown |
| `collection_novelties(GameMode)` | `GET /api/status` (`collectionNovelties`), the mode of its snapshot | `CollectionService::novelties` |
| `collection_copies()` | `GET /api/collection/copies` | `backup::copies::dated_folders` of the mode shown, then `SharedCollections::list_copies` of `collection::backup_copies` (see [Backups of a collection](#backups-of-a-collection)) |
| `restore_collection(day)` | `POST /api/collection/restore` | `SharedCollections::restore_copy` inside `RecordedBackups::unless_running`, or `restore_refused_while_running` |

The facade holds the collections as a `collection::collection_service::SharedCollections`. It holds, behind an `Arc`:

- the store (port `CollectionStore`);
- the store of the backups of the collections (port `CollectionCopyStore`);
- the store of the dated collections and of the trophies (port `DatedCollectionStore`);
- `KnownCollections`.

The step after each scan and `BackupService` share it. So the routes, the scans and the backups see the same collections, read once per mode.

`d2r-http` `router/collection.rs` checks the bodies before any command:

| Body | Value | Result |
|---|---|---|
| `{ day }` of the restore | `day` absent or null | [`MISSING_PARAMETER`](api.md#missing-parameter) |
| `{ day }` of the restore | another type | [`MALFORMED_BODY`](api.md#malformed-body) |

How the errors are answered:

| Error | Answered through | Logged by the route |
|---|---|---|
| a `CollectionError`: its code and message as in [The global collection starts by itself](#the-global-collection-starts-by-itself) | `ApiError::unlogged` | no: the use case logged it |
| a `CollectionCopyError` of the restore | `ApiError::unlogged` | no |
| an error of the list: `CollectionCopyError::Store`, a backup folder that cannot be listed | `ApiError::of` | yes |

Tests:

| File | What it checks |
|---|---|
| `d2r-http` `router/collection/tests.rs` | on a fake application: each route, its command and its answer; the restores without `day` refused before any command; the refused clearing of the novelties and each refusal of a restore with its status, code and French message, logged by no route; a failed list of the backups of the collection, logged by the route; `collectionNovelties` of the mode of the snapshot |
| golden files `collection-*` and `error-collection-*` | the routes on the reference saves, through the assembled application (see `backend/testdata/golden/README.md`) |

### Backups of a collection

| Crate | Module or type | What it does |
|---|---|---|
| `d2r-app` | `collection::copy_store::CollectionCopyStore` | the port of the backups of the collections (below) |
| `d2r-infra` | `json_collection_store::JsonCollectionStore` | the adapter of both ports. A backup of a collection is a file in the format of the collections ([storage.md](storage.md#collections)). `versioned_json::save` writes it (temporary file then rename), and the same reader reads it back |
| `d2r-app` | `collection::collection_service::CollectionService::current` | the collection of a mode as `KnownCollections` holds it. It is read from the store the first time |
| `d2r-app` | `backup::collection_copies::copy_collection` | copies the collection of a mode (below) |
| `d2r-app` | `backup::collection_copies::copy_dated_collections` | copies the dated collection and the trophies of a mode, read through `DatedCollectionStore` (below) |
| `d2r-app` | `backup::collection_copies::CopyTarget::leaves_out` | tells whether to leave out a collection, dated or not. It does when the collection is empty and its mode has no character (below) |
| `d2r-app` | `collection::mode_collection::Collection::is_empty` | tells whether a collection holds no find. The rune counts it keeps do not matter |
| `d2r-app` | `backup::collection_copies::CollectionCopy::fills_folder` | puts a mode without files in `BackupRun.target_dirs` when one of its three files was copied, unchanged or failed. The folder is then protected from the removal of the oldest backups |

The port `CollectionCopyStore`:

- `load_copy(file)` reads a backup of a collection as a `LoadedCollection`. Without a file, it gives `NotStarted` and logs nothing.
- `save_copy(file, collection)` writes a backup of a collection, creates its folders, and gives its size in bytes.
- `load_dated_copy(file)` reads a backup of a dated collection as a `LoadedDatedCollection`. Without a file, it gives `Absent` and logs nothing.
- `load_trophies_copy(file)` reads a backup of the trophies, sorted by start date. Without a file, it gives an empty list and logs nothing.
- `save_dated_copy` and `save_trophies_copy` write those backups, like `save_copy`.

`BackupService::run` calls `copy_collection` for each `GameMode`, after the files of the mode:

| The collection | What happens |
|---|---|
| `NotStarted` | nothing |
| empty, and `CopyTarget.has_character` is false | `CollectionCopy::LeftOut`: nothing copied. A `collection.json` already in the backup of the day stays |
| `Unreadable` | a `WARN`, nothing copied |
| equal to the backup of the collection that `load_copy` reads | counted `CopyReport::add_unchanged` |
| otherwise, written | `save_copy` writes `<dated folder>/collection.json` (`COPY_FILE`), counted `add_copied` with the name `<dated folder name>/collection.json` and its size |
| otherwise, the write failed | counted `add_failed` (a `CopyFailure`, one of the causes of failure of the run), with a `WARN` |

Then it calls `copy_dated_collections`. It follows the same table for two more files:

| File | What is copied | Nothing to copy |
|---|---|---|
| `collection-dated.json` (`DATED_COPY_FILE`) | `DatedCollectionStore::load_dated`, compared with `load_dated_copy` | `Absent` |
| `collection-trophies.json` (`TROPHIES_COPY_FILE`) | `DatedCollectionStore::trophies`, compared with `load_trophies_copy` | an empty list |

- `BackupService::run` sets `CopyTarget.has_character` to true when `ModeFiles.characters` of the mode is not empty. A mode with only a shared stash has files but no character.
- `files_by_mode` puts in `ModeFiles.characters` only the characters whose save gives a supported game mode. `has_character` is false for a mode without such a character. The other characters are of two kinds:
  - The file, its date or its content cannot be read. The save goes to the failures of the backup, which ends with an error ([Saves backup](#saves-backup)).
  - `character_mode` gives `Ok(None)`. The character is a Classic one, or its game version is unknown. The save is ignored, without a failure nor a log line.
- `copy_dated_collections` applies `leaves_out` to the finds of the dated collection (`DatedCollection::collection`). The start snapshot and the pauses of that collection do not matter. `leaves_out` never applies to the trophies. They are copied even when the dated collection is `LeftOut`.
- `BackupService::run` puts the dated folder of a mode in `BackupRun.target_dirs` in two cases:
  - `files_by_mode` gave files for the mode, from a readable character or a shared stash. The result of their copy does not matter.
  - `CollectionCopy::fills_folder` is true for one of the three files. It is true for `Copied`, `Unchanged` and `Failed`. It is false for `Nothing`, `LeftOut` and `Unreadable`.
- A mode in neither case is not in `target_dirs`, even when its dated folder of the day already exists.
- Such a mode is logged when its collection or its dated collection is `LeftOut`. So a mode with files is never logged. At each backup, `BackupService::run` writes one `INFO` line for all these modes: `Game modes left out of the backup (<trigger>), without character and with an empty collection: <modes>`.
- The three files share `copy_one`: read what is kept, compare with the file in the backup of the day, write, count.
- `BackupService` copies from `SharedCollections.dated`, the same `DatedCollectionStore` as the scans.
- The store logs a dated collection or trophies that cannot be read, when it reads them (`WARN`). `copy_one` adds no line for them (`Kept.unreadable_logged`). The global collection is read from memory, so `copy_one` logs it.
- `BackupService::run` logs `Collections copied by the backup (<trigger>): <modes>` (`INFO`) when at least one collection was written. It logs `Dated collections copied by the backup (<trigger>): <modes>` and `Trophies copied by the backup (<trigger>): <modes>` the same way.
- The `WARN` lines name what is copied: `The collection of <mode> cannot be read, not copied to the backup <folder>: <reason>`, and `The <collection | dated collection | trophies> of <mode> could not be copied to the backup <folder>: <error>`.
- Only the branch that copies the saves backs up the collections and the trophies. So nothing of them is backed up when the saves folder is missing, or when the backup folder is inside it.

Tests:

| File | What it checks |
|---|---|
| `d2r-app` `backup.rs` | each started mode backed up, with its counts; a mode with a collection and no save; a mode left out because its collection or its dated collection is empty, with its log; a mode with only a shared stash, backed up without its empty collection; the empty collection of a mode with an archived character, backed up; the backup of the day kept when the collection is left out; the backup of the day kept or replaced; an unreadable collection not copied; a write that fails; no backup of the collections when the saves are not copied; the dated collection and the trophies backed up, a mode with only trophies, their logs |
| `d2r-app` `backup/collection_copies.rs` | the dated collection and the trophies copied, unchanged, not copied when absent or unreadable; an empty dated collection left out without a character while the trophies are copied (`without_a_character_an_empty_dated_collection_is_left_out_and_the_trophies_are_copied`); a dated collection with a find copied without a character (`without_a_character_a_dated_collection_with_a_find_is_copied`); a write that fails; their logs |
| `d2r-infra` `json_collection_store.rs` | a backup of a collection written in the format of the collections, its size, read back without a log; an unreadable one; one that cannot be written |
| `d2r-infra` `json_collection_store/dated.rs` | a backup of a dated collection and of the trophies written in their format, their size, read back without a log; unreadable ones; ones that cannot be written |
| `d2r-server` `services.rs` | the backup of the collection on the disk equals the collection file of the data folder. Nothing else is written in the saves folder |
| `d2r-server` `tests/collection_backups.rs` | an unreadable dated collection or trophies logged once by a backup, with the real adapters |
| `d2r-app` `facade/tests/dated_collections.rs` | a backup copies the collection, the dated collection and the trophies of the mode |

#### Restore of a backup

| Crate | Module or type | What it does |
|---|---|---|
| `d2r-app` | `backup::copies::dated_folders` | the dated folders of a mode in the backup folder (`storage_layout::DatedFolder { day, date, path }`), newest first. Empty when the folder does not exist. Shared with `backup::copies::list_copies` of the restore of characters |
| `d2r-app` | `collection::backup_copies` `SharedCollections::list_copies` | reads the `collection.json` of each dated folder (below) |
| `d2r-app` | `collection::backup_copies` `SharedCollections::restore_copy` | restores a backup of the collection (below) |
| `d2r-app` | `collection::backup_copies::restore_refused_while_running` | the refusal while something else runs, logged with what runs: a backup (`BackupRunning`), a deletion of a backup (`BackupDeletionRunning`), the writes of an import (`DataImportRunning`), another restore (`CollectionRestoreRunning`) |
| `d2r-app` | `collection::copy_store::CollectionCopyStore::set_aside` | copies the file of the collection of a mode as it is to a new file, never over an existing one. It creates the folders. `false` when the mode has no file |
| `d2r-app` | `collection::dated_restore` | `decide` (what becomes of a dated collection brought back), `merged_trophies`, `log_dated_outcome`, `DatedChoice` (`keep` / `replace`), shared with the import |
| `d2r-app` | `collection/collection_error_reports.rs` | the API codes of `CollectionCopyError` (below) |

`list_copies` runs `CollectionCopyStore::load_copy` on the `collection.json` of each dated folder:

- a readable backup of the collection gives a `CollectionBackup` with `startedAt` and `found`. `found` is `Collection::found` on the catalogue of the kind of game of the mode, as on the wall;
- an unreadable backup of the collection gives `readable: false`;
- a folder without the collection is left out;
- `load_dated_copy` and `load_trophies_copy` give `datedStartedAt`, `datedUnreadable` and `trophies` (null when they cannot be read);
- `currentWonAsTrophy` compares the trophies of the backup with the start of the dated collection in progress. It uses `dated_restore::has_trophy_of`, the rule of `decide`. That start is read once from `KnownCollections`, before the folders. The lock is released before the folders are read. A backup whose collection or trophies cannot be read gives `false`.

`restore_copy`:

1. It refuses a missing folder or a folder without the collection (`CollectionCopyError::NotFound`). It refuses an unreadable backup (`Unreadable`).
2. It reads the dated collection and the trophies of the backup (`load_dated_copy`, `load_trophies_copy`). One that cannot be read brings nothing, with a `WARN`.
3. It locks `KnownCollections`.
4. When the backup brings trophies or a dated collection, it reads the trophies of the mode with `DatedCollectionStore::trophies`, under the lock. When they cannot be read, it refuses with `TrophiesUnreadable`. It merges them with `merged_trophies`.
5. `decide(brought, dated in memory, merged trophies, trophies of the backup, request.dated)` gives the `DatedDecision`. The dated collection in memory is read only when the backup brings trophies or a dated collection. When the decision needs a choice and the request has none, it refuses with `DatedChoiceRequired`.
6. It sets the current file aside with `CollectionCopyStore::set_aside(mode, file)`, to `<data folder>/set-aside/YYYYMMDD/collection-<GameMode::backup_suffix>-HHMMSS.json`, in the local time of the `Clock`. The name comes from `set_aside_in_free_file` ([Name of a collection set aside](#name-of-a-collection-set-aside)). A failure is `NotSetAside`.
7. When the decision `sets_aside` (`Replaced`, or won as a trophy), it sets the dated collection aside with `DatedCollectionStore::set_aside_dated` to `dated-collection-<suffix>-HHMMSS.json`. A failure is `DatedNotSetAside`.
8. It writes the trophies when at least one was added (`save_trophies`). Then:
   - for `Restored` or `Replaced`, it writes the dated collection (`save_dated`) and keeps it in memory (`KnownDated::read`);
   - otherwise, when the decision `removes` (won as a trophy), it deletes the dated collection (`DatedCollectionStore::delete_dated`) and keeps `Absent` in memory.

   A failure is `Unwritable`.
9. It writes the collection of the backup with `CollectionStore::save`. A failure is `Unwritable`.
10. It keeps this collection in memory as the `Started` collection of the mode. Nothing is left unsaved.

The API codes of `CollectionCopyError`:

| Error | Code |
|---|---|
| `NotFound` | [`COLLECTION_COPY_NOT_FOUND`](api.md#collection-copy-not-found) (404) |
| `Unreadable` | [`COLLECTION_COPY_UNREADABLE`](api.md#collection-copy-unreadable) (409) |
| `BackupRunning` | [`BACKUP_RUNNING`](api.md#backup-running) (409) |
| `BackupDeletionRunning` | [`BACKUP_DELETION_RUNNING`](api.md#backup-deletion-running) (409) |
| `DataImportRunning` | [`DATA_IMPORT_RUNNING`](api.md#data-import-running) (409) |
| `CollectionRestoreRunning` | [`COLLECTION_RESTORE_RUNNING`](api.md#collection-restore-running) (409) |
| `DatedChoiceRequired` | [`DATED_COLLECTION_CHOICE_REQUIRED`](api.md#dated-collection-choice-required) (409) |
| `NotSetAside`, `DatedNotSetAside`, `Unwritable`, `TrophiesUnreadable` and `Store` | [`IO_ERROR`](api.md#io-error) (500), each with its own message |

Logs (category `collection`):

| Level | Line |
|---|---|
| `INFO` | `Collection of <mode> restored from the backup <day>: <before> before, <n> finds after; the collection replaced set aside in <path>` (or `; no collection replaced`); `<before>` is `<n> finds`, `not started` or `unreadable` |
| `INFO` | `Restore of the collection of <mode> from the backup <day> refused: it does not hold the collection` / `refused: the collection kept in it cannot be read: <reason>` / `refused: a backup is running` / `refused: a backup deletion is running` / `refused: an import of the data is running` / `refused: a restore of the collection is running` |
| `ERROR` | `Restore of the collection of <mode> from the backup <day> failed: the current collection cannot be set aside in <path>: <error>` / `failed: the dated collection in progress cannot be set aside in <path>: <error>` / `failed: the trophies cannot be written: <error>` / `failed: the dated collection cannot be written: <error>` / `failed: the dated collection in progress cannot be deleted: <error>` / `failed: the collection cannot be written: <error>` |
| `INFO` | `Restore of the collection of <mode> from the backup <day> refused: the backup holds another dated collection than the one in progress: a choice is required` / `refused: the trophies of the mode cannot be read: <reason>` |
| `WARN` | `The dated collection kept in the backup <day> cannot be read, it is not put back for <mode>: <reason>` / `The trophies kept in the backup <day> cannot be read, none is added to those of <mode>: <reason>` |
| `INFO` | `Trophies of <mode> restored from the backup <day>: <n> added` |
| `INFO` | by `log_dated_outcome`, `<from>` being `the backup <day>`, first when the one in progress is won: `Dated collection of <mode> in progress ended: a trophy of <from> has its start date; the one in progress set aside in <path>` (or `; nothing set aside`); then `Dated collection of <mode> put back from <from>` / `Dated collection of <mode> replaced by the one of <from>; the one in progress set aside in <path>` (or `; nothing set aside`) / `Dated collection of <mode> in progress kept, as the user chose: the one of <from> is not put back` / `Dated collection of <from> not put back for <mode>: a trophy has its start date` |

Tests:

| File | What it checks |
|---|---|
| `d2r-app` `collection/backup_copies/tests.rs` | the list of the backups of the collection (readable, unreadable, a folder without the collection, its dated collection and trophies), each refusal and failure of the restore with its log, the restore with the file set aside or without a file, the collection in memory replaced |
| `d2r-app` `collection/backup_copies/dated_tests.rs` | each case of the dated collection and the trophies of a restore: put back, choice required, kept, replaced, same start date, already a trophy, unreadable copies (the rest restored, the one in progress untouched), trophies of the mode unreadable, the one in progress won by a trophy of the backup (removed, or replaced without a question), set-aside, writes and deletion that fail |
| `d2r-app` `collection/dated_restore.rs` | `decide` on each row of its table, what a `DatedDecision` sets aside, writes and removes, `merged_trophies`, `log_dated_outcome` and the reading of `DatedChoice` |
| `d2r-app` `facade/tests/dated_collections.rs` | a dated collection restored or imported held at once; an import that follows the choice; a dated collection not written not read again; a dated collection won by a trophy restored or imported forgotten, not brought back by the scans, and a new one started; no start nor deletion while a backup, a restore or an import runs |
| `d2r-app` `backup/copies.rs` | the dated folders of a mode, newest first |
| `d2r-app` `facade/tests/collection_commands.rs` | the backups of the collection of the mode shown, listed; a restored collection, shown at once and recorded into by the next scan; only a readable backup of the mode shown restored; no restore while a backup runs; no deletion of a backup and no other restore while a collection is restored |
| `d2r-app` `facade/tests/restore_commands.rs` | no restore while a backup is deleted |
| `d2r-app` `facade/tests/data_commands.rs` | no restore of the collection and no deletion of a backup while an import writes; no import while the collection is restored or a backup is deleted |
| `d2r-infra` `json_collection_store.rs` | the file of a collection set aside as it is, readable or not, never over an existing file; a file that cannot be read or a folder that cannot be created leave nothing set aside |
| golden files `collection-copies-none`, `error-collection-restore-*` | the list and two refusals through the assembled application |

#### Dated collection and trophies of a backup

`collection::dated_restore` holds the rules shared by the restore of a backup of the collection (`restore_copy`, steps 2 to 8 above) and the import of the data (`DataImport::plan`, see [Export and import of the data](#export-and-import-of-the-data)).

`merged_trophies(kept, brought)` adds each trophy brought when no trophy kept has its start date. Then it sorts the list by start date.

`decide(brought, in progress, trophies, brought trophies, choice)` returns a `DatedDecision` or `ChoiceRequired`. `brought` and `in progress` are `LoadedDatedCollection`s. `trophies` are those of the mode merged with those brought. `brought trophies` are those of the backup or the zip alone.

`DatedDecision` holds two facts:

| Field | Meaning |
|---|---|
| `outcome` | what becomes of the dated collection brought (`DatedOutcome`) |
| `won_as_trophy` | the one in progress is `Kept` and one of the brought trophies has its start date |

What `decide` gives, the first row that matches:

| Brought | In progress | `won_as_trophy` | Trophies | Outcome |
|---|---|---|---|---|
| `Absent` | any | as computed | any | `None` |
| `Unreadable` | any | as computed | any | `Unreadable` |
| `Kept` | any | as computed | one with its start date | `AlreadyTrophy` |
| `Kept` | `Kept` | true | none with its start date | `Restored`, without a choice |
| `Kept` | `Absent` | false | none with its start date | `Restored` |
| `Kept` | `Kept`, same start date | false | none with its start date | `Replaced` |
| `Kept` | `Kept` with another start date, or `Unreadable` | false | none with its start date | `Kept` or `Replaced` as chosen; `ChoiceRequired` without a choice |

What the restore and the import do with a `DatedDecision`:

| Method | True when | Effect |
|---|---|---|
| `sets_aside` | `won_as_trophy`, or `Replaced` | the one in progress is set aside first |
| `puts_back` | `Restored` or `Replaced` | the one brought is written |
| `removes` | `won_as_trophy` and not `puts_back` | the one in progress is deleted, after the trophies are written |

- An `Unreadable` dated collection in progress has no start date: `won_as_trophy` is always false for it.
- A trophy already kept by the mode never sets `won_as_trophy`: only a trophy brought does.
- `DatedChoice` is read from a request in lower case: `keep` or `replace`.
- `log_dated_outcome(mode, from, decision, set_aside)` logs at `INFO`: first the end of the one in progress when `won_as_trophy`, then the outcome. `None` and `Unreadable` log no outcome line.
- `DatedOutcome` is in `collection/collection_dto.rs`, as the answers of the restore and of the import give it. `won_as_trophy` is `datedWonAsTrophy` of `CollectionRestored`, `wonAsTrophy` of `DatedImported` and `currentWonAsTrophy` of `ImportedDatedCollection`.

