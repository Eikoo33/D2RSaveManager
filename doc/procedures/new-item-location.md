# New item location (storage place)

[← Index](../../llm.md)

Manual procedure for a patch or an expansion of Diablo II: Resurrected that adds a **place where an item can lie**: more shared stash tabs, a new kind of stash tab, a bigger grid (inventory, personal stash, Horadric Cube, shared stash tab), a new equipment slot, a new storage page in a character, or a new section (item list) in a `.d2s` or a `.d2i`. Symptoms today, depending on the case: nothing at all (more normal tabs just show), items missing from the lists with no error (items of an unknown tab type), items listed under **Other** (unknown storage page), an equipped item missing from the equipment doll and named only "Equipped — ?" (unknown slot), an item drawn outside its grid (position past the known grid size), or an unreadable save (`Item section expected (JM)`, `… section not found`) when a new section was inserted before a known one. The general steps of a patch (spot the problem in the Scans tab and the log, work on a copy, get the new tables) are in [game-data-update.md](game-data-update.md); this file covers what is specific to locations. The other procedures for game changes: [new-item-type.md](new-item-type.md), [new-item-quality-or-field.md](new-item-quality-or-field.md), [new-class-or-skills.md](new-class-or-skills.md), [new-save-format.md](new-save-format.md) (a change of the item layout itself, of the header or of the version), [new-language.md](new-language.md).

## The cases covered

| Case | Example | Save format change? | Code change? |
|---|---|---|---|
| **A. More normal tabs** in a shared stash | 7 tabs instead of 5 | No: a `.d2i` is a sequence of tabs read until the data ends | Usually none; check the front end |
| **B. A new kind of stash tab** | a new byte at offset 20 of a tab header (today 0 normal, 1 materials, 2 chronicle) | No (a new value of an existing byte) | Yes: backend and front end |
| **C. A bigger grid** | inventory 10 × 5, cube 4 × 4, tab 12 × 10 | No as long as a column and a row fit in 4 bits (0 to 15) | Yes: grid sizes, in the backend **and** in four places of the front end |
| **D. A new equipment slot** | a slot 13 | No while the slot fits in 4 bits (13 to 15); otherwise see [new-save-format.md](new-save-format.md) | Yes: every layer |
| **E. A new storage page** of a character | a new grid saved as page 1, 2, 5 or 6 | No while the page fits in 3 bits (the file saves page + 1, so pages 0 to 6) | Yes: every layer |
| **F. A new section / item list** | a new item list in the `.d2s`, a non-tab block in the `.d2i` | Yes: the layout of the file | Yes: `d2r-save` first, then every layer; read [new-save-format.md](new-save-format.md) too |

## How a location is represented today, end to end

Read this table before any case: each row is a place to look at, and most cases touch several rows.

| Layer | File | What it holds about locations |
|---|---|---|
| `d2r-save` | `backend/crates/d2r-save/src/item.rs` | `Mode` (3 bits: 0 stored, 1 equipped, 2 belt, 3 ground, 4 cursor, 5 to 7 `Other(n)`), `read_position` (mode, then body location 4 bits, column 4 bits, row 4 bits, page + 1 on 3 bits; on the ground two 16-bit coordinates); `Item.body_location`, `x`, `y`, `page: Option<u8>` |
| `d2r-save` | `backend/crates/d2r-save/src/character.rs` | `read_d2s`, `read_items`: the item lists of a `.d2s`, in this order: character (`JM`), corpses (`JM` + count, 12 bytes + a list per corpse), mercenary (`jf`, expansion only, a list if it has one), iron golem (`kf` + a flag byte + one item); `Character.items`, `item_list`, `corpse_items`, `merc_items`, `merc_item_list`, `golem_items`, `item_error`; `expect_marker` and `Section` (`backend/crates/d2r-save/src/error.rs`) |
| `d2r-save` | `backend/crates/d2r-save/src/stash.rs` | `read_d2i`: tabs of 64-byte headers (signature, format, version at 8, gold at 12, size at 16 (`TAB_SIZE_OFFSET`), season at 18, type at 20); `TabKind` (`Normal`, `Materials`, `Chronicle`, `Unknown(u8)`); `StashTab` |
| `d2r-save` | `backend/crates/d2r-save/src/item_position.rs` | the writer of a position: `StoragePage` (`Inventory` page 0, `Cube` 3, `Stash` 4), `Placement` (`Stored { page, x, y }`, `Equipped { slot }`), `position_fields`, `LAST_CELL` (15), `SLOTS` (1..=12), `place_item` |
| `d2r-save` | `backend/crates/d2r-save/src/graft.rs`, `stash_graft.rs` | cut / insert / move an item in a `.d2s` list (`ListKind::Character`, `ListKind::Mercenary`) or in a normal tab of a `.d2i` (`read_tab` refuses any other `TabKind`) |
| `d2r-core` | `backend/crates/d2r-core/src/scan_labels.rs` | `Location` (the enum the API serializes as its key), `Location::key`, `Location::label`, `BODY_SLOTS`, `slot_name`, `character_location` (mode + page → location), `materials_location` |
| `d2r-core` | `backend/crates/d2r-core/src/placement.rs` | `Grid` and its constants `INVENTORY` 10 × 4, `PERSONAL_STASH` 10 × 10, `CUBE` 3 × 4, `SHARED_STASH_TAB` 10 × 10; `check_cell`, `first_free_cell`; `placement/packing.rs` (bounded search of a series) |
| `d2r-core` | `backend/crates/d2r-core/src/placement/occupancy.rs` | `character_occupancy` (location → grid), `stash_occupancy` (`StashTab(n)` → n-th normal tab), `has_cube` |
| `d2r-core` | `backend/crates/d2r-core/src/placement/equipment.rs` | `Slot` (1 to 12), `Slot::ALL`, `Slot::code` (the `BodyLoc1` / `BodyLoc2` codes of `itemtypes.txt`), `accepted_slot_numbers` (`DescribedItem.equipSlots`), `check_equip`, `first_free_slot`, mercenary slots |
| `d2r-core` | `backend/crates/d2r-core/src/placement/attributes.rs`, `statistics/` | which equipped items are active: `worn_in_use` (slots 1 to 3, 6 to 10, and the hands of the weapon set); inventory charms by `page == Some(0)` (`charm_of_the_inventory`); `statistics/damage.rs` `HANDS` |
| `d2r-core` | `backend/crates/d2r-core/src/move_buffer.rs` | `ItemList` (`Character`, `Mercenary`, `StashTab(index)`), the list a buffer reference points to |
| `d2r-core` | `backend/crates/d2r-core/translations/en.json`, `fr.json` | `location.*` labels, `location.slot.*`, `error.read.missingSection.*` |
| `d2r-app` | `backend/crates/d2r-app/src/scan/character_scan.rs` | `readable`: each item located (`character_location`, `fixed(...)` for mercenary, corpse, golem), numbered in that order; `is_grid`; hidden items of the grids and the equipment |
| `d2r-app` | `backend/crates/d2r-app/src/scan/stash_scan.rs` | `readable`: normal tabs → `StashTab(n)`, materials tab → stacks in `StashRunes` / `StashGems` / `StashMaterials`, chronicle and unknown tabs skipped; `StashInfo.normal_tabs`, `materials_tab`, `tab_count` |
| `d2r-app` | `backend/crates/d2r-app/src/scan.rs` | `position` (equipped: `(body_location, 0)`, else `(x, y)`), `occupied_cells`, `Owner::record` |
| `d2r-app` | `backend/crates/d2r-app/src/item_move/save_items.rs` | `Origin`, `character_items` / `stash_items` (the **same numbering as the scan**: this is what item ids rest on), `NumberedItem::movable` (where an item may leave from), `NumberedItem::listed` |
| `d2r-app` | `backend/crates/d2r-app/src/item_move/move_request.rs` | `place_kind`: the API keys a move can target (`inventory`, `stash`, `cube`, `equipped`, `mercenary`, `stash-tab-<n>`) |
| `d2r-app` | `backend/crates/d2r-app/src/item_move/move_service.rs` | `Target`, `check_target`, `grid_location`, `place_in_grid`, `place_in_tab`, `normal_tab`, `Save::place` (page numbers again), `ItemList` / `Receiving`, `lists_of` / `tabs_of`, `verify_rewrite` / `verify_stash_rewrite`, `RefusedSource` |
| `d2r-app` | `backend/crates/d2r-app/src/item_move/reference_key.rs`, `buffer.rs` | buffer reference key `…|character|…`, `mercenary`, `tab<index>` |
| `d2r-app` | `backend/crates/d2r-app/src/error_messages.rs`, `error_messages/item_move.rs` | texts of `Section`, of `RefusedSource`, of `InvalidMoveRequest::Place` / `Slot` |
| `d2r-app` | `backend/crates/d2r-app/src/models/items.rs`, `models/saves.rs` | `ItemRecord.location` / `location_label` / `x` / `y`; `OccupiedCells`; `StashInfo`, `CharacterDetail.hidden_cells` / `hidden_items` |
| `d2r-infra` | `backend/crates/d2r-infra/src/json_move_buffer_store.rs` | `list` of a reference in `move-buffer.json` (`character`, `mercenary`, `stashTab` + `tab`) |
| contract | `doc/technical/openapi.yaml` = `backend/testdata/openapi.yaml` | `ItemLocation` (enum + pattern `^stash-tab-[1-9][0-9]*$`), `OccupiedCells.location`, `MoveDestination.place` and `slot` (maximum 12), the same in the series item |
| front end | `frontend/src/api.ts` | `location: string` (no union type), `StashInfo.normalTabs`, `materialsTab`, `tabCount` |
| front end | `frontend/src/ownerLabel.ts` | `locationLabel(location, x)`: `stash-tab-<n>` → `stash.tabN`, `stash-*` → `stash.*`, `equipped` → `group.equipped` + slot name, anything else → `group.<location>` |
| front end | `frontend/src/dollSlots.ts` | `SLOTS` (character doll, 8 × 7 cells, slot numbers per weapon set), `MERC_SLOTS` (6 × 5) |
| front end | `frontend/src/components/CharacterLayout.vue` | the character layout: equipment doll, mercenary doll, grids `inventory` 10 × 4, `cube` 3 × 4, `stash` 10 × 10 (`grid(...)` calls); `hasSwap` (slots 11 / 12) |
| front end | `frontend/src/components/CharacterDetail.vue` | `ORDER` of the groups of the item list (`equipped`, `mercenary`, `inventory`, `belt`, `cube`, `stash`, `corpse`, `golem`, `cursor`, `other`) |
| front end | `frontend/src/components/StashDetail.vue` | `SPECIAL_TABS`, `SPECIAL_KEYS`, `tabOrder`, `tabs` (built from `normalTabs` and `materialsTab`), `STASH_COLS` / `STASH_ROWS` 10 × 10 |
| front end | `frontend/src/components/OwnerPanel.vue` | Transfer tab: normal tabs of a stash, `STASH_COLS` / `STASH_ROWS` 10 × 10; a character goes through `CharacterLayout` |
| front end | `frontend/src/components/ItemMoveDialog.vue` | `GRID_SIZES` (`inventory` 10 × 4, `stash` 10 × 10, `cube` 3 × 4, anything else 10 × 10), `places` (the destinations offered) |
| front end | `frontend/src/components/ItemGrid.vue`, `EquipmentDoll.vue` | drawing of a grid (`cols`, `rows`) and of a doll (`slots`) |
| front end | `frontend/src/freeSpace.ts` | free room of mules: `GRIDS` (`inventory` 10 × 4, `stash` 10 × 10) |
| front end | `frontend/src/selection.ts` | `PICKABLE`: the locations an item can be picked from |
| front end | `frontend/src/locales/en.ts`, `fr.ts` | `group.*`, `stash.tabN`, `stash.runes` / `gems` / `materials`, `layout.slot.*`, `layout.inventory`, `layout.stash` |

Three facts shape every case:

- **The page numbers 0 / 3 / 4 are written in three places** that must stay in step: `character_location` (`scan_labels.rs`, reading), `position_fields` (`item_position.rs`, writing) and `Save::place` (`move_service.rs`, the simulated save of a series).
- **The item numbering of the scan and of the move are two separate loops** that must give the same numbers: `character_scan::readable` / `stash_scan::readable` on one side, `save_items::character_items` / `stash_items` on the other (and `scan/snapshot.rs` `identifiers`, built on the latter, for the item keys). A compact item (rune, gem, potion…) is named `<owner>#<n>` by that number: if the two loops disagree, the move takes the wrong item.
- **The grid sizes are written once in the backend** (`d2r-core` `placement::Grid`) and **four times in the front end** (`CharacterLayout.vue`, `StashDetail.vue` and `OwnerPanel.vue` `STASH_COLS` / `STASH_ROWS`, `ItemMoveDialog.vue` `GRID_SIZES`, `freeSpace.ts` `GRIDS`); the API sends no grid size.

## What happens today with an unknown location

Found by reading the code (no run). Line numbers are those of `main` at commit `a966144`.

| Unknown value | Backend | Front end |
|---|---|---|
| **Tab type byte other than 0, 1, 2** | `TabKind::from_byte` gives `Unknown(byte)` (`d2r-save/src/stash.rs:38`); its item list is still read (only a chronicle tab is skipped, `stash.rs:101`). The scan adds its gold (`d2r-app/src/scan/stash_scan.rs:90`) then skips it (`stash_scan.rs:120`): its items are **neither listed, numbered nor counted**, and a read error of its list is not reported in `StashInfo.error` (the `continue` skips it). `save_items::stash_items` skips it too (`d2r-app/src/item_move/save_items.rs:193`), so numbering stays consistent. A move into or out of the same stash still verifies every tab after the graft: if that tab's list does not read back without error, every move of that stash is refused (`MOVE_FAILED`, `move_service.rs:677`). | Nothing shown; `tabCount` and `normalTabs` do not count it. |
| **Storage page other than 0, 3, 4** (stored item) | `character_location` gives `Location::Other` (`d2r-core/src/scan_labels.rs:137`); label "Other". `NumberedItem::movable` refuses it (`RefusedSource::Elsewhere`, `save_items.rs:135`, API `SOURCE_NOT_ALLOWED`). Its cells take no room in any grid (`character_occupancy` filters by location). | Listed in the **Other** group of the character sheet (`CharacterDetail.vue` `ORDER`); not drawn in the layout; not pickable (`selection.ts` `PICKABLE`). |
| **Mode 5 to 7** (`Mode::Other`) | Located by its page like a stored item (`scan_labels.rs:134-137`), but `movable` refuses it by its mode (`RefusedSource::Mode`, `save_items.rs:136`). | As above for its location. |
| **Equipped on a slot 13 to 15** (fits the 4 bits) | `Location::Equipped(13)`; `x` = 13 (`scan.rs` `position`); label `Equipped — ?` (`slot_name` returns `?`, `scan_labels.rs:117`). Not active: `worn_in_use` only takes slots 1 to 3, 6 to 10 and the hands (`d2r-core/src/placement/attributes.rs:657`), so its stats count in no statistic. It can leave (`movable` accepts any equipped item), but no move can target it: `Slot::from_number` refuses it (`move_request.rs:111`, `BAD_REQUEST`, text `error.itemMove.request.slot`), `place_item` refuses it (`item_position.rs:22`) and the contract has `maximum: 12`. | Listed in the **Equipment** group, named "Equipment" without a slot (`ownerLabel.ts:28-29`); **not drawn** on the doll (`EquipmentDoll.vue` `slotItem` finds no slot with this number); for a mercenary, the full doll is shown instead of the 4-slot one (`CharacterLayout.vue:114`), still without the item. |
| **Column or row past the known grid** (e.g. inventory x = 12) | Listed at its place, no error. `Rect` may overflow the grid ("damaged save", `placement.rs`): the cells it covers inside the grid count as taken. It can be moved; a move to a cell past the grid is refused (`check_cell` → `CELL_REFUSED`, text `error.itemMove.cell.outsideGrid`), and any value over 15 by `place_item` (`LAST_CELL`). | `ItemGrid.vue` places the tile with `grid-column: x+1 / span w` (lines 47-50): CSS Grid then creates implicit columns or rows, so the tile is drawn outside the frame of the grid (not checked visually). `freeSpace.ts` clamps to the grid. |
| **A new `location` key** sent by the backend (after case B, D, E or F if the front end is not updated) | — | `locationLabel` shows the raw i18n key `group.<key>` (`ownerLabel.ts:27`; `translate` falls back to the key, `i18n.ts:48`). The character sheet **drops the item silently**: `groups` keeps only the keys of `ORDER` (`CharacterDetail.vue:269`). The stash sheet shows the item in a tab of its own, after the known tabs, named by the label the backend sends and without a layout grid (`tabs` of `StashDetail.vue`). |
| **A new section inserted before a known one in a `.d2s`** | The marker read is wrong: `MissingSection` (quests, waypoints, NPCs, stats, skills, corpses, mercenary) or `ItemListExpected` for the item list; the file is unreadable or its items fail (`item_error`). Every graft refuses a file with `item_error` (`GraftError::UnreadableItems`). | Error of the file in the Scans tab. |
| **A new section after the iron golem** in a `.d2s`, or **data after the last tab** of a `.d2i` that does not start with the signature | Ignored silently: `read_items` stops after the golem; `read_d2i` stops at the first block without the signature or with a size 0 (`stash.rs:88`, `stash.rs:97`). The graft keeps these bytes as they are (it only splices inside a list), and the `.d2s` size and checksum are recomputed over the whole file. | Nothing shown. |
| **More normal tabs** | Read and numbered `stash-tab-1` … `stash-tab-n` with no limit; a destination `stash-tab-n` beyond the stash is refused at preview (`ItemMoveError::NoSuchTab`, `NOT_FOUND`, text `error.itemMove.noSuchTab`). | `StashDetail`, `OwnerPanel` and `ItemMoveDialog` build their tabs from `normalTabs`: they all show. The tab chips wrap; check the layout block. |
| **A second materials tab** | Both are read; their stacks all go to `stash-runes` / `stash-gems` / `stash-materials` (`materials_location`, `scan_labels.rs:147`: any category other than rune and gem is "materials"); `tab_count` adds 3 once. | Shown merged in the three special tabs. |

## Procedure

Work on a branch `feature/<short-name>` (`CLAUDE.md`, "One branch per feature"), with a test copy of a save made by the new game version (it goes into `backend/testdata/saves/` only with the user's approval). Each step starts with its failing test (red → green → refactor, 100 % line and branch coverage). Do the cases' steps in the order below: `d2r-save`, `d2r-core`, `d2r-app`, `d2r-infra`, `d2r-http` and the contract, then the front end, then the documents.

### 0. Identify the change on a copy

1. Make a save in the game with an item in the new place. Copy it to a temporary folder (never touch the real saves).
2. Compare it with a save from before the patch:
   - for a `.d2i`: dump each tab header (64 bytes: offset 20 is the type, offset 16 the size, offset 8 the version) and check whether a new type byte or a new non-tab block appears;
   - for a `.d2s`: find the item in the parse golden file format by running `read_d2s` in a throw-away test (or compare the `parse/` output of the new save once the test exists), and read its `mode`, `body_location`, `x`, `y`, `page`.
3. Decide the case (table above). If the 4-bit column / row / slot or the 3-bit page do not hold the new values, the item layout changed: follow [new-save-format.md](new-save-format.md) first.

### Case A: more normal tabs

1. **Backend**: nothing to change. Add a test only if a save with more tabs is approved as a reference save: in `backend/crates/d2r-app/src/scan/stash_scan.rs` the test `the_normal_tabs_are_numbered_without_the_chronicle_and_the_gold_of_all_tabs_is_summed` already covers numbering; extend it with more tabs only if the game numbers them differently (e.g. separate pages).
2. **Front end**: check `StashDetail.vue` (chips of the tabs and the "Layout" block), `OwnerPanel.vue` (Transfer tab: one 10 × 10 panel per tab) and `ItemMoveDialog.vue` (the `places` select) with the new number. A layout change goes through a `StashDetail.test.ts` / `OwnerPanel.test.ts` test first, and into `ui-design.md`.
3. **Documents**: `functional-specification.md` (`EF-COF-*`) if a number of tabs is written there; the user guide if the screenshots of the stash change.

### Case B: a new kind of stash tab

Decide first with the user, and record it in `business-rules.md`: does the new tab hold items on a grid (like a normal tab) or stacks (like the materials tab), are its items listed, counted, movable, can it receive items, and how does the game number it.

1. **`d2r-save`** (`backend/crates/d2r-save/src/stash.rs`):
   - test first, in the `tests` module of `stash.rs`: extend `the_type_of_a_tab_comes_from_its_header_byte` and `a_tab_type_gives_back_its_header_byte` with the new byte, and add a `read_d2i` test with a tab of the new kind (helper `tab(kind, gold, content)`) asserting its `items`, `item_list` and `error`;
   - add a variant to `TabKind` and its arm in `from_byte` and `byte`:
     ```rust
     /// <what the game calls it>.
     Relics,
     // from_byte: 3 => Self::Relics,   byte: Self::Relics => 3,
     ```
   - if the tab has no item list (like `Chronicle`), add it to the `if kind == TabKind::Chronicle` branch of `read_d2i`;
   - if it may give or receive items, `stash_graft::read_tab` refuses every kind but `Normal` (`stash_graft.rs:176`): widen it and extend `backend/crates/d2r-save/tests/stash_graft.rs` (a graft into and out of the new tab, the size of the tab corrected);
   - the `parse/ModernSharedStashSoftCoreV2.d2i.json` golden file writes the type as a number: nothing changes unless a reference save holds the new tab.
2. **`d2r-core`** (`backend/crates/d2r-core/src/scan_labels.rs`):
   - test first in its `tests` module: the key and the label of the new location in `Language::En` and `Fr`;
   - add a `Location` variant (e.g. `StashRelics` for a single tab, or `StashRelicTab(u32)` for numbered ones), its arm in `key` (a key starting with `stash-`, the front end relies on it, see step 6) and in `label`;
   - add the label to `backend/crates/d2r-core/translations/en.json` **and** `fr.json` (`location.stashRelics`, keys sorted; the tests of `d2r_core::translations` check the parity and that each key is used as a literal in `crates/*/src`);
   - if the tab is a grid that receives items, add a `Grid` constant in `placement.rs` and an arm in `placement/occupancy.rs` `stash_occupancy` (test in its `tests` module, which already builds `tab(TabKind::Unknown(7), …)`).
3. **`d2r-app`**:
   - `scan/stash_scan.rs` `readable`: a new arm of `match tab.kind` (today `TabKind::Chronicle | TabKind::Unknown(_) => continue`, line 120), with its own numbering if needed; decide whether its items enter the counters (`runes`, `gems`, `materials`, `uniques`…) and `tab_count`; whether its hidden items are served (`hidden_items` keeps only `Location::StashTab(_)`, line 130). Add the fields of `StashInfo` the front end needs (e.g. `relicsTab: bool`, see step 4). Test first in the `tests` module of `stash_scan.rs` (helpers `stash(tabs, languages)`, `tab(kind, gold, items)`, `places(...)`);
   - `item_move/save_items.rs` `stash_items`: the **same** arm, so that the numbers match the scan (line 193), a new `Origin` variant, its `list()`, `movable()` (a new `RefusedSource` variant if it cannot leave, with its text in `error_messages/item_move.rs` `source_key` and both translation files) and `listed()`. Test in the `tests` module of `save_items.rs` (it compares `stash_items` with the scan of the reference stash);
   - if the tab receives items: `move_request.rs` `place_kind` (its key), `move_service.rs` `Target` (a variant or reuse `StashTab`), `check_target`, `normal_tab` / `place_in_tab`, `Receiving`; tests in `item_move/move_service/tests/stash.rs` and `series.rs`, and the parsing tests of `move_request.rs`;
   - `models/saves.rs` (`StashInfo`) for any new field, with its serialization test.
4. **Contract and golden files**: `ItemLocation` of `doc/technical/openapi.yaml` (enum or pattern), `OccupiedCells.location` if hidden cells are served, `MoveDestination.place` (twice: single move and series item) if it is a destination, `StashInfo` for a new field; copy to `backend/testdata/openapi.yaml` and check with `cmp`; regenerate the golden files (see [Contract and golden files](#contract-and-golden-files)).
5. **`d2r-http`**: nothing specific (the routes serialize the DTOs); the contract tests (`backend/crates/d2r-http/tests/contract_golden.rs`, `src/contract/schema.rs`) validate the new key against the schema.
6. **Front end**:
   - `frontend/src/api.ts`: the new `StashInfo` field;
   - `StashDetail.vue`: add the key to `SPECIAL_TABS` and its i18n key to `SPECIAL_KEYS` if it is shown like Runes / Gems / Materials, or add the tab to `tabs` (built from `normalTabs` / `materialsTab`) and to `tabOrder`; a key missing from `tabs` still shows, as a tab of its own placed last and without a grid, so add it to give it its place. If it is a grid, add it to `layoutTabs` with its size;
   - `OwnerPanel.vue` (`tabs`) and `ItemMoveDialog.vue` (`places`, `GRID_SIZES`) if it is a destination;
   - `selection.ts` `PICKABLE` if its items can be picked;
   - `ownerLabel.ts` `locationLabel`: a key `stash-<name>` is translated as `stash.<name>`; add that i18n key;
   - `locales/en.ts` (defines the key) and `locales/fr.ts` (typed `Record<Key, string>`: `npm run build` fails without it);
   - tests first: `StashDetail.test.ts` (the tab chip, its count, its list), `ownerLabel.test.ts` (the label), `selection.test.ts`, `ItemMoveDialog.test.ts` / `OwnerPanel.test.ts` if it is a destination; `i18n.test.ts` checks the parity.

### Case C: a bigger grid

1. **`d2r-core`** (`backend/crates/d2r-core/src/placement.rs`): change the constant of `Grid` (`INVENTORY`, `PERSONAL_STASH`, `CUBE` or `SHARED_STASH_TAB`). Tests first:
   - `placement.rs` `tests` (`check_cell` at the new edge, `first_free_cell` on a full grid);
   - `placement/occupancy.rs` `tests` (the `grid` returned for each location);
   - `placement/packing.rs` `tests` if they rely on the size (`CUBE_CORNER`…);
   - `backend/crates/d2r-app/tests/grid_occupancy.rs` (reference saves).
   If the size depends on the save (e.g. only for an expansion character, or by game version), the constant becomes a function of the `Character` (or of the tab header): change `character_occupancy` / `stash_occupancy` accordingly and pass what they need.
2. **`d2r-save`**: nothing while columns and rows stay ≤ 15 (`LAST_CELL`); past that, the item layout changes ([new-save-format.md](new-save-format.md)).
3. **`d2r-app`**: nothing (the move uses `Grid` through the occupancy); the series tests in `item_move/move_service/tests/series.rs` that fill a grid (`NO_ROOM`) must be updated to the new capacity.
4. **Contract**: nothing (no grid size in the API).
5. **Front end**, all four places, tests first:
   - `CharacterLayout.vue`: the `grid('inventory', …, 10, 4)`, `grid('cube', …, 3, 4)`, `grid('stash', …, 10, 10)` calls (test `CharacterLayout.test.ts`: number of cells);
   - `StashDetail.vue` and `OwnerPanel.vue` `STASH_COLS` / `STASH_ROWS` (tests `StashDetail.test.ts`, `OwnerPanel.test.ts`);
   - `ItemMoveDialog.vue` `GRID_SIZES` (test `ItemMoveDialog.test.ts`; note that a `stash-tab-<n>` takes the fallback `[10, 10]`);
   - `freeSpace.ts` `GRIDS` (test `freeSpace.test.ts`: `total` and `free` of a mule, `RG-MULE-01`);
   - the CSS of the layout columns (`CharacterLayout.vue` `columnStyle`, `panelWidth`; `StashDetail.vue` `@container stash-sheet`) if the proportions no longer fit; record a visual choice in `ui-design.md`.
6. **Documents**: `business-rules.md` "Grids"; `data-model.md` (`ItemRecord`, "Meaning of `x` / `y`"); `architecture.md` (`placement`, sizes listed); `CLAUDE.md` "Item positions"; `functional-specification.md` (`EF-COF-*` "10 × 10 grids", `RG-MULE-01`); the user guide and its screenshots.

### Case D: a new equipment slot

Decide with the user how it is shown (where on the doll, its name in both languages) and what it takes (the code the game uses in `BodyLoc1` / `BodyLoc2` of `itemtypes.txt`).

1. **Game tables**: update `itemtypes.txt` of the codec tables (`backend/crates/d2r-save/donnees/codec/105/`) if the patch adds a body location code; `d2r-core` reads it through `SOURCES_105.itemtypes` (`placement/equipment.rs`). Procedure: [game-data-update.md](game-data-update.md).
2. **`d2r-save`** (`backend/crates/d2r-save/src/item_position.rs`): widen `SLOTS` (`1..=12`); test first: add the new slot to `PLACEMENTS` in its `tests` module (bits 35 to 52 written, nothing else changed) and to the out-of-range test.
3. **`d2r-core`**:
   - `placement/equipment.rs`: a `Slot` variant (numbered as in the saves), `Slot::ALL` (its length changes: `[Slot; 13]`), `Slot::code`, `other_hand` / `is_swap` if it is a hand; whether a mercenary can use it (`mercenary_slots`, `MercenarySlot` lists). Tests first in its `tests` module: `accepted_slot_numbers` of a type whose `BodyLoc` is the new code, `check_equip` accepted / refused (`WrongSlot`, occupied), `first_free_slot` order;
   - `placement/attributes.rs` `worn_in_use` (`1..=3 | 6..=10`, line 657): decide whether an item on the new slot is active, and in which weapon set; tests in its `tests` module (stats of a wearer with an item on the new slot); check the other users of `body_location`: `statistics/damage.rs` (`HANDS`), `statistics/defense.rs`, `statistics/skills.rs`, `source_stats` (sorts by `body_location`);
   - `scan_labels.rs`: `BODY_SLOTS` (one more key, in slot order) and its label; translations `location.slot.<name>` in `en.json` and `fr.json`. Test: `slot_name(13, …)` is no longer `?`.
4. **`d2r-app`**:
   - `item_move/move_request.rs`: nothing in the code (`Slot::from_number` follows `Slot::ALL`), but its test `an_equipment_slot_is_one_of_the_character_or_of_its_mercenary` and the refusal of slot 13 move to the new bound;
   - `error_messages/item_move.rs` and the translation `error.itemMove.request.slot` if the text names the range "1 to 12";
   - `scan/character_scan.rs`: nothing (hidden equipped items are served for any `Equipped(_)`); add a test with an item on the new slot if a reference save has one.
5. **Contract**: `MoveDestination.slot` and the slot of the series item (`maximum: 12` → new maximum, and the descriptions "1 head … 12 left swap hand"); the description of `ItemRecord.x`; golden files only if a reference save or a golden request uses the new slot.
6. **Front end**:
   - `dollSlots.ts`: an entry in `SLOTS` (`key`, `locations: [13]`, `x`, `y`, `w`, `h` on the 8 × 7 doll; enlarge `DOLL_COLS` / `DOLL_ROWS` if there is no room) and in `MERC_SLOTS` if the mercenary uses it;
   - `locales/en.ts` / `fr.ts`: `layout.slot.<key>`;
   - `ownerLabel.ts` finds the name through `SLOTS` (nothing to change); `CharacterLayout.vue` `hasSwap` and `CharacterDetail.vue` (the label after "—") follow;
   - tests first: `EquipmentDoll.test.ts` (the item drawn on its slot, drop on it emits its number), `CharacterLayout.test.ts`, `ownerLabel.test.ts` (`locationLabel('equipped', 13)`), `ItemMoveDialog.test.ts` (preview on the doll).
7. **Documents**: `data-model.md` slot table; `business-rules.md` "Equipment slots", "Active items", "Where an item lies" (1 to 12); `functional-specification.md` (`RG-DEP-06`); `api.md` if a parameter description changes; `CLAUDE.md` "Item positions" (the slot list); `ui-design.md` for the doll; the user guide.

### Case E: a new storage page of a character

1. **`d2r-save`** (`item_position.rs`): a `StoragePage` variant and its page number in `position_fields`; test first in its `tests` module (`PLACEMENTS`). `Item.page` needs nothing (it reads any value).
2. **`d2r-core`**:
   - `scan_labels.rs`: a `Location` variant, its `key`, `label`, and an arm in `character_location` (`Some(<page>) => Location::<New>`, before `Some(_) | None => Location::Other`); translations; tests in its `tests` module (`character_location` of an item stored on that page);
   - `placement.rs`: a `Grid` constant; `placement/occupancy.rs` `character_occupancy`: an arm; `has_cube`-like rules if the game opens the page only under a condition (then a refusal like `NO_CUBE`);
   - `placement/attributes.rs`: decide whether charms on that page are active (`charm_of_the_inventory` tests `page == Some(0)` only);
   - `placement/limited_charms.rs`: the "one unique per inventory" rule looks at `Location::Inventory` only; decide with the user.
3. **`d2r-app`**:
   - `scan/character_scan.rs` `is_grid`: add the location (hidden cells and hidden items of that grid served for the layout);
   - `item_move/save_items.rs` `movable`: add it to `(Mode::Stored, Location::Inventory | Location::Cube | Location::Stash)` (line 134), otherwise it stays `SOURCE_NOT_ALLOWED`;
   - `item_move/move_request.rs` `place_kind`: its key → `Place::Grid(StoragePage::<New>)`;
   - `item_move/move_service.rs`: `grid_location` and `Save::place` (the page number, third copy), `place_in_grid` conditions;
   - tests first: `scan/character_scan.rs` tests (`places(...)` of a save with an item there), `save_items.rs` tests, `move_request.rs` tests (the key parsed), `item_move/move_service/tests.rs` and `series.rs` (preview and move into the new grid, refusals).
4. **Contract**: `ItemLocation` enum, `OccupiedCells.location` enum, `MoveDestination.place` enum (single and series), with their descriptions; golden files.
5. **Front end**: `CharacterLayout.vue` (`GridKey`, a `grid(...)` panel in `columns`), `CharacterDetail.vue` `ORDER` (**mandatory**: a key outside `ORDER` is dropped from the list), `ItemMoveDialog.vue` `places` and `GRID_SIZES`, `selection.ts` `PICKABLE`, `freeSpace.ts` `GRIDS` if it counts in the free room of mules (`RG-MULE-01`, user decision), i18n `group.<key>` (used by `locationLabel` and `groupLabel`) and `layout.<key>`; tests in `CharacterLayout.test.ts`, `CharacterDetail.test.ts`, `ItemMoveDialog.test.ts`, `selection.test.ts`, `ownerLabel.test.ts`, `freeSpace.test.ts`.
6. **Documents**: `business-rules.md` "Where an item lies" (pages), "Grids", the item move destinations; `functional-specification.md` (`RG-DEP-03`, `RG-DEP-04`, `EF-PERS-*`); `data-model.md` values of `location`; `architecture.md`; `CLAUDE.md` "Item positions"; the user guide.

### Case F: a new section or item list in a save

This changes the layout of the file: read [new-save-format.md](new-save-format.md) for the version handling (`CodecTables::for_version`, a layout that depends on the version), then:

1. **`d2r-save`**:
   - `.d2s` (`character.rs`): read the new section where the game writes it, behind a version test if older saves do not have it. A section with a marker: a constant `…_MARKER`, `expect_marker` with a new `Section` variant (`error.rs`: its `Display` for the logs; `d2r-app/src/error_messages.rs` maps it to a translation key `error.read.missingSection.<name>`, to add to both translation files). An item list: a field in `Character` (`Vec<Item>` and `Option<ItemListSpan>` if it can be grafted), filled in `read_items`, and `Default` written by hand (the `impl Default for Character`);
   - `.d2i` (`stash.rs`): a block that is not a tab stops `read_d2i` today; read it explicitly and keep `StashTab` indexes stable (the buffer and the move use `StashTab::index`);
   - graft (`graft.rs`): a `ListKind` variant and its arm in `read_list` if items can be moved to or from it;
   - tests first: the `tests` module of `character.rs` builds whole saves (`tail: [corpses(&[]), b"jf"…].concat()`): add the new section; `tests/reference_saves.rs` and `tests/golden_parse.rs` with a save of the new version (the `parse/` golden format gets a new key: see its README); `tests/graft.rs` for a graft into the new list.
2. **`d2r-core`**: a `Location` (as in case B or E), and `move_buffer::ItemList` if the buffer may reference items of the new list.
3. **`d2r-app`**:
   - `scan/character_scan.rs` `readable`: chain the new list in `located` (`fixed(&character.<list>, Location::<New>)`) **at the end**, after the golem: inserting it earlier renumbers every compact item after it;
   - `item_move/save_items.rs` `character_items`: the same list in the same place (an `Origin` variant, `list`, `movable`, `listed`);
   - `item_move/move_service.rs`: `lists_of` (the read-back after a move compares every list: the new list must be in it), `ItemList::index`, `Receiving`, `worn_list` / `check_target` if it is a destination;
   - `item_move/reference_key.rs`: the list name in a reference key (`character`, `mercenary`, `tab<index>`), with its parsing test;
   - tests: `character_scan.rs`, `save_items.rs`, `move_service/tests.rs`, `buffer.rs`, `reference_key.rs`.
4. **`d2r-infra`** (`json_move_buffer_store.rs`): the `list` value in `move-buffer.json` (today `character`, `mercenary`, `stashTab`); an unknown list makes the whole buffer file unreadable (it starts empty, `storage.md`): add the value and its round-trip test.
5. **Contract, front end, documents**: as in case E for the location; `storage.md` for the buffer list value; `business-rules.md` "Where an item lies" (the lists of a `.d2s`) and "Shared stashes".

## Contract and golden files

When a location key, a `StashInfo` field or a move parameter changes:

1. Edit `doc/technical/openapi.yaml` (`ItemLocation`, `OccupiedCells`, `MoveDestination`, the series item, `StashInfo`), then copy it: `cp doc/technical/openapi.yaml backend/testdata/openapi.yaml` and check `cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml`.
2. Regenerate the golden files (only after an intended change of the output):
   ```bash
   export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
   cd backend
   D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast
   ```
   Run it twice if a read-only test failed before its writer (`backend/testdata/golden/README.md`). Review `git diff backend/testdata/golden` line by line: a `location` or a `locationLabel` that changed for an item that did not move is a bug (often a numbering shift, see the three facts above). A new key written by a test goes in its alphabetical place.
3. A new route request (e.g. a preview into the new place) is added as a file holding only its `request` and its name in `API_REQUESTS` of `d2r-replay`; the update mode writes its response.
4. Commit the contract and the golden files with the change that explains them.

## Checks

1. Through the runners (`rust-test-runner`, `frontend-test-runner`), never by hand in the main session:
   - `cd backend && cargo.exe xtask verify --without-mutants` (fmt, clippy, tests, coverage, `cargo deny`);
   - `cd frontend && npm run test:coverage && npm run build` (`vue-tsc` catches a missing `fr` key).
2. A server on a **copy** of the saves (see [Running without touching the real saves](../development/development.md#running-without-touching-the-real-saves)): temporary `settings.json`, a port other than 8080, `--d2r.tray=false`, a copy of `frontend/dist/`; stop it with `--quit` and the **same** `--d2r.settings-file` (otherwise it stops the user's own instance).
3. Compare with the game, on the copy, for the new place:
   - the item appears at the same place (grid cell, doll slot, tab) and with the same label as in the game;
   - the counts of the stash header (`tabCount`, runes, gems, materials) and of the character;
   - a move into and out of the new place, then the file opened again in the game (on a copy installed for the test only, with the user's agreement): the item is where the preview said, nothing else moved;
   - the free room of a mule (Characters tab) if a grid size changed;
   - a save of the previous version still reads the same (no change in `git diff backend/testdata/golden` for the old reference saves).

## Documents to update

| Document | What to write |
|---|---|
| [business-rules.md](../functional/business-rules.md) | "Grids", "Where an item lies" (modes, pages, slots, lists of a `.d2s`), "Equipment slots", "Active items", "Shared stashes" (tab types), the item move bullets (sources, destinations), each with its source (save format, table and column, or "deduced from the game") |
| [functional-specification.md](../functional/functional-specification.md) | `EF-COF-*` (stash tabs, layout), `EF-PERS-*` (character layout), `RG-DEP-03` / `RG-DEP-04` / `RG-DEP-05` / `RG-DEP-06` (sources, destinations, grids, slots), `RG-MULE-01` (free room), `EF-SCAN-02` (formats) |
| [data-model.md](../technical/data-model.md) | values of `location`, meaning of `x` / `y`, slot table, `OccupiedCells`, `StashInfo`, `MoveDestination` |
| [api.md](../technical/api.md) | the move destinations and their errors; `StashInfo` fields of `/stashes` |
| `openapi.yaml` (both copies) | see [Contract and golden files](#contract-and-golden-files) |
| [storage.md](../technical/storage.md) | `move-buffer.json` `list` values (case F) |
| [architecture.md](../technical/architecture.md) | `placement` (grid sizes), `scan_labels`, `stash` / `character` reading, new modules |
| [frontend.md](../technical/frontend.md) | the views touched (`CharacterLayout`, `StashDetail`, `OwnerPanel`, `ItemMoveDialog`, `dollSlots`), new i18n keys |
| [ui-design.md](../technical/ui-design.md) | the place of the new slot on the doll, the new tab chip or grid |
| [user-guide.md](../functional/user-guide.md) | the new place in the character or stash sheet and in the Transfer tab; screenshots retaken (`doc/functional/images/user-guide/`), PDF regenerated (`npm run user-guide:pdf`) |
| [testing.md](../development/testing.md) | "Current state" once the runner is green |
| `README.md` | only if a limitation or the supported game version changes |
| `CLAUDE.md` | "Item positions" (slot numbers 1 to 12, grid sizes 10×4 / 10×10 / 3×4) |
| this file | any new place where locations are hard-coded |

## Pitfalls

- **Numbering**: the scan (`character_scan` / `stash_scan`) and the move (`save_items`) number items in two loops; they must skip and order exactly the same lists and tabs. Put a new list after the existing ones. Compact items are named by that number (`<owner>#<n>`), favourites and buffer references by the game identifier or the byte range.
- **Page numbers in three places**: `character_location`, `position_fields`, `Save::place`. Missing one gives a move that writes page 4 but simulates page 0 in a series, or a scan that lists the moved item under **Other**.
- **Never rename an existing location key**: it is stored in `favourites/<list>.json` (`lastSeen.location`) and the front end matches keys literally (`ORDER`, `PICKABLE`, `SPECIAL_TABS`, `GRID_SIZES`, `locationLabel`); an old key would show as a raw i18n key.
- **Every key the backend can send must be known to the front end**: `StashDetail.vue` shows an unknown stash key in a tab of its own, placed last and without a grid, `CharacterDetail.vue` drops an unknown character key. Update the front end in the same feature as the backend.
- **Front-end grid sizes are duplicated** (four places, see above) and the API carries none.
- **Bit widths**: column, row and slot are 4 bits (0 to 15), the page 3 bits (page + 1, so 0 to 6), the tab size 16 bits (`TabTooLarge` past 65 535 bytes). Past these, it is a save format change.
- **Hidden items**: a new grid must be in `is_grid` (`character_scan.rs`) or the `StashTab(_)` filter of `stash_scan.rs`, otherwise its hidden potions take no cell in the layout and a move may be previewed onto them; and `check_hidden` refuses a hidden item to any `.d2i`, which covers a new stash tab.
- **Two languages**: a location label is in the **interface** language (`languages.ui`, `Owner.ui`, `t()`), not the item language.
- **Translations**: a backend label goes into `en.json` and `fr.json` (same keys, sorted, used as a literal); a front-end key into `locales/en.ts` and typed in `locales/fr.ts`.
- **Lints**: `unreachable_pub` (a new helper not leaving its crate is `pub(crate)`), `clippy::cast_possible_truncation` (read bits with `read_bits_u8::<N>`, convert with `u8::try_from`, as `place` does for a cell).
- **Coverage**: `TabKind::Unknown` and `Location::Other` arms must stay covered; a new arm needs its own test, also in the exhaustive tests that list every `Location` (`placement/occupancy.rs` tests list them for `NotAGrid`).
- **Golden key order**: a key added to a golden JSON written by a test goes in its alphabetical place (`cargo test --workspace` turns `preserve_order` on, cargo-mutants does not).
- **Windows only**: no `cfg(not(windows))`; test saves are copies in a temporary folder, never a file outside `backend/`.
- **Reference saves** are never modified: alter an in-memory copy; a new one is added only with the user's approval.

## Checklist

- [ ] Case identified on a copy (tab type byte, mode / slot / page / column / row of the item); bit widths still fit, otherwise [new-save-format.md](new-save-format.md)
- [ ] Decisions asked to the user and written in `business-rules.md` (listed, counted, movable, destination, active, shown where)
- [ ] `d2r-save`: `TabKind` / `StoragePage` / `SLOTS` / sections / `ListKind`, tests first
- [ ] `d2r-core`: `Location` (key, label, `character_location` / `materials_location`), translations en + fr, `Grid`, occupancy, `Slot`, `worn_in_use`, `ItemList`
- [ ] `d2r-app`: scan (`character_scan`, `stash_scan`, `is_grid`, hidden items, counters, `StashInfo`), `save_items` (same numbering, `Origin`, `movable`, `listed`), `move_request` `place_kind`, `move_service` (`Target`, `check_target`, `grid_location`, `Save::place`, `lists_of`), `reference_key`, error messages
- [ ] `d2r-infra`: buffer list value, if a new list
- [ ] Contract (`ItemLocation`, `OccupiedCells`, `MoveDestination` ×2, `StashInfo`), both copies identical (`cmp`), golden files regenerated and reviewed
- [ ] Front end: `api.ts`, `ownerLabel.ts`, `dollSlots.ts`, `CharacterLayout.vue`, `CharacterDetail.vue` `ORDER`, `StashDetail.vue` tabs, `OwnerPanel.vue`, `ItemMoveDialog.vue` (`places`, `GRID_SIZES`), `freeSpace.ts`, `selection.ts`, i18n en + fr, tests first
- [ ] Runners green: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`
- [ ] Checked on a copy of the saves against the game (place, label, counts, a move in and out)
- [ ] Documents updated (table above), user guide screenshots and PDF if the screen changed
