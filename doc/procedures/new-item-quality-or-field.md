# New item quality or new per-item field

[← Index](../../llm.md)

Manual procedure for a developer: what to change, by hand and in which order, when a patch of Diablo II: Resurrected adds an **item quality** (as *Reign of the Warlock* added `Tempered`, saved value 9) or a **new field saved inside each item** (a new flag, a new value between the known fields, a new optional block) that the application must read and, often, show. The symptoms today: items of the new quality, or every item carrying the new field, make their item list unreadable (the Scans tab shows "Item 'xyz' unreadable (bit N): …" for the file, the items after it are missing), or, in the rare case where the misaligned reading still ends cleanly, an item shows wrong values without any error. For the general steps of a patch (spot the problem, work on a copy, get the new tables), first read [game-data-update.md](game-data-update.md); its section "How an item is stored in a save" explains why the reader cannot skip what it does not know.

Related procedures: [new-item-type.md](new-item-type.md) (a new base family), [new-item-location.md](new-item-location.md) (a new storage place), [new-save-format.md](new-save-format.md) (a new save version: a new per-item field almost always comes with one), [new-language.md](new-language.md).

## Contents

- [How the quality and the per-item fields are read today](#how-the-quality-and-the-per-item-fields-are-read-today)
- [Impact by layer](#impact-by-layer)
- [What happens today with an unknown quality](#what-happens-today-with-an-unknown-quality)
- [Procedure A: a new quality](#procedure-a-a-new-quality)
- [Procedure B: a new per-item field](#procedure-b-a-new-per-item-field)
- [Contract and golden files](#contract-and-golden-files)
- [Checks](#checks)
- [Documents to update](#documents-to-update)
- [Pitfalls](#pitfalls)
- [Checklist](#checklist)

## How the quality and the per-item fields are read today

Everything happens in `backend/crates/d2r-save/src/item.rs`. An item is a run of bits without any length field: each field's width is known by the code, so **one bit too many or too few shifts every following field**, of this item and of the next items of the list.

`read_item` (item.rs:484) reads the 32 bits of flags, builds an `Item` with `Item::new` (item.rs:403, every field at its default), then calls `read_compact` (item.rs:520) for a compact item (runes, gems, potions…: flag `FLAG_COMPACT`) or `read_complete` (item.rs:547) otherwise, aligns to the next byte, reads the socketed items that follow (each one a full item, read recursively by `read_item`), and records `byte_range`, the bytes the item occupies, socketed items included.

Order of the fields of a **complete** item (`read_complete`), with their widths:

| # | Field | Width | Code | Stored in `Item` |
|---|---|---|---|---|
| 1 | flags | 32 | `read_item` | `flags` (`ItemFlags`, without `FLAG_LOW_QUALITY` and `FLAG_0X80000`, `REMOVED_FLAGS`) |
| 2 | format version | 3 (1 + 2) | `read_format_and_position` | not kept |
| 3 | position: mode, body location, column, row, page + 1 (on the ground: mode, x 16, y 16) | 3 + 4 + 4 + 4 + 3 | `read_position` | `mode`, `body_location`, `x`, `y`, `page` |
| 4 | base code | Huffman | `read_code` | `code` |
| — | *item bought from the player (`FLAG_LOW_QUALITY`): stops here* | | | `quality = Inferior { row: None }` |
| 5 | number of socketed items | 3 | | returned, then `filled_sockets` |
| 6 | game identifier | 32 | | `identifier` |
| 7 | item level | 7 | | `level` (at least 1) |
| 8 | **quality** | **4** | `Quality::from(read_bits_u8::<4>())` (item.rs:563) | `quality` (via step 11) |
| 9 | graphic variant, announced by a bit | 1 + 3 | | `graphic` |
| 10 | automatic affix, announced by a bit | 1 + 11 | | `auto_affix` |
| 11 | **data of the quality** | depends on the quality | `read_quality_data` (item.rs:660) | `quality: QualityData` |
| 12 | runeword number (flag `FLAG_RUNEWORD`) | 16 | | `runeword_id` |
| 13 | ear (flag `FLAG_EAR`) or personalized name (flag `FLAG_PERSONALIZED`) | 3 + 7 + name / name | `read_ear`, `read_name` (7-bit characters up to v97, 8-bit after) | `ear_level`, `ear_name` / `personalized_name` |
| 14 | realm data, announced by a bit | 1 (+ 128) | `read_realm_data` | skipped |
| 15 | armour: defense, then durability; weapon: durability; gold: amount | `Save Bits` of stats 31, 73, 72 | `read_value`, `read_durability`, `read_gold` | `defense`, `max_durability`, `durability` |
| 16 | quantity: a presence bit since v105, stackable bases before | (1 +) 9 | `read_quantity` | `quantity` |
| 17 | number of sockets (flag `FLAG_SOCKETED`) | `Save Bits` of stat 194 | | `total_sockets` |
| 18 | set bonus mask (quality `Set` only) | 5 | (item.rs:594) | `set_bonus_mask` |
| 19 | own stats, until stat 511 | 9 per id + `Save Param Bits` + `Save Bits` | `read_stats` | `stats` |
| 20 | one stat list per bit of the set bonus mask | | | `set_bonus_stats` |
| 21 | runeword stats (flag `FLAG_RUNEWORD`) | | | `runeword_stats` |
| 22 | chronicle (v100+, flag `FLAG_CHRONICLE`) | 16 (+ 32 + 4) + 64 per entry | `read_chronicle` | skipped |
| 23 | stack size (v100–101: codes of `STACKABLE_V100`; v102+: a presence bit) | (1 +) 8 | `read_stack_size` | `stack_size` |

A **compact** item (`read_compact`) has only: flags, format, position, code (or ear), gold amount for a gold item, quest difficulty for a quest item that has one, realm data and stack size. It has no quality: `Item::new` leaves `QualityData::Normal { charm_affix: None }`.

Data of each quality (`read_quality_data`, item.rs:660–691; `QualityData`, item.rs:158–200):

| Saved value | `Quality` | `QualityData` | Bits read after the 4 bits of quality |
|---|---|---|---|
| 1 | `Inferior` | `Inferior { row: Some(u8) }` | 3 (row of `lowqualityitems.txt`) |
| 2 | `Normal` | `Normal { charm_affix }` | charm: 1 + 11; body part (not a player's): 10 skipped; scroll or book: 5 skipped; otherwise 0 (`read_normal_data`) |
| 3 | `Superior` | `Superior { row }` | 3 |
| 4 | `Magic` | `Magic { prefix, suffix }` | 11 + 11 |
| 5 | `Set` | `Set { row }` | 12 (row of `setitems.txt`); also the 5-bit bonus mask at step 18 |
| 6 | `Rare` | `Rare(RareAffixes)` | 8 + 8 (name words), then 3 × (prefix, suffix), each 1 bit + 11 if present |
| 7 | `Unique` | `Unique { row }` | 12 (row of `uniqueitems.txt`) |
| 8 | `Crafted` | `Crafted(RareAffixes)` | as rare |
| 9 | `Tempered` | `Tempered(RareName)` | 8 + 8 (name words only, `read_rare_name`) |
| 0, 10–15 | `Unknown(u8)` | `Unknown(u8)` | **0** |

`Quality` is converted back to its saved value by `impl From<Quality> for u8` (item.rs:137), and `QualityData::kind()` (item.rs:204) gives the `Quality` of the data.

The **item move** never re-encodes an item: `graft.rs` (character file) and `stash_graft.rs` (shared stash) cut and insert the bytes of `Item::byte_range`, and `item_position.rs` only rewrites the position bits (bits 35 to 52, `POSITION_START`). Before a move, `read_one_item` (item_position.rs:108) re-reads the moved bytes and refuses them if the reading does not end exactly at their end (`MoveError::ExtraBytes`). The move also refuses a character whose item lists did not read completely (`character.item_error`, `d2r-app/src/item_move/move_service.rs` and `buffer.rs`). So a new quality or field needs no change to the move code, but **its reading must be exact**: a wrong width gives wrong `byte_range` values, and the item cut out would not be the whole item. The content hash of the move buffer (`d2r_core::move_buffer::content_hash`) hashes the item's bytes, position bits excluded, so a new field is covered by it without any change.

## Impact by layer

| Layer | New quality | New per-item field |
|---|---|---|
| **`d2r-save`** | `Quality` (new arm, `From<u8>`, `From<Quality> for u8`), `QualityData` (new variant holding exactly the saved data, `kind()`), `read_quality_data` (new arm reading the data); the doc comments of `Unknown` ("0, 10 to 15") | `read_complete` and/or `read_compact` (read the field at its exact place, gated by `version` when it comes with a save version), a `FLAG_*` constant and an `ItemFlags` method for a new flag, a field of `Item` and its default in `Item::new` when it is kept |
| **`d2r-core`** | `describe/described_item.rs` `quality()` (key and label), `describe/name.rs` `own_name` (name of the item), `describe/required_level.rs` (level given by the quality), and every `match item.quality` with a `_` arm that should know it (list below); `translations/en.json` and `fr.json` (`quality.<key>`) | `DescribedItem` (new field, filled by `describe_item`) when it is exposed; a property line, a name or a requirement when it changes them |
| **`d2r-app`** | `scan/item_search.rs` `QUALITY_ORDER` (facet and sort order), `export/sheet.rs` `Sheet::of` (and a new `Sheet` if it gets its own sheet), `scan/stash_scan.rs` (counts by quality key, only if it counts as unique / set) | search text (`scan/search_index.rs` `append_item`), a filter (`ItemQuery`), an export column (`export/rows.rs`), the favourites snapshot (`favourites/favourite_items.rs`, `favourite_list.rs`) when the field is needed there |
| **`d2r-infra`** | none (the favourites store keeps the quality key as a string) | only if the field is persisted in the favourites snapshot (`json_favourites_store.rs` tests) |
| **`d2r-http`** | none (`quality` is a free string in `ItemParams`, `router.rs:553`) | a query parameter in `ItemParams` / `items()` (`router.rs`) for a new filter |
| **`d2r-server`** | none | none |
| **Contract / golden** | `Quality` and `QualityFacetKey` enums of `openapi.yaml` (×2), `ExportSheet` enum if a sheet is added; golden files change only if a reference save holds such an item | `DescribedItem` schema (`required` + `properties`, `additionalProperties: false`), `FavouriteItem` if persisted; every `describe/` and `api/` golden file holding items changes; `parse/` only if `golden_parse.rs` writes the field |
| **Front, internal** | `style.css` (`--q-<key>` variable and `.q-<key>` class): nothing else, the labels come from the backend | `api.ts` (`DescribedItem`, `FavouriteItem`), the component that shows it (`ItemTooltip.vue`, a badge rule in `itemBadges.ts`, `ItemsView.vue` filter), i18n `locales/en.ts` and `fr.ts`, test fixtures |

## What happens today with an unknown quality

Read from the code (a value outside 1–9 of the 4-bit field, `Quality::Unknown(value)`):

| Layer | What the code does | Where |
|---|---|---|
| Reading | `Quality::from` maps 0 and 10–15 to `Unknown(value)`; `read_quality_data` returns `QualityData::Unknown(value)` and reads **no bit**. Reading then goes on with step 12 (runeword…). If the game wrote data for this quality, every following field is shifted: most often a later step fails (`UnknownStat`, `EndOfFile`, `InvalidHuffmanCode` on the next item's code), wrapped in `ReadError::UnreadableItem { code, bit, cause }` (item.rs:501). If the shifted bits happen to read cleanly, the item is read with wrong values and **no error** | item.rs:119–135, 688, test `an_unknown_quality_has_no_data` |
| Item list after an error | `read_item_list` collects with `?`: the **whole list** holding the item is lost (items read before it in the same list included), and, for a character, the lists after it too (corpse, mercenary, golem); the lists before are kept in the `Character`, the error goes into `character.item_error`. For a shared stash, the tab's list is lost and its `error` set; the other tabs are read | item.rs:460–480, character.rs:261–295, stash.rs:101–121 |
| Scan | the save is listed with its error (`CharacterInfo.error` / `StashInfo.error`), in the interface language: "Item '{code}' unreadable (bit {bit}): {cause}" (`error.read.unreadableItem`) | `d2r-app/src/scan/character_scan.rs:228`, `error_messages.rs:268` |
| Move | refused for a character whose `item_error` is set | `item_move/move_service.rs:383`, `item_move/buffer.rs:510` |
| Description (item read without error) | key `unknown`, label "Unknown" / "Inconnu" (`quality.unknown`), unless the item is a runeword (label of the runewords); name: that of the base (`QualityData::Unknown(_) => None` in `own_name`); required level: base, sockets and skills only (`_ => 0` in `required_level`); no unique / set row (`_ => (None, None)`) | `describe/described_item.rs:241`, `describe/name.rs:67`, `describe/required_level.rs:92`, `described_item.rs:129–133` |
| Search | the label "Unknown" / "Inconnu" is in the searched text (`append_item`); facet key `unknown`, placed **last** (`ordered`: `usize::MAX` for a key missing from `QUALITY_ORDER`); sort by quality: rank 99 (`OTHER_QUALITY_RANK`), after every known quality; `quality=unknown` filters them (no validation of the parameter) | `scan/search_index.rs:148–171`, `scan/item_search.rs:18–23, 129–133, 225–227, 278–282` |
| Grouping | `item:<id>` (no unique / set row, not a runeword) | `scan/item_search.rs` `group_key` |
| Export | sheet "Normal" (`_ => Sheet::Normal`); the Quality column holds the label | `export/sheet.rs:109`, `export/rows.rs:49` |
| Stash counts | counted neither as unique nor as set | `scan/stash_scan.rs:155–156` |
| Favourites | snapshot `quality: "unknown"` saved in the list file | `favourites/favourite_items.rs:190` |
| Contract | `unknown` is already in the `Quality` and `QualityFacetKey` enums | `openapi.yaml` (`Quality`, `QualityFacetKey`) |
| Front | `qualityClass('unknown', false)` gives `q-unknown`, which **has no rule** in `style.css`: the name, the tile border (`currentColor`), the type pictogram tint and the facet chip keep the inherited colour (the text colour `--text`); the label shown is the backend's | `frontend/src/store.ts:90–92`, `style.css:336–366`, `ItemsView.vue:214`, `ItemTypeIcon.vue:37` |

A new **field** unknown to the reader has no "unknown" path at all: the reader does not know it is there, so its bits are read as the next fields (same consequences as the first row).

## Procedure A: a new quality

The example below calls the new quality `Mythic`, saved value 10, key `mythic`, holding a 12-bit row of a hypothetical `mythicitems.txt`: replace with the real name, value and data. Work on a branch `feature/<short-name>` with its Backlog task, in TDD (red, green, refactor; 100 % line and branch coverage), see [testing.md](../development/testing.md).

### A1. Find the saved layout

1. Make, in the new game version, a few items of the new quality (identified and not, on different bases: armour, weapon, ring, charm if possible), save, and copy the `.d2s` to a temporary folder (never the real saves).
2. Find what the game writes after the 4 bits of quality: the community decoders of the new version ([ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs), D2ItemToolkit, listed in [game-data-update.md](game-data-update.md)) are the quickest source. Otherwise, dump the item's bits: the reading fails at a known bit (`UnreadableItem { bit }`); compare with an item of a known quality on the same base, field by field, using the table above.
3. Write down: the saved value, the widths and meaning of each data field, whether it changes something later in the item (as `Set` adds the 5-bit bonus mask at step 18), and the game table its numbers refer to.

### A2. `d2r-save`: read the quality

File `backend/crates/d2r-save/src/item.rs`. **Tests first**, in its `#[cfg(test)] mod tests`:

- extend `reads_the_quality_of_an_item` (table `(bits, data_bits, quality)`): add `(10, 12, Quality::Mythic)` and move the `Unknown` example to a value still unknown (`(12, 0, Quality::Unknown(12))` stays valid for value 10); the test checks that the next item (a rune) starts at the right byte, which proves the width;
- add a test like `reads_the_name_of_a_tempered_item`: build the item with `complete_item(IDENTIFIED, "amu", 10)` then `.write(<row>, 12)`, `.write(0, 2)` (realm and quantity bits), `.write(STAT_TERMINATOR, 9)`, `.write(0, 1)`, and assert `QualityData::Mythic { row }`;
- add the pair to `quality_belong_to_their_quality`; `a_quality_gives_back_its_saved_value` already loops over 0..16.

Then the code:

```rust
pub enum Quality {
    // …
    /// Tempered item (9).
    Tempered,
    /// Mythic item (10).
    Mythic,
    /// Value outside those of the game (0, 11 to 15).
    Unknown(u8),
}
// From<u8>:            10 => Quality::Mythic,
// From<Quality> for u8: Quality::Mythic => 10,

pub enum QualityData {
    // …
    /// Mythic item: row of `mythicitems.txt` (12 bits).
    Mythic {
        /// Row of the mythic item.
        row: u16,
    },
    /// Value outside those of the game (0, 11 to 15): no data.
    Unknown(u8),
}
// kind():              QualityData::Mythic { .. } => Quality::Mythic,
// read_quality_data(): Quality::Mythic => QualityData::Mythic { row: reader.read_bits_u16::<12>()? },
```

Read with `read_bits_u8::<N>` / `read_bits_u16::<N>` (the lint `clippy::cast_possible_truncation` refuses a truncating `as`). If the quality adds a field later in the item (like the set bonus mask), add it in `read_complete` at its exact place, conditioned on `quality == Quality::Mythic`, with a test asserting the next item starts at the right byte.

The compiler then lists every exhaustive `match` on `Quality` / `QualityData` to complete: `describe/described_item.rs` `quality()`, `describe/name.rs` `own_name`, and the test helpers of `backend/crates/d2r-save/tests/golden_parse.rs` only if they match exhaustively (today `file_index`, `magic_affixes`, `rare_name`, `rare_affixes` all have a `_` arm: decide whether the new data belong in `fileIndex` / the rare name words of the parse golden files, which changes them only if a reference save holds such an item).

`QualityData` derives `Copy`: keep the new variant's data `Copy` (numbers, arrays, small structs deriving `Copy`), or remove the derive and fix its uses.

### A3. `d2r-core`: describe it

1. **Key and label**: `backend/crates/d2r-core/src/describe/described_item.rs`, function `quality()` (line 230): add `Quality::Mythic => ("mythic", "quality.mythic")`. Test first: extend `the_quality_has_a_key_and_a_label_and_is_unknown_outside_the_game_values` (line 397) with `(QualityData::Mythic { row: 0 }, "mythic", "<en label>", "<fr label>")`.
2. **Texts**: `backend/crates/d2r-core/translations/en.json` and `fr.json`, key `quality.mythic`, in its alphabetical place (keys sorted), same key in both files. The tests of `d2r_core::translations` check parity, order and that every key appears as a literal in `crates/*/src` (here, in `quality()`). Take the game's own word: search the string tables (`backend/crates/d2r-core/donnees/strings/`, `enUS` / `frFR`).
3. **Name**: `describe/name.rs`, `own_name` (line 27): decide how the game names the item. A row of a new table: add a table to `d2r-core` (load it like `uniques_and_sets.rs`, embedded with `include_str!` from `donnees/excel/`, columns kept to those read) and return its name; name words like rare and tempered: join the `QualityData::Rare(..) | Crafted(..) | Tempered(name)` arm; the base name: join the `Normal { charm_affix: None } | Unknown(_) => None` arm. Tests in `name.rs`'s `mod tests` (helper `item(code, quality)`, `names(&item)` returns `(en, fr)`), with names checked against the game.
4. **Required level**: `describe/required_level.rs`. `item_required_level` (line 35) takes the level of a unique / set row (`_ => None` otherwise) and `required_level` (line 68) the level of the affixes (`_ => 0` otherwise). If the game adds a level for the new quality, add its arm; test in the module's tests (compare with the game's card).
5. **Other `match item.quality` with a `_` arm** (no compiler help, check each one):
   - `described_item.rs:129` (`unique_id`, `set_item_id`): an identifier of the new row, if the front must show its own image or a details panel (then also a new `DescribedItem` field, see procedure B);
   - `placement/attributes.rs:595` `set_row` (set bonuses of worn items) and `placement/limited_charms.rs:13` `limited_unique` (Annihilus, Torch, Gheed: one per character): only if the new quality takes part in a set or a carry limit;
   - `statistics.rs` and `statistics/*.rs` read `item.stats`, not the quality: nothing to do unless the quality changes how stats apply.
6. **Business rules**: any rule deduced from the game for this quality (name, level, colour) goes into `doc/functional/business-rules.md` with its source.

### A4. `d2r-app`: search, sort, export

1. **Facet and sort order**: `backend/crates/d2r-app/src/scan/item_search.rs`, `QUALITY_ORDER` (line 18, size in its type `[&str; N]`): insert `"mythic"` where the game ranks it. Test: extend `the_items_are_sorted_by_owner_quality_or_level_then_by_name` and the facet tests (helper `facet(key, label, count)`).
2. **Export sheet**: `export/sheet.rs`, `Sheet::of` (line 91). Without change, the new quality goes into "Normal" (`_ => Sheet::Normal`). A sheet of its own: a `Sheet` variant, its place in `Sheet::ALL` (the order of the sheets), `key()` and `label()`, the translations `export.sheet.<key>` (en / fr), an arm `(_, "mythic") => Sheet::Mythic`; tests in `sheet.rs`'s `mod tests` (the `(QualityData, Sheet)` table at line ~365, and the keys and labels tests). This is a functional choice: ask the user, then record it in `RG-EXP-02`.
3. **Counts**: `scan/stash_scan.rs:155–156` counts uniques and sets of a shared stash by key: nothing to do unless the new quality must be counted there.
4. **Grouping** (`group_key` in `item_search.rs`): copies are grouped by `unique:<id>`, `set:<id>`, `runeword:<name>`, else one group per item (`item:<id>`). A new quality with its own row could get `mythic:<id>`: a functional choice (ask), also in `CLAUDE.md` ("Result grouping keys"), `api.md` and the tests of `group_key`.
5. **Search**: nothing to do, the label is already in the searched text (`search_index.rs` `append_item`).

### A5. Contract

`doc/technical/openapi.yaml` **and** `backend/testdata/openapi.yaml` (identical): add `mythic` to `components/schemas/Quality` (`enum`) and to `QualityFacetKey` (in the order of `QUALITY_ORDER`, `unknown` last); a new sheet also to the sheet enum of the export (`enum: [uniques, sets, runewords, rares, tempered, …]`). The golden files do not change unless a reference save holds such an item; see [Contract and golden files](#contract-and-golden-files).

### A6. Front end

The front end has no list of qualities: it receives `quality` (key) and `qualityLabel` (label, in the item language) from the backend, and `qualityClass(quality, runeword)` (`frontend/src/store.ts:90`) returns `q-<key>` (`q-runeword` for a runeword).

1. `frontend/src/style.css`: a variable in `:root` next to the others (`--q-tempered: #e08cff;` at line 50) and a class next to `.q-tempered` (line 354):

   ```css
   --q-mythic: #rrggbb;
   /* … */
   .q-mythic {
     color: var(--q-mythic);
   }
   ```

   The colour is the game's colour of that quality (its colour code in the strings, `ÿc<n>`); check its contrast on the tooltip background and on `--panel` (see the comment at the top of `style.css`). This class colours the item name everywhere (`ItemsView`, `ItemGrid` and `EquipmentDoll` tiles and their border via `currentColor`, `ItemTooltip` name, picture and base line, `ItemTypeIcon` tint, `ItemSearchPicker`, `StashDetail`, `CharacterDetail`, `FavouritesView`) and the facet chip of the Items tab (`ItemsView.vue:214`, `'q-' + f.key`).
2. `ItemTooltip.vue:68`: the base line is grey (`q-inferior`) for a runeword or a normal item, otherwise in the quality's colour: decide whether the new quality follows it.
3. No i18n key on the front (the labels come from the backend). No Vitest test is required for CSS alone; `store.test.ts` already covers `qualityClass`. If a component gets a rule specific to the quality, test it in its `*.test.ts`.
4. Visual check on a copy of the saves holding such an item (see [Checks](#checks)).

## Procedure B: a new per-item field

Decide first how far the field goes (ask the user for anything visible):

| Level | Example today | Layers touched |
|---|---|---|
| **B1. Skip** (read to move forward, value unused) | realm data (`read_realm_data`), chronicle (`read_chronicle`), gold amount (`read_gold`) | `d2r-save` only |
| **B2. Keep** in the raw model | `identifier`, `auto_affix` (32 / 11 bits, in `Item`) | `d2r-save`, uses in `d2r-core` / `d2r-app` |
| **B3. Expose** in the API | `graphic` (`Item.graphic` → `DescribedItem.graphic` → `api.ts` → images, favourites snapshot) | all the backend, contract, golden files, `api.ts` |
| **B4. Show** in the interface | `ethereal` (flag → `DescribedItem.ethereal` → badge, tooltip, filter, search words) | B3 + components, i18n, CSS, user guide |

### B1. `d2r-save`: read the field (every level)

File `backend/crates/d2r-save/src/item.rs`.

1. **Place**: put the read exactly where the game writes it in the order of the table above, in `read_complete` (complete items), `read_compact` (compact items), or both. A field of the socketed items is read by the same functions (`read_item` is recursive): nothing else to do for them.
2. **Version**: a new field almost always comes with a new save version: gate it on `version`, as the existing fields do (`read_quantity`: presence bit when `version > 104`; `read_chronicle`: `version <= 99` returns; `read_stack_size`: `match version`; `read_name`: `version > 97`). The versions accepted and their codec tables are the subject of [new-save-format.md](new-save-format.md) (`CodecTables::for_version`, `read_d2s`, `read_d2i`); do that procedure first if the version is new.
3. **Flag**: a new bit of the 32-bit flags gets a `pub const FLAG_<NAME>: u32` (with its doc comment) and a method of `ItemFlags` (`pub fn is_<name>(self) -> bool`); test: one line `assert_flag(FLAG_<NAME>, ItemFlags::is_<name>)` like `the_ethereal_flag`. A flag that must not be kept goes into `REMOVED_FLAGS` (written with `+`, see its comment).
4. **Width**: read with `read_bool`, `read_bits_u8::<N>`, `read_bits_u16::<N>`, `read_u8` / `read_u16` / `read_u32`, `read_bits(n)` (returns `u32`), or `skip_bits(n)` for B1 (no check of the skipped bits). A value whose width comes from `itemstatcost.txt` is read by `read_value(reader, tables.stat(<id>)?)` (subtracts `Save Add`).
5. **Tests first**, in item.rs's `mod tests`: build the item bit by bit with `BitWriter` (`stored(…)`, `complete_item(flags, code, quality)`, `.write(value, bits)`, `.write_code("xyz ")`), follow it with a rune (`rune(version, x)`) and read both with `read_all(version, &[&item, &rune])`: asserting `items[1] == expected_rune(x, item.len())` proves the field has exactly the right width. Cover each branch: field present / absent, each version boundary (the version before keeps the old layout: add a case with the old version), compact and complete if both have it. Add a check on a real save if one exists (`backend/crates/d2r-save/tests/reference_saves.rs`); a new reference save in `backend/testdata/saves/` needs the user's approval.

For **B2 and beyond**, keep the value:

6. add a `pub` field to `Item` (with a doc comment: what, width, when it is `None`), its default in `Item::new` (and its doc comment, which lists the defaults), and the field in the full literal `expected_rune` of the tests (the compiler lists every literal without `..`);
7. decide whether `golden_parse.rs` (`item_value`) writes it: if so, `put("<camelCaseName>", …)` (the map's keys are sorted when written) and regenerate the `parse/` golden files. `identifier` and `auto_affix` are not in them today.

### B2. `d2r-core`: use it in the description

1. **Expose** (B3): add a field to `DescribedItem` (`backend/crates/d2r-core/src/describe/described_item.rs`, `#[serde(rename_all = "camelCase")]`, so `my_field` is sent as `myField`), with a doc comment, and fill it in `describe_item` (line 121). Tests in `described_item.rs`'s `mod tests`: a test like the one of `graphic` (line ~942: several values in, the same out), and the JSON test of the serialisation (line ~340: the whole expected JSON, in the field order of the struct).
2. Fix the full literals of `DescribedItem` the compiler reports (`described_item.rs` tests, `d2r-app/src/models/buffer.rs`, `d2r-app/src/scan/search_index.rs`, `d2r-http/src/router/buffer/tests.rs`…; those with `..described` need nothing).
3. `backend/crates/d2r-core/tests/golden_describe.rs`, `described_value`: add `"myField": item.my_field` in its alphabetical place, then regenerate `describe/en|fr/`.
4. If the field changes a **text** (a property line, the name, a requirement), change the function concerned (`describe/stats.rs`, `name.rs`, `required_level.rs`, `required_attributes.rs`) with its tests, and the texts in `translations/en.json` / `fr.json` (backend texts) or the game strings (item texts, in the **item language**).

### B3. `d2r-app`, `d2r-infra`, `d2r-http`

- **API DTOs**: `ItemRecord` (`d2r-app/src/models/items.rs`) embeds `DescribedItem` as `item`: a field of `DescribedItem` reaches `/api/items`, `/api/character`, `/api/stash`, the buffer, the move routes without other change.
- **Search text** (B4): `scan/search_index.rs` `append_item` (line 148) writes the searched text; a boolean is written as fixed words in both languages (`"ethere ethereal\n"`, `"serti socketed {n} sockets\n"`). Test in the module (`search_text` / `matching`).
- **Filter** (B4): a field of `ItemQuery` (`search_index.rs`, kept by `matching`), a parameter of `ItemParams` and `items()` in `backend/crates/d2r-http/src/router.rs` (typed parameters use `deserialize_with = "boolean"` / `"number"`, giving the existing 400 errors), tests in `router/tests.rs` (query parsing) and `item_search.rs` / `search_index.rs`; the parameter in `openapi.yaml`, `api.md`, and an exchange in the golden files (`API_REQUESTS` of `backend/crates/d2r-replay/src/index.rs`, file with only its `request`).
- **Export**: a column is a key of `HEADERS` and a cell of `row()` in `export/rows.rs` (header text `export.column.<name>` in `translations/*.json`), tests in `rows.rs`; RG-EXP in `functional-specification.md`.
- **Favourites snapshot** (only if the list must show it when the item is gone): `FavouriteItem` / `StoredFavourite` in `favourites/favourite_list.rs`, filled in `favourites/favourite_items.rs` (line ~190), the store tests of `d2r-infra/src/json_favourites_store.rs`, `storage.md` (format of the favourites file) and the `FavouriteItem` schema. An old list file has no such key: make the field optional on reading (`#[serde(default)]`) and test reading an old file.

### B4. Front end

1. `frontend/src/api.ts`: the field in `interface DescribedItem` (line ~190; `number | null` for an `Option`), and in `FavouriteItem` if persisted.
2. Test fixtures that build a whole `DescribedItem` without a helper fail `vue-tsc` (`npm run build` also checks test files): add the field there (`BufferPanel.test.ts`, `FavouritesView.test.ts`, `ItemTooltip.test.ts`, `ItemsView.test.ts` hold `qualityLabel:` literals; helpers `item(over: Partial<DescribedItem>)` in `itemBadges.test.ts`, `ItemTooltip.test.ts`, `ItemTypeIcon.test.ts`, `ItemBadges.test.ts` need one default each).
3. Show it, tests first (`src/**/<module>.test.ts`, API mocked with `vi.spyOn(api, …)`):
   - a status icon in the lists: one rule in `frontend/src/itemBadges.ts` (`Rule`, added to `RULES`, whose order is the display order; colour, paths, `title` from `t('badge.<name>')`), test in `itemBadges.test.ts`;
   - a line of the item card: `components/ItemTooltip.vue`, with **`tItem()`** (item language), not `t()`; test in `ItemTooltip.test.ts`;
   - a filter: `components/ItemsView.vue` (`query`, the `watch` list at line ~86, the control), the query string built in `api.ts` (line ~1081), tests in `ItemsView.test.ts`.
4. i18n: every new key in `locales/en.ts` (which defines the keys) **and** `locales/fr.ts` (typed `Record<Key, string>`: a missing key fails `vue-tsc`; the parity test of `i18n.test.ts` checks it again).
5. CSS in the component or in `style.css`; a new colour or pattern goes into `ui-design.md`.

## Contract and golden files

- `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` stay identical: edit one, copy it over the other, `cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml`. Every object is closed (`additionalProperties: false`): a new `DescribedItem` field must go into `required` and `properties`, otherwise `backend/crates/d2r-http/tests/contract_golden.rs` refuses the golden exchanges. Bump nothing (the version changes only at a release).
- Regenerate after an **intended** change of the output (procedure B3, or A when a reference save holds the new quality):

  ```bash
  export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
  cd backend
  D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast
  ```

  Run it a second time if a test that only reads golden files ran before its writer; the second run must be green. Review `git diff testdata/golden` line by line (a new `DescribedItem` field touches every item of `describe/` and `api/`: check a few items against the game, and that no other key moved), and commit it with the change and the contract. Details: [backend/testdata/golden/README.md](../../backend/testdata/golden/README.md).
- A key added to a golden JSON goes in its alphabetical place (`cargo test --workspace` enables serde_json's `preserve_order`, cargo-mutants does not).

## Checks

1. Rust, through the test runner as for any increment: `cd backend && cargo.exe xtask verify --without-mutants` (fmt, clippy, tests, 100 % coverage, `cargo deny`), and the mutation gate of the changed files (`cargo.exe xtask verify` runs it in full).
2. Front end: `cd frontend && npm run test:coverage && npm run build` (Node is not on the default WSL PATH: `export PATH="$(ls -d ~/.local/opt/node-v*/bin | tail -1):$PATH"`).
3. On a **copy** of the saves holding the new items, never the real saves, with a temporary settings file, another port and no tray icon, serving a copy of `frontend/dist/`:

   ```bash
   cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
     --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192 --d2r.tray=false \
     --d2r.web-dir='C:/path/to/copy-of-dist/'
   ```

   Stop it with `--quit` and **the same** `--d2r.settings-file` (otherwise `--quit` stops the user's own instance). From WSL, reach it with `/mnt/c/Windows/System32/curl.exe http://127.0.0.1:18192/api/…`.
4. Compare with the game: the Scans tab has no error for the file; each new item has the game's name, colour, quality label (en and fr), required level, defense, durability, sockets and properties; the item **after** it in the same grid is right too (proof that the width is right); the Items tab facet shows the new quality in its place, and the sort by quality puts it there; the export puts it in the expected sheet; a move of the item on the copy, then a read of the file in the game, keeps it intact.

## Documents to update

| Document | What to write |
|---|---|
| `doc/functional/business-rules.md` | the rules of the new quality or field, each with its source (table and column, or "deduced from the game"): name, required level, colour, how it is saved (widths, version) |
| `doc/functional/functional-specification.md` | `EF-OBJ-01` (list of qualities "name according to quality"), `RG-EXP-02` (sheet of the quality), any new requirement for a shown field or filter (`EF-`/`RG-` without renumbering the others) |
| `doc/technical/data-model.md` | the `quality` list of `DescribedItem` (line 17), the sheet list (line 289), a new field of `DescribedItem` / `FavouriteItem` |
| `doc/technical/api.md` | a new filter parameter of `GET /items`, a new grouping key |
| `doc/technical/openapi.yaml` (×2) | see [Contract](#contract-and-golden-files) |
| `doc/technical/storage.md` | a field added to the favourites snapshot |
| `doc/technical/architecture.md` | a new module or table of `d2r-core` (for a quality with its own table), the item reading if its structure changes |
| `doc/technical/ui-design.md` | the colour of the new quality in the "Item qualities" list; a new badge |
| `doc/technical/frontend.md` | a new filter, badge or tooltip line, new i18n keys |
| `doc/development/testing.md` | "Current state" once the runner validated the tests |
| `doc/procedures/game-data-update.md` and this file | the field table above and "How an item is stored in a save", if the item layout changed |
| `doc/functional/user-guide.md` | the new quality or field when it is visible (screenshots retaken if a shown screen changes, PDF regenerated with `npm run user-guide:pdf`) |
| `README.md` | the supported game version, if the patch changes it |
| `CLAUDE.md` | a new grouping key ("Result grouping keys"), a new pitfall |

## Pitfalls

- **Exact widths or nothing**: a bit too many or too few gives no error at that place; the error comes later, on another field or another item, or never. Always prove the width with an item followed by a rune in the tests, and on a real save with the next item.
- **Two languages**: `qualityLabel` and every text of `DescribedItem` are in the **item language** (`itemLanguage`, `Languages.items` of the scan); the export headers and sheet names, the facet title and the errors in the **interface language**. On the front, the item card uses `tItem()`, the rest `t()`.
- **Runeword label**: a runeword keeps its quality key but takes the label "Runeword" (`quality()`), and the facet / sort / class use `runeword`: keep this order of precedence for a new quality.
- **Translations of the backend**: same keys and `{parameters}` in `en.json` and `fr.json`, keys sorted, each key written as a literal in `crates/*/src`, or the `translations` tests fail.
- **Contract**: `Quality`, `QualityFacetKey`, the export sheet enum and the closed objects must follow the code; the two copies of `openapi.yaml` must stay identical.
- **Golden key order**: alphabetical for the files written by the tests; review the whole diff.
- **Hidden items** (`showMiscItems`, `RG-OBJ-01`): a new field shown in the lists must also be right on the hidden items served in `hiddenItems` for the layouts; the hidden items are not searched nor counted.
- **Compact items** have no quality and few fields: a field of the complete items only must not be read for them.
- **Lints**: `unreachable_pub` (a helper that stays in the crate is `pub(crate)`), `clippy::cast_possible_truncation` (no truncating `as`: `read_bits_u8::<N>` / `read_bits_u16::<N>`).
- **Coverage**: 100 % lines and branches; a new `match` arm with no test fails the gate. Never add a `DEBT` line to a ledger.
- **`QualityData` is `Copy`**: a variant holding a `String` or a `Vec` breaks it.
- **Reference saves** are never modified (alter an in-memory copy); a new one needs the user's approval.
- **Windows only**: the backend has no WSL fallback; run `cargo.exe` from WSL, with `WSLENV` for the variables.

## Checklist

- [ ] Saved layout known: value or flag, widths, version, place in the item, compact or complete
- [ ] `d2r-save`: `Quality` / `QualityData` / `read_quality_data`, or the field read in `read_complete` / `read_compact` (version-gated), `Item` and `Item::new`; tests prove the width with a following rune
- [ ] `d2r-core`: key and label (`quality()`), `quality.<key>` in `en.json` and `fr.json`, name, required level, the `_` arms reviewed; or the `DescribedItem` field and `golden_describe.rs`
- [ ] `d2r-app`: `QUALITY_ORDER`, `Sheet::of` (and a sheet if decided), grouping and counts reviewed; search text, filter, export column, favourites snapshot as decided
- [ ] `d2r-http`: filter parameter if any
- [ ] `openapi.yaml` ×2 identical (`cmp`); golden files regenerated twice and reviewed
- [ ] Front: `.q-<key>` and `--q-<key>` in `style.css`; or `api.ts`, fixtures, component, badge, `en.ts` / `fr.ts`
- [ ] Runners green: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`
- [ ] Checked on a copy of the saves against the game (the item after the new one too), the server stopped with `--quit` and its own settings file
- [ ] Documents updated (table above), user guide and its PDF if visible
