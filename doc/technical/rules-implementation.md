# Implementation of the business rules

[← Index](../../llm.md)

Where each rule of [business-rules.md](../functional/business-rules.md) is realised: crates, modules, functions, types, fields and codes of the API, and the decisions with their date. The rule itself, its source in the game and what was checked in the game stay in the business rules. The sections carry the titles of the business rules.

Being filled (Backlog task TASK-70): only the sections below are separated so far; the others still mix both in the business rules.

## Archiving
- **Game running** (`RG-ARC-04`): `GameProcess` reads the Windows process list, through `sysinfo`; the move is made anyway when `force` is used.

## Archive folders
- `backup` was kept for the versions set aside by the restores on 2026-12-16; it is an ordinary name again (user decision, 2026-12-17).

## Miscellaneous items
User decisions, 2026-12-14.
Feature "hidden consumables". Requirement: `RG-OBJ-01`.

- **Which items**: `d2r-core` `codec_tables` `ItemBase.misc_item`, from `MISC_ITEM_TYPES` and `REAL_QUEST_ITEMS`.
- **Setting**: `showMiscItems`. Off: `d2r-app` `scan::MiscItems::Hidden`; on: `MiscItems::Listed`.
- **Hiding**: `scan::is_hidden` keeps them out of `items`, of the search index, of the counts and of the export.
- **Cells**: exposed in `hiddenCells`.
- **Served as full records for the layouts only** (`d2r-app` `scan::character_scan`: only the grids and the equipment of the character):
  - the hidden items of the grids and of the equipment of a character: `CharacterDetail.hiddenItems`;
  - those of the normal tabs of a shared stash: `StashDetail.hiddenItems` / `hiddenCells`;
  - those of the belt, of the cursor, stored elsewhere, of a corpse and of the materials tab are not served.
- **Scan**: the setting is an input of the scan, like the languages: it enters the fingerprint, so a change scans again.

## Inventory export
Code: `d2r-app` `export`.

- The export reads the items of the snapshot, so the hidden items are left out while the setting `showMiscItems` hides them.
- `Sheet::of` gives the sheet of an item, or none for the potions (category `Potion`) and the throwing potions (`ItemBase.throwing_potion`), never exported (user decision, 2026-12-15).

## Item move

### Item id
Backlog task TASK-49, user decisions 2026-12-16.

- The 32 bits are read by `d2r-save` `Item::identifier`.
- `d2r-app` `item_move::item_key::ItemKey`, `scan::item_keys::ItemKeys`, resolved by the facade through the snapshot.

### Compact items
User decision 2026-12-16.

- Moving out of its own save: `COMPACT_ITEM_STAYS_IN_FILE`, `move_service::check_compact`.
- Into the buffer: `COMPACT_ITEM_NOT_BUFFERABLE`.

### Refusals and their API codes
Messages in the interface language. Warnings never refuse a move in the API. Details of the contract: [api.md](api.md#item-move).

| Code | Status | Cause | Requirement |
| --- | --- | --- | --- |
| `SOURCE_NOT_ALLOWED` | 409 | belt, cursor, ground, stored elsewhere, corpse, iron golem, stack of the materials tab | `RG-DEP-03` |
| `CUBE_LEAVES_CHARACTER`, `CUBE_INTO_ITSELF` | 409 | | `RG-DEP-01` |
| `HIDDEN_ITEM_TO_SHARED_STASH` and, for the buffer, `HIDDEN_ITEM_NOT_BUFFERABLE` | 409 | | `RG-DEP-18` |
| `COMPACT_ITEM_STAYS_IN_FILE` and, for the buffer, `COMPACT_ITEM_NOT_BUFFERABLE` | 409 | | `RG-DEP-19` |
| `VERSION_MISMATCH` | 409 | | `RG-DEP-09` |
| `NO_CUBE` | 409 | | `RG-DEP-04` |
| `UNIQUE_CHARM_ALREADY_IN_INVENTORY` | 409 | | `RG-DEP-02` |
| `UNKNOWN_SIZE`, `NO_ROOM`, `CELL_REFUSED` | 409 | | `RG-DEP-05` |
| `EQUIP_REFUSED` | 409 | | `RG-DEP-06`, `RG-DEP-07` |
| `ITEM_CHANGED` | 409 | | `RG-DEP-11` |
| `SAVE_UNREADABLE` | 409 | | `RG-DEP-16` |
| `NOT_FOUND` | 404 | owner, item, stash tab, archive folder | |
| `BAD_REQUEST` | 400 | a place the save does not have, a slot for a grid, a cell for a slot, an empty series, a malformed identifier | |
| `MOVE_FAILED` | 500 | graft impossible or read-back check failed, nothing written | `RG-DEP-13` |
| `IO_ERROR` | 500 | the rewrite failed; the saves are put back | `RG-DEP-13` |

The codes from `SOURCE_NOT_ALLOWED` to `SAVE_UNREADABLE` are all 409.

### Horadric Cube
User request, 2026-12-12. Requirement: `RG-DEP-01`. The cube is the base `box`.

| Refusal | Code |
| --- | --- |
| to another character or to a shared stash | `CUBE_LEAVES_CHARACTER` |
| into the cube | `CUBE_INTO_ITSELF` |
| to the equipment or the mercenary, which already refuse it | `EQUIP_REFUSED` |

### One unique per `carry1` group per inventory
User request and decisions, 2026-12-12; the report of an inventory that already holds several uniques: user decision, 2026-12-12. Requirement: `RG-DEP-02`.

- **Refusal**: `UNIQUE_CHARM_ALREADY_IN_INVENTORY`.
- **Report of an inventory that holds several uniques of one group**: `GET /api/character` gives `inventoryCarryConflicts`, one entry per group held more than once, with the `ItemRecord.id` of its items in their order in the save, empty when there is none (`d2r-core` `placement::limited_charms::inventory_conflicts`).

## Active items

### Which items are active
Choices of the orchestrator, 2026-12-12.

### An item counts only if its wearer can use it
User decision of 2026-12-14.

- `d2r-core` `placement::attributes` is the single place that decides the items counted, so everything that counts items follows it.
- Required level: `DescribedItem.level_req`, `describe` `item_required_level`.
- Required strength and dexterity: `describe::required_attributes`.
- The rounds stop at a fixed point, deterministic.

## Statistics of a wearer

### Resistances
User decisions of 2026-12-13 ("Anya's scrolls", then "Anya's scrolls by difficulty").

**Where the scrolls are read**: `Character.anya_scrolls` (`d2r-save` `read_quests`):

- after the `Woo!` marker of the `.d2s`, a version (4 bytes) and a size (2 bytes), then 96 bytes of quest data per difficulty;
- the 16-bit word of "Prison of Ice" (act 5, quest 3) is at offset 74 of each (`Character.quests[difficulty][23]`);
- the scroll read is its bit 7 (`0x0080`, a flag of this quest, not bit 0 "completed");
- same layout in versions 97 to 105;
- on Eikar, bits 7 to 10 are all set.
