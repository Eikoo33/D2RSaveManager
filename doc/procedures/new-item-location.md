# New item location (storage place)

[← Index](../../llm.md)

This manual procedure applies when a patch or an expansion of Diablo II: Resurrected adds a **place where an item can lie**:

- more shared stash tabs;
- a new kind of stash tab;
- a bigger grid (inventory, personal stash, Horadric Cube, shared stash tab);
- a new equipment slot;
- a new storage page in a character;
- a new section (item list) in a `.d2s` (character save) or a `.d2i` (shared stash save).

### Symptoms today

| Case | Symptom |
|---|---|
| More normal tabs | nothing at all: they just show |
| Items of an unknown tab type | items missing from the lists, with no error |
| Unknown storage page | items listed under **Other** |
| Unknown slot | an equipped item missing from the equipment doll, and named only "Equipped — ?" |
| Position past the known grid size | an item drawn outside its grid |
| A new section inserted before a known one | an unreadable save (`Item section expected (JM)`, `… section not found`) |

### Related procedures

[game-data-update.md](game-data-update.md) holds the general steps of a patch:

- spot the problem in the Scans tab and the log;
- work on a copy;
- get the new tables.

This file covers what is specific to locations.

The other procedures for game changes:

- [new-item-type.md](new-item-type.md);
- [new-item-quality-or-field.md](new-item-quality-or-field.md);
- [new-class-or-skills.md](new-class-or-skills.md);
- [new-save-format.md](new-save-format.md): a change of the item layout itself, of the header or of the version;
- [new-language.md](new-language.md).

## The cases covered

| Case | Example | Save format change? | Code change? |
|---|---|---|---|
| **A. More normal tabs** in a shared stash | 7 tabs instead of 5 | No: a `.d2i` is a sequence of tabs read until the data ends | Usually none; check the front end |
| **B. A new kind of stash tab** | a new value of the byte at offset 20 of a tab header (today 0 normal, 1 materials, 2 chronicle) | No: a new value of an existing byte | Yes: backend and front end |
| **C. A bigger grid** | inventory 10 × 5, cube 4 × 4, tab 12 × 10 | No, as long as a column and a row fit in 4 bits (0 to 15) | Yes: grid sizes, in the backend **and** in four places of the front end |
| **D. A new equipment slot** | a slot 13 | No while the slot fits in 4 bits (13 to 15); otherwise see [new-save-format.md](new-save-format.md) | Yes: every layer |
| **E. A new storage page** of a character | a new grid saved as page 1, 2, 5 or 6 | No while the page fits in 3 bits (the file saves page + 1, so pages 0 to 6) | Yes: every layer |
| **F. A new section / item list** | a new item list in the `.d2s`, a non-tab block in the `.d2i` | Yes: the layout of the file | Yes: `d2r-save` first, then every layer; read [new-save-format.md](new-save-format.md) too |

## How a location is represented today, end to end

Read these tables before any case. Each row is a place to look at, and most cases touch several rows.

The markers of a `.d2s` named below:

| Marker | What it starts |
|---|---|
| `JM` | an item list, followed by a 16-bit count of items |
| `jf` | the mercenary section |
| `kf` | the iron golem section |

### `d2r-save`: reading and writing the save

| File (`backend/crates/d2r-save/src/`) | Name | What it does |
|---|---|---|
| `item.rs` | `Mode` | the 3-bit mode of an item: 0 stored, 1 equipped, 2 belt, 3 ground, 4 cursor, 5 to 7 `Other(n)` |
| `item.rs` | `read_position` | reads the mode, then body location (4 bits), column (4 bits), row (4 bits), page + 1 (3 bits). On the ground, it reads two 16-bit coordinates instead |
| `item.rs` | `Item.body_location`, `x`, `y`, `page: Option<u8>` | the position kept in the read item |
| `character.rs` | `read_d2s`, `read_items` | read the item lists of a `.d2s`, in this order (see below) |
| `character.rs` | `Character.items`, `item_list`, `corpse_items`, `merc_items`, `merc_item_list`, `golem_items`, `item_error` | the lists read, their byte spans, and the error that stopped the reading |
| `character.rs` | `expect_marker` | checks the marker of a section |
| `error.rs` | `Section` | names the section whose marker is missing |
| `stash.rs` | `read_d2i` | reads the tabs of a `.d2i`, each behind a 64-byte header (see below) |
| `stash.rs` | `TabKind` | the type of a tab: `Normal`, `Materials`, `Chronicle`, `Unknown(u8)` |
| `stash.rs` | `StashTab` | one tab read: kind, gold, items, and the finds of a Chronicle tab (`chronicle`) |
| `chronicle.rs` | `read_chronicle` | reads the body of a Chronicle tab instead of an item list (layout: [The Chronicle tab](../technical/architecture.md#the-chronicle-tab)) |
| `item_position.rs` | `StoragePage` | the grids an item can be written to: `Inventory` page 0, `Cube` 3, `Stash` 4 |
| `item_position.rs` | `Placement` | where an item is written: `Stored { page, x, y }` or `Equipped { slot }` |
| `item_position.rs` | `Placement::in_file` | the slot of the file for a hand given by tab |
| `weapon_set.rs` | `WeaponSet::exchange_hands` | exchanges the slots 4 / 11 and 5 / 12 between the file and [the tabs of the game](../functional/calculation-engine.md#the-two-tabs-of-weapons) |
| `item_position.rs` | `position_fields` | values and widths of the position fields to write |
| `item_position.rs` | `LAST_CELL` | the last column or row that fits in 4 bits: 15 |
| `item_position.rs` | `SLOTS` | the slots that can be written: `1..=12` |
| `item_position.rs` | `place_item` | rewrites only the position bits of an item |
| `graft.rs` | `ListKind::Character`, `ListKind::Mercenary` | cut / insert / move an item in a list of a `.d2s` |
| `stash_graft.rs` | `read_tab` | the same in a tab of a `.d2i`. It refuses any `TabKind` but a normal tab |

The item lists of a `.d2s`, in the order read by `read_items`:

1. character (`JM`);
2. corpses (`JM` + count, then 12 bytes + a list per corpse);
3. mercenary (`jf`, expansion only, a list if it has one);
4. iron golem (`kf` + a flag byte + one item).

The 64-byte header of a `.d2i` tab:

| Offset | Field |
|---|---|
| — | signature |
| — | format |
| 8 | version |
| 12 | gold |
| 16 | size (`TAB_SIZE_OFFSET`) |
| 18 | season |
| 20 | type (`TabKind`) |

### `d2r-core`: locations, grids, slots

| File (`backend/crates/d2r-core/`) | Name | What it does |
|---|---|---|
| `src/scan_labels.rs` | `Location` | the enum the API serializes as its location key |
| `src/scan_labels.rs` | `Location::key`, `Location::label` | the API key and the translated label of a location |
| `src/scan_labels.rs` | `BODY_SLOTS`, `slot_name` | the slot keys, in slot order, and the name of a slot |
| `src/scan_labels.rs` | `character_location` | the location of an item of a character, from its mode and page |
| `src/scan_labels.rs` | `materials_location` | the special tab (runes, gems, materials) of a stack of the materials tab |
| `src/placement.rs` | `Grid` | grid sizes: `INVENTORY` 10 × 4, `PERSONAL_STASH` 10 × 10, `CUBE` 3 × 4, `SHARED_STASH_TAB` 10 × 10 |
| `src/placement.rs` | `check_cell` | whether an item fits with its top left corner on a cell |
| `src/placement.rs` | `first_free_cell` | the first cell where an item fits, in the game's order |
| `src/placement/packing.rs` | — | the bounded search of a place for a series |
| `src/placement/occupancy.rs` | `character_occupancy` | the grid of a location of a character, and its taken cells |
| `src/placement/occupancy.rs` | `stash_occupancy` | the same for `StashTab(n)`: the n-th normal tab |
| `src/placement/occupancy.rs` | `has_cube` | whether the character has a Horadric Cube in its inventory or personal stash, so that its cube is a grid |
| `src/placement/equipment.rs` | `Slot`, `Slot::ALL` | the 12 slots, 1 to 12. The hands are numbered by tab of the game: 4 and 5 for the tab I, 11 and 12 for the tab II |
| `src/placement/equipment.rs` | `Slot::code` | the body location code of the slot (see below) |
| `src/placement/equipment.rs` | `accepted_slot_numbers` | the slots that accept an item type, sent as `DescribedItem.equipSlots` |
| `src/placement/equipment.rs` | `check_equip`, `first_free_slot` | whether a slot takes an item, and the first free slot that does; also the mercenary slots |
| `src/placement/attributes.rs` | `worn_in_use` | which equipped items are active: slots 1 to 3, 6 to 10, and the hands of the weapon set |
| `src/placement/attributes.rs` | `charm_of_the_inventory` | an inventory charm is active when `page == Some(0)` |
| `src/statistics/` | — | the statistics of a wearer, from its active items |
| `src/statistics/damage.rs` | `HANDS` | the hand slots read for the damage |
| `src/move_buffer.rs` | `ItemList` | the list a buffer reference points to: `Character`, `Mercenary`, `StashTab(index)` |
| `translations/en.json`, `fr.json` | `location.*`, `location.slot.*`, `error.read.missingSection.*` | the labels of locations and slots, and the texts of a missing section |

The body location codes come from the columns `BodyLoc1` and `BodyLoc2` of `itemtypes.txt`. This game table lists the item types. Its two columns give the two body places where an item type can be equipped. The codes are:

| Code | Slot |
|---|---|
| `head` | head |
| `neck` | neck |
| `tors` | torso |
| `rarm` / `larm` | right / left hand of the two weapon sets |
| `rrin` / `lrin` | right / left ring |
| `belt` | belt |
| `feet` | feet |
| `glov` | gloves |

### `d2r-app`: scan and move

| File (`backend/crates/d2r-app/src/`) | Name | What it does |
|---|---|---|
| `scan/character_scan.rs` | `readable` | locates each item of a character, then numbers the items in that order. The character's own items go through `character_location`. The mercenary, corpse and golem lists go through `fixed(...)`: every item of the list gets one location |
| `scan/character_scan.rs` | `is_grid` | whether a location is a grid of a character (inventory, personal stash, cube) |
| `scan/character_scan.rs` | — | the hidden items of the grids and of the equipment |
| `scan/stash_scan.rs` | `readable` | normal tabs → `StashTab(n)`. Materials tab → stacks in `StashRunes` / `StashGems` / `StashMaterials`. Chronicle tab → kept apart in `ScannedStash.chronicle`, for the collection. Unknown tabs → skipped |
| `scan/stash_scan.rs` | `StashInfo.normal_tabs`, `materials_tab`, `tab_count` | the tabs a stash has |
| `scan/mode_entries.rs` | `ModeEntries::add_character`, `ModeEntries::add_stash` | collect the catalogue keys of the items of a character (its four lists) and of a shared stash, for the collection of a mode not shown. They do not describe the items. In a stash, an item of a normal tab counts one, a stack of the materials tab counts its quantity, the chronicle tab is kept and unknown tabs are skipped |
| `scan/item_identities.rs` | `ItemIdentities::add_character`, `ItemIdentities::add_stash` | collect the identity of every complete item of a character and of a shared stash, for the dated collection of its mode. They walk `character_items` and `stash_items`, so a new list added there is taken |
| `scan.rs` | `position` | the `x` / `y` of a record: `(body_location, 0)` when equipped, else `(x, y)` |
| `scan.rs` | `occupied_cells` | the cells of its grid taken by an item |
| `scan.rs` | `Owner::record` | builds the record of an item of an owner |
| `scan/numbered_items.rs` | `Origin` | the list an item numbered by the scan comes from |
| `scan/numbered_items.rs` | `character_items`, `stash_items` | number the items with the **same numbering as the scan**. Item ids rest on this numbering |
| `item_move/save_items.rs` | `movable` | where an item may leave from |
| `spare/spare_items.rs` | `place` | whether a copy is worn, a charm that acts, stored, or left out of the [spare copies](../technical/rules-implementation.md#spare-copies) |
| `spare/spare_items.rs` | `cells` | the cells a spare copy takes in a grid: none in the locations where an item is worn |
| `scan/numbered_items.rs` | `NumberedItem::listed` | where the scan lists the item, and its cell or slot |
| `item_move/move_request.rs` | `place_kind` | the API keys a move can target: `inventory`, `stash`, `cube`, `equipped`, `mercenary`, `stash-tab-<n>` |
| `item_move/move_service.rs` | `Target`, `check_target` | where the item goes, and whether the receiver takes it there |
| `item_move/move_service.rs` | `grid_location` | the location of a grid page of a character |
| `item_move/move_service.rs` | `place_in_grid`, `place_in_tab` | the cell where an item goes in a grid of a character / in a normal tab |
| `item_move/move_service.rs` | `normal_tab` | the normal tab number `n` (from 1) of a shared stash |
| `item_move/move_service.rs` | `Save::place` | the simulated save of a series (page numbers again) |
| `item_move/move_service.rs` | `ItemList`, `Receiving` | a list of a file, and the list that receives the item |
| `item_move/move_service.rs` | `lists_of`, `tabs_of` | where the items of each list / each tab lie |
| `item_move/move_service.rs` | `verify_rewrite`, `verify_stash_rewrite` | refuse a rewritten file unless it reads back with exactly the expected items |
| `item_move/move_service.rs` | `RefusedSource` | a place an item cannot be moved from |
| `item_move/reference_key.rs`, `buffer.rs` | — | the buffer reference key: `…|character|…`, `mercenary`, `tab<index>` |
| `error_messages.rs`, `item_move/move_error_reports.rs` | — | the texts of `Section`, of `RefusedSource`, of `InvalidMoveRequest::Place` / `Slot` |
| `scan/items_dto.rs` | `ItemRecord.location`, `location_label`, `x`, `y` | the location fields served by the API |
| `scan/saves_dto.rs` | `StashInfo`, `CharacterDetail.hidden_cells`, `hidden_items`; `OccupiedCells` | the tabs of a stash, and the hidden cells and items of a character |

### `d2r-infra` and the contract

| File | Name | What it does |
|---|---|---|
| `backend/crates/d2r-infra/src/json_move_buffer_store.rs` | `list` | the list of a reference in `move-buffer-<mode>.json`: `character`, `mercenary`, or `stashTab` + `tab` |
| `doc/technical/openapi.yaml` = `backend/testdata/openapi.yaml` | `ItemLocation` | the location keys: an enum + the pattern `^stash-tab-[1-9][0-9]*$` |
| same | `OccupiedCells.location` | the location of hidden cells |
| same | `MoveDestination.place`, `slot` | the destination of a move (`slot` maximum 12), the same in the series item |

### Front end

| File (`frontend/src/`) | Name | What it does |
|---|---|---|
| `api.ts` | `location: string` | the location of an item (no union type) |
| `api.ts` | `StashInfo.normalTabs`, `materialsTab`, `tabCount` | the tabs of a stash |
| `ownerLabel.ts` | `locationLabel(location, x)` | the label of a location: `stash-tab-<n>` → `stash.tabN`; `stash-*` → `stash.*`; `equipped` → `group.equipped` + slot name; anything else → `group.<location>` |
| `dollSlots.ts` | `SLOTS` | the character doll: 8 × 7 cells, slot numbers per weapon set |
| `dollSlots.ts` | `MERC_SLOTS` | the mercenary doll: 6 × 5 |
| `components/common/item-layout/CharacterLayout.vue` | `grid(...)` calls | the character layout: equipment doll, mercenary doll, grids `inventory` 10 × 4, `cube` 3 × 4, `stash` 10 × 10 |
| `ownerLabel.ts` | `slotName(slot)` | the name of an equipment slot, from `SLOTS` |
| `itemPlace.ts` | `itemPlace(record)`, `GRID` | the place written on a row of the Items tab of a sheet: the slot of a worn item, the column and the row of an item in a grid, nothing elsewhere. `GRID` lists the locations that are grids |
| `components/common/item-list/SheetItems.vue` | `ORDER` | the groups of the item list of a character: `equipped`, `mercenary`, `inventory`, `belt`, `cube`, `stash`, `corpse`, `golem`, `cursor`, `other` |
| `components/stash/StashDetail.vue` | `STACK_TABS` | the runes / gems / materials tabs and their locations. The key of a tab is also its i18n key, `stash.<key>` |
| `components/stash/StashDetail.vue` | `tabs`, `places`, `placeOrder` | the tabs of the sheet, the groups of its Items tab, and the order of these groups |
| `components/stash/StashStacks.vue` | `stackOrder`, `subgroupOf` | the order of the stacks (runes, gems, materials), and the sub-group of a stack |
| `components/transfer/move/StashTabs.vue` | `tabs` | Transfer tab: the bar of the tabs of a stash. Overview comes first, then the normal tabs |
| `components/common/item-layout/StashGrids.vue` | `tabs` | Transfer tab and Overview of the stash sheet: the grids of the normal tabs of a stash, all together or one alone. A character goes through `CharacterLayout` |
| `components/common/item-layout/StashGrids.vue` | its style | the sizes of these grids, written for 10 columns |
| `components/common/item-move/ItemMoveDialog.vue` | `GRID_SIZES` | `inventory` 10 × 4, `stash` 10 × 10, `cube` 3 × 4, anything else 10 × 10 |
| `components/common/item-move/ItemMoveDialog.vue` | `places` | the destinations offered |
| `components/common/item-layout/ItemGrid.vue` | `cols`, `rows` | draws a grid |
| `components/common/item-layout/EquipmentDoll.vue` | `slots` | draws a doll |
| `freeSpace.ts` | `GRIDS` | free room of a character (sheet of a mule, Transfer tab, tab Mules of the overlay): `inventory` 10 × 4, `stash` 10 × 10 |
| `components/overlay/OverlayRooms.vue`, `OverlayRoomRow.vue`, `OverlayRoomGrid.vue` | their columns and the names of the grids | the two grids of a mule in the overlay: one column each, `inventory` then `stash` |
| `freeSpace.ts` | `STASH_COLS` / `STASH_ROWS` | the size of a normal tab of a stash, 10 × 10 |
| `freeSpace.ts` | `stashSpace` | the normal tabs of a stash, with their free cells. `StashTabs.vue` and `StashGrids.vue` read their tabs from it |
| `selection.ts` | `PICKABLE` | the locations an item can be picked from |
| `locales/en.ts`, `fr.ts` | `group.*`, `stash.tabN`, `stash.runes` / `gems` / `materials`, `layout.slot.*`, `layout.inventory`, `layout.stash` | the texts of locations and slots |

### Three facts that shape every case

1. **The page numbers 0 / 3 / 4 are written in three places.** The three must stay in step:
   - `character_location` (`scan_labels.rs`, reading);
   - `position_fields` (`item_position.rs`, writing);
   - `Save::place` (`move_service.rs`, the simulated save of a series).
2. **The scan and the move number the items in two separate loops.** The two loops must give the same numbers:
   - on one side, `character_scan::readable` / `stash_scan::readable`;
   - on the other side, `numbered_items::character_items` / `stash_items`, and `scan/snapshot.rs` `identifiers`, built on them. `identifiers` gives the game identifiers of the items in the order of their numbers, for the item keys.

   A compact item (rune, gem, potion…) is named `<owner>#<n>` by that number. If the two loops disagree, the move takes the wrong item.
3. **The grid sizes are written once in the backend** (`d2r-core` `placement::Grid`) **and four times in the front end**. The API sends no grid size. The four front-end places:
   - `CharacterLayout.vue`;
   - `ItemMoveDialog.vue` `GRID_SIZES`;
   - `freeSpace.ts` `GRIDS`, and `STASH_COLS` / `STASH_ROWS`;
   - `StashGrids.vue`, whose style is written for 10 columns.

```mermaid
flowchart LR
  save[".d2s / .d2i"] --> scan["scan: character_scan / stash_scan readable"]
  save --> move["move: numbered_items character_items / stash_items"]
  scan --> n1["item numbers of the scan"]
  move --> n2["item numbers of the move"]
  n1 -. must be equal .- n2
```

## What happens today with an unknown location

This section comes from reading the code, not from a run. [api.md](../technical/api.md) details the API codes named below:

| Code | Meaning |
|---|---|
| [`SOURCE_NOT_ALLOWED`](../technical/api.md#source-not-allowed) | the move does not take the item from where it lies |
| [`CELL_REFUSED`](../technical/api.md#cell-refused) | the item does not fit on that cell |
| [`MOVE_FAILED`](../technical/api.md#move-failed) | the write or its read-back failed, files left as they were |
| [`BAD_REQUEST`](../technical/api.md#bad-request) | invalid request |
| [`NOT_FOUND`](../technical/api.md#not-found) | unknown item, owner or tab |

### Tab type byte other than 0, 1, 2

Backend:

- `TabKind::from_byte` gives `Unknown(byte)` (`d2r-save/src/stash.rs`).
- `read_d2i` still reads its item list (`stash.rs`). Only a chronicle tab is read another way, as a Chronicle.
- The scan adds its gold (`d2r-app/src/scan/stash_scan.rs`, `readable`), then skips it (`stash_scan.rs`). Its items are **neither listed, numbered nor counted**.
- `StashInfo.error` does not report a read error of its list: the `continue` skips it.
- `numbered_items::stash_items` skips it too (`d2r-app/src/scan/numbered_items.rs`), so numbering stays consistent.
- A move into or out of the same stash still verifies every tab after the graft. If that tab's list does not read back without error, every move of that stash is refused ([`MOVE_FAILED`](../technical/api.md#move-failed), `move_service.rs`, `verify_stash_rewrite`).

Front end: nothing shown. `tabCount` and `normalTabs` do not count it.

### Storage page other than 0, 3, 4 (stored item)

Backend:

- `character_location` gives `Location::Other` (`d2r-core/src/scan_labels.rs`), label "Other".
- `movable` refuses it (`RefusedSource::Elsewhere`, `item_move/save_items.rs`, API [`SOURCE_NOT_ALLOWED`](../technical/api.md#source-not-allowed)).
- Its cells take no room in any grid: `character_occupancy` filters by location.

Front end:

- listed in the **Other** group of the character sheet (`SheetItems.vue` `ORDER`);
- not drawn in the layout;
- not pickable (`selection.ts` `PICKABLE`).

### Mode 5 to 7 (`Mode::Other`)

Backend:

- `character_location` locates it by its page, like a stored item (`scan_labels.rs`).
- `movable` refuses it by its mode (`RefusedSource::Mode`, `item_move/save_items.rs`).

Front end: as above for its location.

### Equipped on a slot 13 to 15 (fits the 4 bits)

Backend:

- `Location::Equipped(13)`, and `x` = 13 (`scan.rs` `position`).
- Label `Equipped — ?`: `slot_name` returns `?` (`scan_labels.rs`).
- Not active: `worn_in_use` only takes slots 1 to 3, 6 to 10 and the hands (`d2r-core/src/placement/attributes.rs`). Its stats count in no statistic.
- It can leave: `movable` accepts any equipped item.
- No move can target it:
  - `Slot::from_number` refuses it (`move_request.rs`, [`BAD_REQUEST`](../technical/api.md#bad-request), text `error.itemMove.request.slot`);
  - `place_item` refuses it (`item_position.rs`);
  - the contract has `maximum: 12`.

Front end:

- listed in the **Equipment** group, named "Equipment" without a slot (`ownerLabel.ts`);
- **not drawn** on the doll: `EquipmentDoll.vue` `slotItem` finds no slot with this number;
- for a mercenary, the layout shows the full doll instead of the 4-slot one (`CharacterLayout.vue`, `mercFullDoll`). The item is still not drawn.

### Column or row past the known grid (e.g. inventory x = 12)

Backend:

- Listed at its place, no error.
- `Rect` (`placement.rs`) is the rectangle of cells an item takes, as read from the save. It may overflow the grid ("damaged save"). The cells it covers inside the grid count as taken.
- It can be moved.
- A move to a cell past the grid is refused: `check_cell` → [`CELL_REFUSED`](../technical/api.md#cell-refused), text `error.itemMove.cell.outsideGrid`.
- Any value over 15 is refused by `place_item` (`LAST_CELL`).

Front end:

- `ItemGrid.vue` places the tile with `grid-column: x+1 / span w`. CSS Grid then creates implicit columns or rows, so the tile is drawn outside the frame of the grid. This was not checked visually.
- `freeSpace.ts` clamps to the grid.

### A new `location` key sent by the backend

This happens after case B, D, E or F if the front end is not updated. The backend side does not apply.

Front end:

- `locationLabel` shows the raw i18n key `group.<key>` (`ownerLabel.ts`): `translate` falls back to the key (`i18n.ts`).
- The character sheet **drops the item silently**: `groups` keeps only the keys of `ORDER` (`SheetItems.vue`).
- The stash sheet shows the item in the Items tab (`places` of `StashDetail.vue`). Each unknown location has its own group, after the normal tabs. The name of the group is the label the backend sends. The row of the item gives no column and no row. No grid of the Overview draws the item.

### A new section inserted before a known one in a `.d2s`

Backend:

- The marker read is wrong: `MissingSection` (quests, waypoints, NPCs, stats, skills, corpses, mercenary), or `ItemListExpected` for the item list.
- The file is unreadable, or its items fail (`item_error`).
- Every graft refuses a file with `item_error` (`GraftError::UnreadableItems`).

Front end: error of the file in the Scans tab.

### A new section after the iron golem in a `.d2s`, or data after the last tab of a `.d2i` that does not start with the signature

Backend:

- Ignored silently: `read_items` stops after the golem.
- `read_d2i` stops at the first block without the signature or with a size 0 (`stash.rs`, `read_d2i`).
- The graft keeps these bytes as they are: it only splices inside a list.
- The `.d2s` size and checksum are recomputed over the whole file.

Front end: nothing shown.

### More normal tabs

Backend:

- Read and numbered `stash-tab-1` … `stash-tab-n`, with no limit.
- The preview refuses a destination `stash-tab-n` beyond the stash (`ItemMoveError::NoSuchTab`, [`NOT_FOUND`](../technical/api.md#not-found), text `error.itemMove.noSuchTab`).

Front end:

- `StashTabs`, `StashGrids` and `ItemMoveDialog` build their tabs from `normalTabs`. All the tabs show.
- The Overview of the stash sheet has more rows of grids: check it.

### A second materials tab

Backend:

- Both are read.
- Their stacks all go to `stash-runes` / `stash-gems` / `stash-materials` (`materials_location`, `scan_labels.rs`). Any category other than rune and gem is "materials".
- `tab_count` adds 3 once.

Front end: the three special tabs show them merged.

## Procedure

Before any case:

1. Work on a branch `feature/<short-name>` (`CLAUDE.md`, "One branch per feature").
2. Use a test copy of a save made by the new game version. It goes into `backend/testdata/saves/` only with the user's approval.
3. Start each step with its failing test (red → green → refactor, 100 % line and branch coverage).
4. Do the steps of a case in this order: `d2r-game-data` when a game table changes, `d2r-save`, `d2r-core`, `d2r-app`, `d2r-infra`, `d2r-http` and the contract, then the front end, then the documents.

```mermaid
flowchart LR
  t["d2r-game-data, if a table changes"] --> s[d2r-save] --> c[d2r-core] --> a[d2r-app] --> i[d2r-infra] --> h["d2r-http + contract"] --> f[front end] --> d[documents]
```

### 0. Identify the change on a copy

1. Make a save in the game with an item in the new place. Copy it to a temporary folder (never touch the real saves).
2. Compare it with a save from before the patch:
   - for a `.d2i`: dump each tab header. A header is 64 bytes: offset 20 is the type, offset 16 the size, offset 8 the version. Check whether a new type byte or a new non-tab block appears;
   - for a `.d2s`: run `read_d2s` in a throw-away test to find the item in the parse golden file format. Once the test exists, you can compare the `parse/` output of the new save instead. Read the item's `mode`, `body_location`, `x`, `y`, `page`.
3. Decide the case (table above). If the 4-bit column / row / slot or the 3-bit page do not hold the new values, the item layout changed. Follow [new-save-format.md](new-save-format.md) first.

### Case A: more normal tabs

1. **Backend**: nothing to change.
   - Add a test only if a save with more tabs is approved as a reference save.
   - In `backend/crates/d2r-app/src/scan/stash_scan.rs`, the test `the_normal_tabs_are_numbered_without_the_chronicle_nor_an_unknown_tab_and_the_gold_of_all_tabs_is_summed` already covers numbering. Extend it with more tabs only if the game numbers them differently (e.g. separate pages).
2. **Front end**: check with the new number of tabs:
   - `StashDetail.vue`: the groups of the Items tab, in the order of the tabs;
   - `StashTabs.vue`: Transfer tab, the bar of the tabs. Each normal tab shows its number of free cells. Overview shows no number;
   - `StashGrids.vue`: Transfer tab and Overview of the stash sheet, the 10 × 10 grids. Check that the overview still shows them all. It has three grids per row, two when its container is under 524 px, one under 348 px;
   - `ItemMoveDialog.vue`: the `places` select.

   A layout change starts with a `StashDetail.test.ts` / `StashTabs.test.ts` / `StashGrids.test.ts` test. The sizes of the overview are checked in `style.test.ts`. Record it in `ui-design.md`.
3. **Documents**:
   - `functional-specification.md` (`EF-COF-*`), if a number of tabs is written there;
   - the user guide, if the screenshots of the stash change.

### Case B: a new kind of stash tab

First ask the user, and record the answers in `business-rules.md`:

- does the new tab hold items on a grid (like a normal tab) or stacks (like the materials tab)?
- are its items listed, counted, movable?
- can it receive items?
- how does the game number it?

1. **`d2r-save`** (`backend/crates/d2r-save/src/stash.rs`):
   1. Test first, in the `tests` module of `stash.rs`:
      - extend `the_type_of_a_tab_comes_from_its_header_byte` and `a_tab_type_gives_back_its_header_byte` with the new byte;
      - add a `read_d2i` test with a tab of the new kind (helper `tab(kind, gold, content)`), asserting its `items`, `item_list` and `error`.
   2. Add a variant to `TabKind`, and its arm in `from_byte` (byte → kind) and `byte` (kind → byte):
      ```rust
      /// <what the game calls it>.
      Relics,
      // from_byte: 3 => Self::Relics,   byte: Self::Relics => 3,
      ```
   3. If the tab has no item list, give it its own branch in `read_d2i`. That branch reads nothing, or the tab's own content. `Chronicle` works this way: its branch of `read_d2i` reads its body with `chronicle::read_chronicle`.
   4. If it may give or receive items: `stash_graft::read_tab` refuses every kind but `Normal` (`stash_graft.rs`). Widen it. Extend `backend/crates/d2r-save/tests/stash_graft.rs` with a graft into and out of the new tab, the size of the tab corrected.
   5. The `parse/ModernSharedStashSoftCoreV2.d2i.json` golden file writes the type as a number: nothing changes unless a reference save holds the new tab.
2. **`d2r-core`** (`backend/crates/d2r-core/src/scan_labels.rs`):
   1. Test first in its `tests` module: the key and the label of the new location in `Language::En` and `Fr`.
   2. Add a `Location` variant (e.g. `StashRelics` for a single tab, or `StashRelicTab(u32)` for numbered ones), its arm in `key` and in `label`. The key starts with `stash-`: the front end relies on it (see step 6).
   3. Add the label to `backend/crates/d2r-core/translations/en.json` **and** `fr.json` (`location.stashRelics`, keys sorted). The tests of `d2r_core::translations` check the parity, and that each key is used as a literal in `crates/*/src`.
   4. If the tab is a grid that receives items:
      - add a `Grid` constant in `placement.rs`;
      - add an arm in `placement/occupancy.rs` `stash_occupancy`, with a test in its `tests` module. That module already builds `tab(TabKind::Unknown(7), …)`.
3. **`d2r-app`**:
   1. `scan/stash_scan.rs` `readable`: a new arm of `match tab.kind`, with its own numbering if needed. Today, `TabKind::Chronicle` keeps the Chronicle in `ScannedStash.chronicle`, and `TabKind::Unknown(_) => continue` skips the tab. Decide:
      - whether its items enter the counters (`runes`, `gems`, `materials`, `uniques`…) and `tab_count`;
      - whether its items are stacks that count their quantity. `units` (`stash_scan.rs`) gives the quantity for `StashRunes`, `StashGems` and `StashMaterials`, and 1 otherwise. The stash counters and the numbers of runes of the collection share it (`held_entries` of `collection/collection_service.rs`). If a stack of runes counted 1, a rune taken from it would look like a rune picked up;
      - whether its hidden items are served (`hidden_items` keeps only `Location::StashTab(_)`).

      Give `scan/mode_entries.rs` `ModeEntries::add_stash` the same arm of `match tab.kind`. It counts the items of the modes not shown, for their collection. It must count them as `readable` does: a stack counts its quantity, through `stack_quantity`. Add a test in its `tests` module (helpers `tab(kind, items)`, `stash_of(mode, tabs)`).

      Add the fields of `StashInfo` the front end needs (e.g. `relicsTab: bool`, see step 4). Write the test first, in the `tests` module of `stash_scan.rs` (helpers `stash(tabs, languages)`, `tab(kind, gold, items)`, `places(...)`).
   2. `scan/numbered_items.rs` `stash_items`: the **same** arm, so that the numbers match the scan. Add:
      - a new `Origin` variant and its `list()`;
      - `movable` (`item_move/save_items.rs`): a new `RefusedSource` variant, if the item cannot leave. Its text goes into `source_key` (`item_move/move_error_reports.rs`) and both translation files;
      - `listed(kind)`.

      Two `tests` modules check this, both on the reference stash:
      - `scan/numbered_items.rs`: the numbers of `stash_items`, the `Origin`, `list()` and `listed(kind)`;
      - `item_move/save_items.rs`: `movable`.
   3. If the tab receives items:

      | File | Name | Change |
      |---|---|---|
      | `move_request.rs` | `place_kind` | its key |
      | `move_service.rs` | `Target` | a variant, or reuse `StashTab` |
      | `move_service.rs` | `check_target` | accept the new place |
      | `move_service.rs` | `normal_tab` / `place_in_tab` | find the tab and its cell |
      | `move_service.rs` | `Receiving` | the list that receives the item |

      Tests in `item_move/move_service/tests/stash.rs` and `series.rs`, and the parsing tests of `move_request.rs`.
   4. `scan/saves_dto.rs` (`StashInfo`): any new field, with its serialization test.
4. **Contract and golden files**, in `doc/technical/openapi.yaml`:
   - `ItemLocation` (enum or pattern);
   - `OccupiedCells.location`, if hidden cells are served;
   - `MoveDestination.place`, twice (single move and series item), if it is a destination;
   - `StashInfo`, for a new field.

   Copy it to `backend/testdata/openapi.yaml` and check with `cmp`. Regenerate the golden files (see [Contract and golden files](#contract-and-golden-files)).
5. **`d2r-http`**: nothing specific, since the routes serialize the DTOs. The contract tests (`backend/crates/d2r-http/tests/contract_golden.rs`, `src/contract/schema.rs`) validate the new key against the schema.
6. **Front end**:

   | File | Change |
   |---|---|
   | `frontend/src/api.ts` | the new `StashInfo` field |
   | `StashDetail.vue`, `StashStacks.vue`, `freeSpace.ts`, `StashGrids.vue` | the tab, its place and its grid: see the cases below the table |
   | `itemPlace.ts` | `GRID`, if the tab is a grid. The rows of the Items tab then give the column and the row |
   | `StashTabs.vue` (`tabs`), `ItemMoveDialog.vue` (`places`, `GRID_SIZES`) | if it is a destination |
   | `selection.ts` | `PICKABLE`, if its items can be picked |
   | `ownerLabel.ts` | `locationLabel` translates a key `stash-<name>` as `stash.<name>`: add that i18n key |
   | `locales/en.ts`, `locales/fr.ts` | `en.ts` defines the key. `fr.ts` is typed `Record<Key, string>`, so `npm run build` fails without it |

   **A tab of stacks**, like Runes, Gems and Materials:
   1. `StashDetail.vue`, `STACK_TABS`: add the key of the tab and its location.
   2. `StashDetail.vue`, `tabs`: today, the tabs of `STACK_TABS` show only when `stash.materialsTab` is true. If the new tab has its own field in `StashInfo`, give it its own condition there.
   3. `locales/en.ts` and `locales/fr.ts`: add `stash.<key>`, the name of the tab.
   4. `StashStacks.vue`, `stackOrder`: add the order of its stacks.
   5. `StashStacks.vue`, `subgroupOf`: give the sub-group of its stacks. Without a change, their codes fall into `other`. Its title is "Other".

      | Stacks wanted | What `subgroupOf` returns for their codes |
      |---|---|
      | without a title, like the runes | `null` |
      | in a new sub-group | the key of the sub-group |

      A new sub-group needs two more changes:
      - `StashStacks.vue`, `SUBGROUP_ORDER`: add its key.
      - `locales/en.ts` and `locales/fr.ts`: add its title, `stash.sub.<key>`.

   **A tab with a grid**:
   1. `StashDetail.vue`, `placeOrder`: give the place of its group in the Items tab. This function puts the groups `stash-tab-<n>` first, by number. The other groups come after them.
   2. `freeSpace.ts`, `stashSpace`: add the grid of the tab, with its key and its size. Today, this function only builds the keys `stash-tab-<n>`, from the number of normal tabs.
   3. `StashGrids.vue`, `tabs`: give the title of the grid. Today, every title is `stash.tabN` with the rank of the grid.
   4. `StashGrids.vue`, style: it is written for 10 columns. If the grid has another number of columns, change:
      - the width of `.grid-block`;
      - the size of a cell in the Overview, `--cell` of `.stash-grids.overview`;
      - the widths 524, 348 and 240 px of the container queries.
   5. `StashTabs.vue`, `tabs`: give the label of the tab. This list reads `stashSpace` too, so the new tab also shows in the Transfer tab. If the tab is not a destination, leave it out.

   **Any other tab**: change only `placeOrder` of `StashDetail.vue`. It gives the place of the group.

   Without any change, an unknown location still shows in the Items tab. It has its own group, after the normal tabs, and no grid.

   Tests first:
   - `StashDetail.test.ts`: the tab, its count, its list;
   - `StashStacks.test.ts`: the stacks;
   - `freeSpace.test.ts` and `StashGrids.test.ts`: the grid, its size and its title;
   - `itemPlace.test.ts`: the column and the row of an item of the grid;
   - `ownerLabel.test.ts`: the label;
   - `selection.test.ts`;
   - `ItemMoveDialog.test.ts` / `StashTabs.test.ts` / `StashGrids.test.ts`, if it is a destination;
   - `i18n.test.ts` checks the parity.

### Case C: a bigger grid

1. **`d2r-core`** (`backend/crates/d2r-core/src/placement.rs`): change the constant of `Grid` (`INVENTORY`, `PERSONAL_STASH`, `CUBE` or `SHARED_STASH_TAB`). Tests first:
   - `placement.rs` `tests`: `check_cell` at the new edge, `first_free_cell` on a full grid;
   - `placement/occupancy.rs` `tests`: the `grid` returned for each location;
   - `placement/packing.rs` `tests`, if they rely on the size (e.g. `CUBE_CORNER`, a cube full but for four cells of its top left corner);
   - `backend/crates/d2r-app/tests/grid_occupancy.rs`: reference saves.

   The size may depend on the save, e.g. only for an expansion character, or by game version. Then the constant becomes a function of the `Character`, or of the tab header. Change `character_occupancy` / `stash_occupancy` to match, and pass them what they need.
2. **`d2r-save`**: nothing while columns and rows stay ≤ 15 (`LAST_CELL`). Past that, the item layout changes ([new-save-format.md](new-save-format.md)).
3. **`d2r-app`**: nothing in the code, since the move uses `Grid` through the occupancy. Some series tests in `item_move/move_service/tests/series.rs` fill a grid ([`NO_ROOM`](../technical/api.md#no-room): no free place for the item). Update them to the new capacity.
4. **Contract**: nothing (no grid size in the API).
5. **Front end**, all four places, tests first:

   | File | Name | Test |
   |---|---|---|
   | `CharacterLayout.vue` | the calls `grid('inventory', …, 10, 4)`, `grid('cube', …, 3, 4)`, `grid('stash', …, 10, 10)` | `CharacterLayout.test.ts`: number of cells |
   | `freeSpace.ts` | `STASH_COLS` / `STASH_ROWS` | `freeSpace.test.ts`, `StashGrids.test.ts` |
   | `StashGrids.vue` | its style: the width of `.grid-block`, the `--cell` of `.stash-grids.overview`, the widths 524, 348 and 240 px of the container queries | `style.test.ts` |
   | `ItemMoveDialog.vue` | `GRID_SIZES`; a `stash-tab-<n>` takes the fallback `[10, 10]` | `ItemMoveDialog.test.ts` |
   | `freeSpace.ts` | `GRIDS` | `freeSpace.test.ts`: `total` and `free` of a mule, [`RG-MULE-01`](../functional/functional-specification.md#rg-mule-01) |

   If the proportions no longer fit:
   - change the CSS of the layout columns: `CharacterLayout.vue` `columnStyle` and `panelWidth`, `StashGrids.vue` `.stash-grids.overview`;
   - record the visual choice in `ui-design.md`.
6. **Documents**:
   - `business-rules.md` "Grids";
   - `data-model.md`: `ItemRecord`, "Meaning of `x` / `y`";
   - `architecture.md`: `placement`, sizes listed;
   - `CLAUDE.md` "Item positions";
   - `functional-specification.md`: `EF-COF-*` "10 × 10 grids", [`RG-MULE-01`](../functional/functional-specification.md#rg-mule-01);
   - the user guide and its screenshots.

### Case D: a new equipment slot

First ask the user:

- how it is shown: where on the doll, its name in both languages;
- what it takes: the code the game uses in `BodyLoc1` / `BodyLoc2` of `itemtypes.txt` (see [the body location codes](#d2r-core-locations-grids-slots)).

1. **Game tables**: if the patch adds a body location code, update `itemtypes.txt` of the codec tables (`backend/crates/d2r-game-data/donnees/codec/105/`). `d2r-core` reads it through `CodecTables::item_type` of `d2r-game-data` (`placement/equipment.rs`). Procedure: [game-data-update.md](game-data-update.md).
2. **`d2r-save`** (`backend/crates/d2r-save/src/item_position.rs`): widen `SLOTS` (`1..=12`). Test first, in its `tests` module:
   - add the new slot to `PLACEMENTS`, the list of positions each test item is moved to. The test checks that bits 35 to 52 are written and that nothing else changed;
   - add it to the out-of-range test.

   A slot that belongs to a weapon set also goes into `WeaponSet::exchange_hands` (`weapon_set.rs`), if the game exchanges it in the save with the weapons.
3. **`d2r-core`**:
   1. `placement/equipment.rs`:
      - a `Slot` variant, numbered as `read_d2s` gives it;
      - `Slot::ALL`: its length changes (`[Slot; 13]`);
      - `Slot::code`;
      - `other_hand` and `weapon_set`, if it is a hand;
      - whether a mercenary can use it: the `mercenary_slots` and `MercenarySlot` lists.

      Tests first, in its `tests` module:
      - `accepted_slot_numbers` of a type whose `BodyLoc` is the new code;
      - `check_equip` accepted, and refused: `WrongSlot` (the slot does not accept the type of the item) and occupied slot;
      - the `first_free_slot` order, and its refusal: a rule met on a free slot comes before `EquipRefusal::SlotTaken`.
   2. `placement/attributes.rs` `worn_in_use` (`1..=3 | 6..=10`): decide whether an item on the new slot is active, and in which weapon set. Tests in its `tests` module: stats of a wearer with an item on the new slot. Check the other users of `body_location`:
      - `statistics/damage.rs` (`HANDS`);
      - `statistics/defense.rs`;
      - `statistics/skills.rs`;
      - `source_stats` (sorts by `body_location`).
   3. `scan_labels.rs`:
      - `BODY_SLOTS`: one more key, in slot order, and its label;
      - the translations `location.slot.<name>` in `en.json` and `fr.json`.

      Test: `slot_name(13, …)` gives the new name, not `?`.
4. **`d2r-app`**:
   - `item_move/move_request.rs`: nothing in the code (`Slot::from_number` follows `Slot::ALL`). Its test `an_equipment_slot_is_one_of_the_character_or_of_its_mercenary` and the refusal of slot 13 move to the new bound.
   - `item_move/move_error_reports.rs` and the translation `error.itemMove.request.slot`, if the text names the range "1 to 12".
   - `scan/character_scan.rs`: nothing, since the scan serves hidden equipped items for any `Equipped(_)`. Add a test with an item on the new slot if a reference save has one.
5. **Contract**:
   - `MoveDestination.slot` and the slot of the series item: `maximum: 12` → new maximum, and the descriptions "1 head … 12 left hand of weapon set II";
   - the description of `ItemRecord.x`;
   - golden files only if a reference save or a golden request uses the new slot.
6. **Front end**:

   | File | Change |
   |---|---|
   | `dollSlots.ts` | an entry in `SLOTS`: `key`, `locations: [13]`, `x`, `y`, `w`, `h` on the 8 × 7 doll. Enlarge `DOLL_COLS` / `DOLL_ROWS` if there is no room. An entry in `MERC_SLOTS` too, if the mercenary uses it |
   | `locales/en.ts` / `fr.ts` | `layout.slot.<key>` |
   | `ownerLabel.ts` | nothing: it finds the name through `SLOTS` |
   | `itemPlace.ts` (the place on a row of the Items tab of the sheet) | nothing: it finds the name with `slotName` |

   Tests first:
   - `EquipmentDoll.test.ts`: the item drawn on its slot, and a drop on it that emits its number;
   - `CharacterLayout.test.ts`;
   - `ownerLabel.test.ts`: `locationLabel('equipped', 13)`;
   - `ItemMoveDialog.test.ts`: preview on the doll.
7. **Documents**:
   - `data-model.md` slot table;
   - `business-rules.md` "Equipment slots", "Where an item lies" (1 to 12), and `calculation-engine.md` "Active items";
   - `functional-specification.md` ([`RG-DEP-06`](../functional/functional-specification.md#rg-dep-06));
   - `api.md`, if a parameter description changes;
   - `CLAUDE.md` "Item positions" (the slot list);
   - `ui-design.md`, for the doll;
   - the user guide.

### Case E: a new storage page of a character

1. **`d2r-save`** (`item_position.rs`): a `StoragePage` variant and its page number in `position_fields`. Test first in its `tests` module: add the page to `PLACEMENTS`. `Item.page` needs nothing: it reads any value.
2. **`d2r-core`**:
   - `scan_labels.rs`:
     - a `Location` variant, its `key` and its `label`;
     - an arm in `character_location`: `Some(<page>) => Location::<New>`, before `Some(_) | None => Location::Other`;
     - the translations;
     - tests in its `tests` module: `character_location` of an item stored on that page.
   - `placement.rs`: a `Grid` constant.
   - `placement/occupancy.rs` `character_occupancy`:
     - an arm;
     - a rule like `has_cube`, if the game opens the page only under a condition. This rule needs a refusal like [`NO_CUBE`](../technical/api.md#no-cube) ("The character has no Horadric Cube."). The code of the new refusal is a variant of `ErrorCode` (`d2r-app/src/error_messages.rs`). Its message is in `item_move/move_error_reports.rs`.
   - `placement/attributes.rs`: decide whether charms on that page are active. `charm_of_the_inventory` tests `page == Some(0)` only.
   - `placement/limited_charms.rs`: the "one unique per inventory" rule looks at `Location::Inventory` only. Decide with the user.
3. **`d2r-app`**:

   | File | Name | Change |
   |---|---|---|
   | `scan/character_scan.rs` | `is_grid` | add the location, so that the hidden cells and hidden items of that grid are served for the layout |
   | `item_move/save_items.rs` | `movable` | add it to `(Mode::Stored, Location::Inventory \| Location::Cube \| Location::Stash)`, otherwise it stays [`SOURCE_NOT_ALLOWED`](../technical/api.md#source-not-allowed) |
   | `spare/spare_items.rs` | `place` | add it to the arm of the places that only store (`Location::Inventory \| Location::Cube \| …`), otherwise the items there are left out of the [spare copies](../functional/business-rules.md#spare-copies) |
   | `item_move/move_request.rs` | `place_kind` | its key → `Place::Grid(StoragePage::<New>)` |
   | `item_move/move_service.rs` | `grid_location`, `Save::place` | the page number (third copy) |
   | `item_move/move_service.rs` | `place_in_grid` | its conditions |

   Tests first:
   - `scan/character_scan.rs` tests: `places(...)` of a save with an item there;
   - `scan/numbered_items.rs` tests: the number, the `Origin` and the place given by `listed`;
   - `item_move/save_items.rs` tests: `movable` accepts an item there, if it can leave;
   - `move_request.rs` tests: the key parsed;
   - `item_move/move_service/tests.rs` and `series.rs`: preview and move into the new grid, refusals.
4. **Contract**, with their descriptions, then the golden files:
   - `ItemLocation` enum;
   - `OccupiedCells.location` enum;
   - `MoveDestination.place` enum (single and series).
5. **Front end**:

   | File | Change |
   |---|---|
   | `CharacterLayout.vue` | `GridKey`, a `grid(...)` panel in `columns`. The sheet and the Transfer tab (`movable`) have their own columns |
   | `SheetItems.vue` | `ORDER`: **mandatory**. A key outside `ORDER` is dropped from the list |
   | `itemPlace.ts` | `GRID`: add the key, otherwise the rows of the new grid show no column nor row |
   | `ItemMoveDialog.vue` | `places` and `GRID_SIZES` |
   | `selection.ts` | `PICKABLE` |
   | `freeSpace.ts` | `GRIDS`, if it counts in the free room of a character ([`RG-MULE-01`](../functional/functional-specification.md#rg-mule-01); ask the user) |
   | `OverlayRooms.vue`, `OverlayRoomRow.vue`, `OverlayRoomGrid.vue` | with a new grid in `GRIDS`: its column, its title and its name. They are written for two grids |
   | i18n | `group.<key>` (used by `locationLabel` and `groupLabel`) and `layout.<key>` |

   Tests in `CharacterLayout.test.ts`, `SheetItems.test.ts`, `itemPlace.test.ts`, `ItemMoveDialog.test.ts`, `selection.test.ts`, `ownerLabel.test.ts`, `freeSpace.test.ts`, `OverlayMules.test.ts`.
6. **Documents**:
   - `business-rules.md` "Where an item lies" (pages), "Grids", the item move destinations;
   - `functional-specification.md` ([`RG-DEP-03`](../functional/functional-specification.md#rg-dep-03), [`RG-DEP-04`](../functional/functional-specification.md#rg-dep-04), `EF-PERS-*`);
   - `data-model.md`: values of `location`;
   - `architecture.md`;
   - `CLAUDE.md` "Item positions";
   - the user guide.

### Case F: a new section or item list in a save

This changes the layout of the file. First read [new-save-format.md](new-save-format.md) for the version handling: `CodecTables::for_version`, a layout that depends on the version. Then:

1. **`d2r-save`**:
   1. `.d2s` (`character.rs`): read the new section where the game writes it, behind a version test if older saves do not have it.
      - A section with a marker: a constant `…_MARKER`, and `expect_marker` with a new `Section` variant. In `error.rs`, its `Display` gives the text of the logs. `d2r-app/src/error_messages.rs` maps it to a translation key `error.read.missingSection.<name>`. Add that key to both translation files.
      - An item list: a field in `Character`, filled in `read_items`. The field is a `Vec<Item>`, with an `Option<ItemListSpan>` if it can be grafted. Write its `Default` by hand, in the `impl Default for Character`.
   2. `.d2i` (`stash.rs`): today a block that is not a tab stops `read_d2i`. Read it explicitly. Keep the `StashTab` indexes stable: the buffer and the move use `StashTab::index`.
   3. Graft (`graft.rs`): a `ListKind` variant and its arm in `read_list`, if items can be moved to or from it.
   4. Tests first:
      - the `tests` module of `character.rs` builds whole saves (`tail: [corpses(&[]), b"jf"…].concat()`): add the new section;
      - `tests/reference_saves.rs` and `tests/golden_parse.rs`, with a save of the new version. The `parse/` golden format gets a new key: see its README;
      - `tests/graft.rs`, for a graft into the new list.
2. **`d2r-core`**: a `Location` (as in case B or E), and `move_buffer::ItemList` if the buffer may reference items of the new list.
3. **`d2r-app`**:

   | File | Name | Change |
   |---|---|---|
   | `scan/character_scan.rs` | `readable` | chain the new list in `located` (`fixed(&character.<list>, Location::<New>)`) **at the end**, after the golem. Inserted earlier, it renumbers every compact item after it |
   | `scan/mode_entries.rs` | `ModeEntries::add_character` | chain the new list too, so that the collection of a mode not shown counts its items as the mode shown does |
   | `scan/numbered_items.rs` | `character_items` | the same list in the same place: an `Origin` variant, `list`, `listed`, and `movable` (`item_move/save_items.rs`) |
   | `item_move/move_service.rs` | `lists_of` | the read-back after a move compares every list: the new list must be in it |
   | `item_move/move_service.rs` | `ItemList::index`, `Receiving` | the place of the list in its file, the list that receives |
   | `item_move/move_service.rs` | `worn_list` / `check_target` | if it is a destination |
   | `item_move/reference_key.rs` | — | the list name in a reference key (`character`, `mercenary`, `tab<index>`), with its parsing test |

   Tests: `character_scan.rs`, `mode_entries.rs`, `numbered_items.rs`, `save_items.rs` (`movable`), `move_service/tests.rs`, `buffer.rs`, `reference_key.rs`.
4. **`d2r-infra`** (`json_move_buffer_store.rs`): the `list` value in `move-buffer-<mode>.json` (today `character`, `mercenary`, `stashTab`). An unknown list makes the whole buffer file unreadable, and the buffer then starts empty (`storage.md`). Add the value and its round-trip test.
5. **Contract, front end, documents**:
   - as in case E for the location;
   - `storage.md`, for the buffer list value;
   - `business-rules.md` "Where an item lies" (the lists of a `.d2s`) and "Shared stashes".

## Contract and golden files

When a location key, a `StashInfo` field or a move parameter changes:

1. Edit `doc/technical/openapi.yaml`: `ItemLocation`, `OccupiedCells`, `MoveDestination`, the series item, `StashInfo`. Then copy it and check the two copies:
   ```bash
   cp doc/technical/openapi.yaml backend/testdata/openapi.yaml
   cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml
   ```
2. Regenerate the golden files: [Golden files](game-data-update.md#golden-files).
   - In the diff, look at each `location` and `locationLabel` that changed. A change for an item that did not move is a bug, often a numbering shift (see [the three facts](#three-facts-that-shape-every-case)).
   - A new key written by a test goes in its alphabetical place.
3. Add a new route request (e.g. a preview into the new place) as a file that holds only its `request`. Add its name to `API_REQUESTS` of `d2r-replay`, the list of the golden exchanges replayed. The update mode writes its response.
4. Commit the contract and the golden files with the change that explains them.

## Checks

1. The tests: [Running the tests](game-data-update.md#running-the-tests). `vue-tsc` catches a missing `fr` key.
2. The application on a **copy** of the saves: [Running on a copy of the saves](game-data-update.md#running-on-a-copy-of-the-saves).
3. Compare with the game, on the copy, for the new place:
   - the item appears at the same place (grid cell, doll slot, tab) and with the same label as in the game;
   - the counts of the stash header (`tabCount`, runes, gems, materials) and of the character;
   - a move into and out of the new place. Then open the file again in the game, on a copy installed for the test only, with the user's agreement. The item is where the preview said, and nothing else moved;
   - the free room, if a grid size changed: a mule (Characters tab), a character and a shared stash (Transfer tab);
   - a save of the previous version still reads the same: no change in `git diff backend/testdata/golden` for the old reference saves.

## Documents to update

| Document | What to write |
|---|---|
| [business-rules.md](../functional/business-rules.md) | "Grids", "Where an item lies" (modes, pages, slots, lists of a `.d2s`), "Equipment slots", "Active items" (in `calculation-engine.md`), "Shared stashes" (tab types), the item move bullets (sources, destinations); each with its source (save format, table and column, or "deduced from the game") |
| [functional-specification.md](../functional/functional-specification.md) | `EF-COF-*` (stash tabs, layout), `EF-PERS-*` (character layout), [`RG-DEP-03`](../functional/functional-specification.md#rg-dep-03) / [`RG-DEP-04`](../functional/functional-specification.md#rg-dep-04) / [`RG-DEP-05`](../functional/functional-specification.md#rg-dep-05) / [`RG-DEP-06`](../functional/functional-specification.md#rg-dep-06) (sources, destinations, grids, slots), [`RG-MULE-01`](../functional/functional-specification.md#rg-mule-01) (free room), [`EF-SCAN-02`](../functional/functional-specification.md#ef-scan-02) (formats) |
| [data-model.md](../technical/data-model.md) | values of `location`, meaning of `x` / `y`, slot table, `OccupiedCells`, `StashInfo`, `MoveDestination` |
| [api.md](../technical/api.md) | the move destinations and their errors; `StashInfo` fields of `/stashes` |
| `openapi.yaml` (both copies) | see [Contract and golden files](#contract-and-golden-files) |
| [storage.md](../technical/storage.md) | `move-buffer-<mode>.json` `list` values (case F) |
| [architecture.md](../technical/architecture.md) | `placement` (grid sizes), `scan_labels`, `stash` / `character` reading, new modules |
| [frontend.md](../technical/frontend.md) | the views touched (`CharacterLayout`, `SheetItems`, `StashDetail`, `StashOverview`, `StashStacks`, `OwnerPanel`, `StashTabs`, `StashGrids`, `ItemMoveDialog`, `dollSlots`), new i18n keys |
| [ui-design.md](../technical/ui-design.md) | the place of the new slot on the doll, the new tab or grid |
| [user-guide.md](../functional/user-guide.md) | the new place in the character or stash sheet and in the Transfer tab; screenshots retaken (`doc/functional/images/user-guide/`), PDF regenerated (`npm run user-guide:pdf`) |
| [testing.md](../development/testing.md) | "Current state", once the checks are green |
| `README.md` | only if a limitation or the supported game version changes |
| `CLAUDE.md` | "Item positions" (slot numbers 1 to 12, grid sizes 10×4 / 10×10 / 3×4) |
| this file | any new place where locations are hard-coded |

## Pitfalls

| Pitfall | What to know |
|---|---|
| **Numbering** | The scan (`character_scan` / `stash_scan`) and the move (`scan/numbered_items`) number items in two loops. They must skip and order exactly the same lists and tabs. Put a new list after the existing ones. |
| **Names of the items** | Compact items are named by that number (`<owner>#<n>`). Favourites and buffer references use the game identifier or the byte range. |
| **Page numbers in three places** | `character_location`, `position_fields`, `Save::place`. Missing one gives a move that writes page 4 but simulates page 0 in a series, or a scan that lists the moved item under **Other**. |
| **Never rename an existing location key** | It is stored in `favourites/<list>.json` (`lastSeen.location`), and the front end matches keys literally (`ORDER`, `PICKABLE`, `STACK_TABS`, `GRID_SIZES`, `locationLabel`). An old key would show as a raw i18n key. |
| **Every key the backend can send must be known to the front end** | `StashDetail.vue` shows an unknown stash key in its Items tab. This key has its own group, after the normal tabs, and no grid. `SheetItems.vue` drops an unknown character key. Update the front end in the same feature as the backend. |
| **Front-end grid sizes are duplicated** | Four places (see above). The API carries none. |
| **Bit widths** | Column, row and slot: 4 bits (0 to 15). Page: 3 bits (page + 1, so 0 to 6). Tab size: 16 bits (`TabTooLarge` past 65 535 bytes). Past these, it is a save format change. |
| **Hidden items** | A new grid must be in `is_grid` (`character_scan.rs`) or the `StashTab(_)` filter of `stash_scan.rs`. Otherwise its hidden potions take no cell in the layout, and a move may be previewed onto them. `check_hidden` refuses a hidden item to any `.d2i`, which covers a new stash tab. |
| **Two languages** | A location label is in the **interface** language (`languages.ui`, `Owner.ui`, `t()`), not the item language. |
| **Translations** | A backend label goes into `en.json` and `fr.json` (same keys, sorted, used as a literal). A front-end key goes into `locales/en.ts`, and is typed in `locales/fr.ts`. |
| **Refusals** | A new refusal of the move has its code in `ErrorCode` (`d2r-app/src/error_messages.rs`). Its message is in `item_move/move_error_reports.rs`, with its tests. See [game-data-update.md](game-data-update.md#pitfalls). |
| **Lints** | `unreachable_pub`: a new helper not leaving its crate is `pub(crate)`. `clippy::cast_possible_truncation`: read bits with `read_bits_u8::<N>`, convert with `u8::try_from`, as `place` does for a cell. |
| **Coverage** | The `TabKind::Unknown` and `Location::Other` arms must stay covered. A new arm needs its own test. Add it also to the exhaustive tests that list every `Location`: the `placement/occupancy.rs` tests list them for `NotAGrid`. |
| **Golden key order** | A key added to a golden JSON written by a test goes in its alphabetical place: `cargo test --workspace` turns `preserve_order` on, cargo-mutants does not. |
| **Windows only** | No `cfg(not(windows))`. Test saves are copies in a temporary folder, never a file outside `backend/`. |
| **Reference saves** | Never modified: alter an in-memory copy. A new one is added only with the user's approval. |

## Checklist

- [ ] Case identified on a copy (tab type byte, mode / slot / page / column / row of the item). Bit widths still fit, otherwise [new-save-format.md](new-save-format.md)
- [ ] Decisions asked to the user and written in `business-rules.md` (listed, counted, movable, destination, active, shown where)
- [ ] `d2r-game-data`: `itemtypes.txt`, if the patch adds a body location code
- [ ] `d2r-save`: `TabKind` / `StoragePage` / `SLOTS` / sections / `ListKind`, tests first
- [ ] `d2r-core`: `Location` (key, label, `character_location` / `materials_location`), translations en + fr, `Grid`, occupancy, `Slot`, `worn_in_use`, `ItemList`
- [ ] `d2r-app`: scan (`character_scan`, `stash_scan`, `is_grid`, hidden items, counters, `StashInfo`), `numbered_items` (same numbering, `Origin`, `listed`), `save_items` `movable`, `move_request` `place_kind`, `move_service` (`Target`, `check_target`, `grid_location`, `Save::place`, `lists_of`), `reference_key`, error messages
- [ ] `d2r-infra`: buffer list value, if a new list
- [ ] Contract (`ItemLocation`, `OccupiedCells`, `MoveDestination` ×2, `StashInfo`), both copies identical (`cmp`), golden files regenerated and reviewed
- [ ] Front end: `api.ts`, `ownerLabel.ts`, `dollSlots.ts`, `CharacterLayout.vue`, `SheetItems.vue` `ORDER`, `itemPlace.ts` `GRID`, `StashDetail.vue` (`STACK_TABS`, `placeOrder`), `StashStacks.vue`, `StashTabs.vue`, `StashGrids.vue`, `ItemMoveDialog.vue` (`places`, `GRID_SIZES`), `freeSpace.ts`, `selection.ts`, i18n en + fr, tests first
- [ ] Checks green: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`
- [ ] Checked on a copy of the saves against the game (place, label, counts, a move in and out)
- [ ] Documents updated (table above), user guide screenshots and PDF if the screen changed
