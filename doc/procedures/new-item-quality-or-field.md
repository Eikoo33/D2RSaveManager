# New item quality or new per-item field

[← Index](../../llm.md)

This manual procedure is for a developer. It says what to change by hand, and in which order, when a patch of Diablo II: Resurrected adds:

- an **item quality**, like `Tempered` (saved value 9), added by *Reign of the Warlock*;
- or a **new field saved inside each item**, such as a new flag, a new value between the known fields or a new optional block. The application must read it, and often show it.

The symptoms today:

- The items of the new quality, or every item that carries the new field, make their item list unreadable:
  - the Scans tab shows "Item 'xyz' unreadable (bit N): …" for the file (`xyz` stands for the code of the item's base);
  - the items after it are missing.
- Or, in the rare case where the misaligned reading still ends cleanly, an item shows wrong values without any error.

For the general steps of a patch (spot the problem, work on a copy, get the new tables), first read [game-data-update.md](game-data-update.md). Its section "How an item is stored in a save" explains why the reader cannot skip what it does not know.

Related procedures:

| Procedure | When |
|---|---|
| [new-item-type.md](new-item-type.md) | a new base family |
| [new-item-location.md](new-item-location.md) | a new storage place |
| [new-save-format.md](new-save-format.md) | a new save version: a new per-item field almost always comes with one |
| [new-language.md](new-language.md) | a new language |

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

Everything happens in `backend/crates/d2r-save/src/item.rs`. An item is a run of bits without any length field. The code knows the width of each field. So **one bit too many or too few shifts every following field**: the next fields of this item, and those of the next items of the list.

### The functions that read an item

| Function (item.rs) | What it does |
|---|---|
| `read_item` | reads a whole item, in the steps below |
| `Item::new` | builds an `Item` with every field at its default |
| `read_compact` | reads a compact item (runes, gems, potions…: flag `FLAG_COMPACT`) |
| `read_complete` | reads any other item |

`read_item` works in this order:

1. It reads the 32 bits of flags.
2. It builds the item and reads its body.
3. It aligns to the next byte.
4. It reads the socketed items that follow. Each one is a full item, read recursively by `read_item`.
5. It records `byte_range`: the bytes the item occupies, socketed items included.

```mermaid
flowchart LR
  f["flags (32 bits)"] --> n["Item::new"]
  n --> c{"FLAG_COMPACT?"}
  c -- yes --> rc[read_compact]
  c -- no --> rf[read_complete]
  rc --> al["align to the byte"]
  rf --> al
  al --> s["socketed items (read_item)"]
  s --> br["byte_range"]
```

### Order of the fields of a complete item

`read_complete` reads the fields below, with their widths. The field table names these game tables, columns and stats:

| Name | What it is |
|---|---|
| `itemstatcost.txt` | the game table of statistics: one row per stat id |
| `Save Bits` | its column: the width of a stat value in a save |
| `Save Param Bits` | its column: the width of the stat's parameter (a skill, a class…) |
| `Save Add` | its column: an offset added before saving, subtracted on reading |
| stat 31 | `armorclass`: defense |
| stat 72 / 73 | `durability` / `maxdurability` |
| stat 194 | `item_numsockets`: number of sockets |
| stat 511 | end of a stat list (`STAT_TERMINATOR`) |

| # | Field | Width | Code | Stored in `Item` |
|---|---|---|---|---|
| 1 | flags | 32 | `read_item` | `flags` (`ItemFlags`), without `FLAG_LOW_QUALITY` and `FLAG_0X80000` (`REMOVED_FLAGS`) |
| 2 | format version | 3 (1 + 2) | `read_format_and_position` | not kept |
| 3 | position: mode, body location, column, row, page + 1 (on the ground: mode, x 16, y 16) | 3 + 4 + 4 + 4 + 3 | `read_position` | `mode`, `body_location`, `x`, `y`, `page` |
| 4 | base code | Huffman: 4 characters of 2 to 9 bits each, from the table `CODES` of `huffman.rs` | `read_code` | `code` |
| — | *item bought from the player (`FLAG_LOW_QUALITY`): stops here* | | | `quality = Inferior { row: None }` |
| 5 | number of socketed items | 3 | | returned, then `filled_sockets` |
| 6 | game identifier | 32 | | `identifier` |
| 7 | item level | 7 | | `level` (at least 1) |
| 8 | **quality** | **4** | `Quality::from(read_bits_u8::<4>())` (item.rs, `read_complete`) | `quality` (via step 11) |
| 9 | graphic variant, announced by a bit | 1 + 3 | | `graphic` |
| 10 | automatic affix, announced by a bit | 1 + 11 | | `auto_affix` |
| 11 | **data of the quality** | depends on the quality | `read_quality_data` (item.rs) | `quality: QualityData` |
| 12 | runeword number (flag `FLAG_RUNEWORD`) | 16 | | `runeword_id` |
| 13 | ear (flag `FLAG_EAR`) or personalized name (flag `FLAG_PERSONALIZED`) | 3 + 7 + name / name | `read_ear`, `read_name` (7-bit characters up to v97, 8-bit after) | `ear_level`, `ear_name` / `personalized_name` |
| 14 | realm data, announced by a bit | 1 (+ 128) | `read_realm_data` | skipped |
| 15 | armour: defense, then durability; weapon: durability; gold: amount | `Save Bits` of stats 31, 73, 72 | `read_value`, `read_durability`, `read_gold` | `defense`, `max_durability`, `durability` |
| 16 | quantity: a presence bit since v105, stackable bases before | (1 +) 9 | `read_quantity` | `quantity` |
| 17 | number of sockets (flag `FLAG_SOCKETED`) | `Save Bits` of stat 194 | | `total_sockets` |
| 18 | set bonus mask (quality `Set` only) | 5 | (item.rs, `read_complete`) | `set_bonus_mask` |
| 19 | own stats, until stat 511 | 9 per id + `Save Param Bits` + `Save Bits` | `read_stats` | `stats` |
| 20 | one stat list per bit of the set bonus mask | | | `set_bonus_stats` |
| 21 | runeword stats (flag `FLAG_RUNEWORD`) | | | `runeword_stats` |
| 22 | chronicle (v100+, flag `FLAG_CHRONICLE`) | 16 (+ 32 + 4) + 64 per entry | `read_chronicle` | skipped |
| 23 | stack size (v100–101: codes of `STACKABLE_V100`; v102+: a presence bit) | (1 +) 8 | `read_stack_size` | `stack_size` |

### A compact item

A **compact** item (`read_compact`) has only:

- flags, format, position;
- code (or ear);
- gold amount, for a gold item;
- quest difficulty, for a quest item that has one;
- realm data and stack size.

It has no quality: `Item::new` leaves `QualityData::Normal { charm_affix: None }`.

### Data of each quality

`read_quality_data` (item.rs) reads them into `QualityData`. The quality table names these game tables:

| Table | What it lists |
|---|---|
| `lowqualityitems.txt` | the prefixes of inferior items (Crude, Cracked, Damaged, Low Quality) |
| `setitems.txt` | the set items |
| `uniqueitems.txt` | the unique items |

| Saved value | `Quality` | `QualityData` | Bits read after the 4 bits of quality |
|---|---|---|---|
| 1 | `Inferior` | `Inferior { row: Some(u8) }` | 3 (row of `lowqualityitems.txt`) |
| 2 | `Normal` | `Normal { charm_affix }` | depends on the item (`read_normal_data`): see below |
| 3 | `Superior` | `Superior { row }` | 3 |
| 4 | `Magic` | `Magic { prefix, suffix }` | 11 + 11 |
| 5 | `Set` | `Set { row }` | 12 (row of `setitems.txt`); also the 5-bit bonus mask at step 18 |
| 6 | `Rare` | `Rare(RareAffixes)` | 8 + 8 (name words), then 3 × (prefix, suffix), each 1 bit + 11 if present |
| 7 | `Unique` | `Unique { row }` | 12 (row of `uniqueitems.txt`) |
| 8 | `Crafted` | `Crafted(RareAffixes)` | as rare |
| 9 | `Tempered` | `Tempered(RareName)` | 8 + 8 (name words only, `read_rare_name`) |
| 0, 10–15 | `Unknown(u8)` | `Unknown(u8)` | **0** |

Bits read by `read_normal_data` for a normal item:

| Item | Bits read |
|---|---|
| charm | 1 + 11 |
| body part (not a player's) | 10, skipped |
| scroll or book | 5, skipped |
| any other item | 0 |

Two conversions (item.rs):

- `impl From<Quality> for u8` converts a `Quality` back to its saved value;
- `QualityData::kind()` gives the `Quality` of the data.

### What the item move needs

The **item move** never re-encodes an item:

| Module (`d2r-save`) | What it does |
|---|---|
| `graft.rs` | cuts and inserts the bytes of `Item::byte_range` in a character file |
| `stash_graft.rs` | the same in a shared stash |
| `item_position.rs` | rewrites only the position bits (bits 35 to 52, `POSITION_START`) |
| `item_position.rs` `read_one_item` | re-reads the moved bytes before a move, and refuses them if the reading does not end exactly at their end (`MoveError::ExtraBytes`) |

The move also refuses a character whose item lists did not read completely (`character.item_error`, in `d2r-app/src/item_move/move_service.rs` and `buffer.rs`).

So a new quality or field needs no change to the move code. But **its reading must be exact**. A wrong width gives wrong `byte_range` values. Then the item cut out would not be the whole item.

The content hash of the move buffer (`d2r_core::move_buffer::content_hash`) hashes the item's bytes, position bits excluded. A new field is covered by it without any change.

## Impact by layer

### New quality

| Layer | Place | What changes |
|---|---|---|
| **`d2r-save`** | `Quality` | a new arm, in `From<u8>` and `From<Quality> for u8` |
| | `QualityData` | a new variant holding exactly the saved data, and its arm in `kind()` |
| | `read_quality_data` | a new arm reading the data |
| | doc comments of `Unknown` | the values "0, 10 to 15" |
| **`d2r-game-data`** | a module of the new table | only when the quality names its items with a table of its own |
| **`d2r-core`** | `describe/described_item.rs` `quality()` | key and label |
| | `describe/name.rs` `own_name` | the name of the item |
| | `describe/required_level.rs` | the level given by the quality |
| | every `match item.quality` with a `_` arm | the ones that should know it (list in [A3](#a3-d2r-core-describe-it)) |
| | `translations/en.json` and `fr.json` | `quality.<key>` |
| **`d2r-app`** | `scan/item_search.rs` `QUALITY_ORDER` | facet and sort order |
| | `export/sheet.rs` `Sheet::of` | its export sheet (and a new `Sheet`, if it gets its own sheet) |
| | `scan/stash_scan.rs` | counts by quality key, only if it counts as unique / set |
| **`d2r-infra`** | — | none: the favourites store keeps the quality key as a string |
| **`d2r-http`** | — | none: `quality` is a free string in `ItemParams` (`router.rs`) |
| **`d2r-server`** | — | none |
| **Contract / golden** | `openapi.yaml` (×2) | the `Quality` and `QualityFacetKey` enums; the `ExportSheet` enum if a sheet is added |
| | golden files | change only if a reference save holds such an item |
| **Front, internal** | `style.css` | a `--q-<key>` variable and a `.q-<key>` class, nothing else: the labels come from the backend |

### New per-item field

| Layer | Place | What changes |
|---|---|---|
| **`d2r-save`** | `read_complete` and/or `read_compact` | read the field at its exact place, gated by `version` when it comes with a save version |
| | a `FLAG_*` constant and an `ItemFlags` method | for a new flag |
| | a field of `Item`, its default in `Item::new` | when it is kept |
| **`d2r-core`** | `DescribedItem` | a new field, filled by `describe_item`, when it is exposed |
| | a property line, a name or a requirement | when the field changes them |
| **`d2r-app`** | `scan/search_index.rs` `append_item` | the search text |
| | `ItemQuery` | a filter |
| | `export/rows.rs` | an export column |
| | `favourites/favourite_items.rs`, `favourite_list.rs` | the favourites snapshot, when the field is needed there |
| **`d2r-infra`** | `json_favourites_store.rs` tests | only if the field is persisted in the favourites snapshot |
| **`d2r-http`** | `ItemParams` / `items()` (`router.rs`) | a query parameter, for a new filter |
| **`d2r-server`** | — | none |
| **Contract / golden** | `DescribedItem` schema | `required` + `properties` (`additionalProperties: false`) |
| | `FavouriteItem` schema | if persisted |
| | golden files | every `describe/` and `api/` golden file that holds items; `parse/` only if `golden_parse.rs` writes the field |
| **Front, internal** | `api.ts` | `DescribedItem`, `FavouriteItem` |
| | the component that shows it | `ItemTooltip.vue`, a badge rule in `itemBadges.ts`, the `ItemFilters.vue` filter |
| | i18n `locales/en.ts` and `fr.ts` | its texts |
| | test fixtures | the new field |

## What happens today with an unknown quality

This section is read from the code. An unknown quality is a value of the 4-bit field outside 1–9: `Quality::Unknown(value)`.

### Reading

Where: item.rs, `impl From<u8> for Quality` and `read_quality_data`; test `an_unknown_quality_has_no_data`.

- `Quality::from` maps 0 and 10–15 to `Unknown(value)`.
- `read_quality_data` returns `QualityData::Unknown(value)` and reads **no bit**. Reading then goes on with step 12 (runeword…).
- If the game wrote data for this quality, every following field is shifted. Most often a later step then fails with one of these errors:
  - `UnknownStat`;
  - `EndOfFile`;
  - `InvalidHuffmanCode` on the code of the next item: no code of the Huffman table matches the bits read.
- `read_item` (item.rs) wraps the failure in `ReadError::UnreadableItem { code, bit, cause }`.
- If the shifted bits happen to read cleanly, the item is read with wrong values and **no error**.

### Item list after an error

Where: `read_item_list` of item.rs, `read_d2s` of character.rs, `read_d2i` of stash.rs.

- `read_item_list` collects the items with `?`. So the **whole list** that holds the item is lost, including the items read before it in the same list.
- For a character:
  - the lists after it are lost too (corpse, mercenary, golem);
  - the lists before are kept in the `Character`;
  - the error goes into `character.item_error`.
- For a shared stash: the tab's list is lost and its `error` set. The other tabs are read.

### Scan

Where: `d2r-app/src/scan/character_scan.rs`, `error_messages.rs`, `read_error_message`.

The scan lists the save with its error (`CharacterInfo.error` / `StashInfo.error`). The error is in the interface language: "Item '{code}' unreadable (bit {bit}): {cause}" (`error.read.unreadableItem`).

### Move

Where: `item_move/move_service.rs`, `item_move/buffer.rs`.

The move refuses a character whose `item_error` is set.

### Description (item read without error)

Where: `describe/described_item.rs`, `describe/name.rs`, `describe/required_level.rs`.

- Key `unknown`, label "Unknown" / "Inconnu" (`quality.unknown`), unless the item is a runeword (label of the runewords).
- Name: that of the base (`QualityData::Unknown(_) => None` in `own_name`).
- Required level: base, sockets and skills only (`_ => 0` in `required_level`).
- No unique / set row (`_ => (None, None)`).

### Search

Where: `scan/search_index.rs`, `scan/item_search.rs`.

- The label "Unknown" / "Inconnu" is in the searched text (`append_item`).
- Facet key `unknown`, placed **last**: `ordered` gives `usize::MAX` to a key missing from `QUALITY_ORDER`.
- Sort by quality: rank 99 (`OTHER_QUALITY_RANK`), after every known quality.
- `quality=unknown` filters them (no validation of the parameter).

### Grouping

Where: `scan/item_search.rs` `group_key`, which calls `copies_key`.

The group key is `item:<id>`: the item has no unique / set row and is not a runeword. Its `catalogue_key` is `None`: the collection has no entry for it.

### Export

Where: `export/sheet.rs`, `Sheet::of`, `export/rows.rs`.

The item goes into the sheet "Normal" (`_ => Sheet::Normal`). The Quality column holds the label.

### Stash counts

Where: `scan/stash_scan.rs`, `readable`.

The item counts neither as a unique nor as a set.

### Favourites

Where: `favourites/favourite_items.rs`, `stored`.

The list file saves the snapshot with `quality: "unknown"`.

### Contract

Where: `openapi.yaml` (`Quality`, `QualityFacetKey`).

`unknown` is already in the `Quality` and `QualityFacetKey` enums.

### Front

Where: `frontend/src/store.ts`, `style.css`, `ItemsView.vue`, `ItemResultRow.vue`, `ItemFilters.vue`, `ItemTypeIcon.vue`.

- `qualityClass('unknown', false, category)` gives `q-unknown`. A rune is the exception: it always gets `q-rune`.
- `q-unknown` **has no rule** in `style.css`. So these keep the inherited colour, the text colour `--text`:
  - the name;
  - the tile border (`currentColor`);
  - the type pictogram tint;
  - the facet chip.
- The label shown is the backend's.

### An unknown field

The reader has no "unknown" path at all for a new **field**. It does not know the field is there. So it reads the field's bits as the next fields, with the same consequences as in [Reading](#reading).

## Procedure A: a new quality

The example below uses a new quality with:

- the name `Mythic`;
- the saved value 10;
- the key `mythic`;
- a 12-bit row of a hypothetical `mythicitems.txt` as its data.

Replace them with the real name, value and data.

Work on a branch `feature/<short-name>`, with its Backlog task. Work in TDD: red, green, refactor, with 100 % line and branch coverage. See [testing.md](../development/testing.md).

```mermaid
flowchart LR
  a1["A1 find the layout"] --> a2["A2 d2r-save"] --> a3["A3 d2r-core"] --> a4["A4 d2r-app"] --> a5["A5 contract"] --> a6["A6 front end"]
```

### A1. Find the saved layout

1. In the new game version, make a few items of the new quality. Make some identified and some not, on different bases (armour, weapon, ring, charm if possible). Save, then copy the `.d2s` (character save) to a temporary folder. Never use the real saves.
2. Find what the game writes after the 4 bits of quality:
   - the quickest source is the community decoders of the new version: [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) and D2ItemToolkit, the repository of the game's Excel tables and strings. [game-data-update.md](game-data-update.md) lists them;
   - otherwise, dump the item's bits. The reading fails at a known bit (`UnreadableItem { bit }`). Compare with an item of a known quality on the same base, field by field, using the table above.
3. Write down:
   - the saved value;
   - the widths and meaning of each data field;
   - whether it changes something later in the item (as `Set` adds the 5-bit bonus mask at step 18);
   - the game table its numbers refer to.

### A2. `d2r-save`: read the quality

File `backend/crates/d2r-save/src/item.rs`.

1. **Tests first**, in its `#[cfg(test)] mod tests`:

   | Test | Change |
   |---|---|
   | `reads_the_quality_of_an_item` (table `(bits, data_bits, quality)`) | add `(10, 12, Quality::Mythic)`, and check the `Unknown` lines (see below) |
   | a new test like `reads_the_name_of_a_tempered_item` | build a mythic item and check its data (steps below) |
   | `quality_belong_to_their_quality` | add the pair |
   | `a_quality_gives_back_its_saved_value` | nothing: it already loops over 0..16 |

   In `reads_the_quality_of_an_item`:

   - the table has two `Unknown` lines: `(0, 0, Quality::Unknown(0))` and `(12, 0, Quality::Unknown(12))`;
   - for the new value 10, both lines stay as they are: 0 and 12 are still unknown;
   - a line changes only if the new quality takes its value. For a new quality 12, `(12, 0, Quality::Unknown(12))` becomes a value still unknown, such as `(13, 0, Quality::Unknown(13))`. Do the same in `quality_belong_to_their_quality`, whose line is `(QualityData::Unknown(12), Quality::Unknown(12))`;
   - the test checks that the next item, a rune, starts at the right byte. This proves the width.

   The new test:

   1. builds the item with `complete_item(IDENTIFIED, "amu", 10)` (`amu`: the code of an amulet);
   2. then writes `.write(<row>, 12)`, `.write(0, 2)` (realm and quantity bits), `.write(STAT_TERMINATOR, 9)`, `.write(0, 1)`;
   3. asserts `QualityData::Mythic { row }`.

2. Then the code:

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

   - Read with `read_bits_u8::<N>` / `read_bits_u16::<N>`: the lint `clippy::cast_possible_truncation` refuses a truncating `as`.
   - The quality may add a field later in the item, like the set bonus mask. Then add it in `read_complete` at its exact place, conditioned on `quality == Quality::Mythic`. Add a test asserting that the next item starts at the right byte.
3. The compiler then lists every exhaustive `match` on `Quality` / `QualityData` to complete:
   - `describe/described_item.rs` `quality()`;
   - `describe/name.rs` `own_name`;
   - the test helpers of `backend/crates/d2r-save/tests/golden_parse.rs`, only if they match exhaustively. Today `file_index`, `magic_affixes`, `rare_name`, `rare_affixes` all have a `_` arm. Decide whether the new data belong in `fileIndex` / the rare name words of the parse golden files. This changes the parse golden files only if a reference save holds such an item.
4. `QualityData` derives `Copy`. Keep the new variant's data `Copy` (numbers, arrays, small structs deriving `Copy`), or remove the derive and fix its uses.

### A3. `d2r-core`: describe it

1. **Key and label**, in `backend/crates/d2r-core/src/describe/described_item.rs`, function `quality()`:
   - test first: extend `the_quality_has_a_key_and_a_label_and_is_unknown_outside_the_game_values` with `(QualityData::Mythic { row: 0 }, "mythic", "<en label>", "<fr label>")`;
   - in the same test, `(QualityData::Unknown(10), "unknown", "Unknown", "Inconnu")` uses the value of the new quality: change 10 to a value still unknown (11 to 15);
   - then add `Quality::Mythic => ("mythic", "quality.mythic")`.
2. **Texts**: `backend/crates/d2r-core/translations/en.json` and `fr.json`, key `quality.mythic`:
   - in its alphabetical place (keys sorted), same key in both files;
   - the tests of `d2r_core::translations` check parity, order, and that every key appears as a literal in `crates/*/src` (here, in `quality()`);
   - take the game's own word: search the string tables (`backend/crates/d2r-game-data/donnees/strings/`, `enUS` / `frFR`).
3. **Name**: `describe/name.rs`, `own_name`. Decide how the game names the item:

   | The game names it by | Change |
   |---|---|
   | a row of a new table | add a table to `d2r-game-data` and return its name (see below) |
   | name words, like rare and tempered | join the `QualityData::Rare(..) \| Crafted(..) \| Tempered(name)` arm |
   | the base name | join the `Normal { charm_affix: None } \| Unknown(_) => None` arm |

   Load a new table like `uniques_and_sets.rs`: embedded with the macro `excel!` from `d2r-game-data/donnees/excel/reign-of-the-warlock/` (and its copy of `donnees/excel/expansion/`, see [Tables of each kind of game](game-data-update.md#tables-of-each-kind-of-game)), with only the columns it reads. Declare the module in `lib.rs` of `d2r-game-data`. The text of the file stays private to this crate: `name.rs` of `d2r-core` calls a function of the module.

   Write the tests in `name.rs`'s `mod tests`, with names checked against the game. Its helpers are `item(code, quality)` and `names(&item)`, which returns `(en, fr)`.
4. **Required level**: `describe/required_level.rs`.
   - `item_required_level` takes the level of a unique / set row (`_ => None` otherwise).
   - `required_level` takes the level of the affixes (`_ => 0` otherwise).

   `complete_level` then gives the level from these levels. `describe/reference_base.rs` calls it too, for an item described from the tables. Both callers get the level of the skills from `skill_level`.

   If the game adds a level for the new quality, add its arm. Test it in the module's tests, against the game's card.
5. **Other `match item.quality` with a `_` arm** (no compiler help, check each one):

   | Place | What it does | When to change it |
   |---|---|---|
   | `ItemDescriber::rolls` of `describe/rolls.rs` | the values the game picked in a range, from the properties of the row | the new quality has a row with ranges of values |
   | `row` of `tests/table_rows_reference_saves.rs` (`d2r-core`) | the row of a saved item. The test compares the lines of this row, given by `ItemDescriber::describe_rows`, with those of the item. `describe_rows` itself does not read the quality | the new quality has a row to describe without a copy |
   | `describe_item` of `described_item.rs` (`unique_id`, `set_item_id`) | the identifier of the unique / set row | the front must show the new row's own image or a details panel (then also a new `DescribedItem` field, see procedure B) |
   | `Catalogue::key_of_saved` of `d2r-core` `collection_catalogue.rs` | the key of the collection of a saved item, for the modes the scan does not show: `unique:<row>`, `set:<row>` | the new quality has entries in the collection (see below) |
   | `placement/attributes.rs` `set_row` | set bonuses of worn items | the new quality takes part in a set |
   | `placement/limited_charms.rs` `limited_unique` | Annihilus, Torch, Gheed: one per character | the new quality takes part in a carry limit |
   | `statistics.rs` and `statistics/*.rs` | read `item.stats`, not the quality | the quality changes how stats apply |

   In `Catalogue::key_of_saved`, give the new quality the same key as `Catalogue::key_of` gives its description. The test `the_key_of_each_item_of_the_reference_saves_as_saved_is_the_key_of_its_description` (`d2r-core` `tests/collection_keys_reference_saves.rs`) compares both keys on the reference saves.

6. **Business rules**: any rule deduced from the game for this quality (name, level, colour) goes into `doc/functional/business-rules.md`, with its source.

### A4. `d2r-app`: search, sort, export

1. **Facet and sort order**: `QUALITY_ORDER`, in `backend/crates/d2r-app/src/scan/item_search.rs`. Its type, `[&str; N]`, holds its size. Insert `"mythic"` where the game ranks it. Test: extend `the_items_are_sorted_by_owner_quality_or_level_then_by_name` and the facet tests (helper `facet(key, label, count)`).
2. **Export sheet**: `export/sheet.rs`, `Sheet::of`. Without change, the new quality goes into "Normal" (`_ => Sheet::Normal`). This is a functional choice. Ask the user, then record the answer in [`RG-EXP-02`](../functional/functional-specification.md#rg-exp-02). A sheet of its own needs:
   - a `Sheet` variant;
   - its place in `Sheet::ALL` (the order of the sheets);
   - `key()` and `label()`;
   - the translations `export.sheet.<key>` (en / fr);
   - an arm `(_, "mythic") => Sheet::Mythic`;
   - tests in `sheet.rs`'s `mod tests`: the `(QualityData, Sheet)` table of `the_other_items_are_in_the_sheet_of_their_quality`, and the keys and labels tests.
3. **Counts**: `scan/stash_scan.rs`, `readable`, counts the uniques and sets of a shared stash by key. Nothing to do, unless the new quality must be counted there.
4. **Grouping**: `group_key` (in `item_search.rs`) groups the copies. Its function `copies_key` gives the key of an item that can have copies. The [spare copies](../technical/rules-implementation.md#spare-copies) use it too. The key is `unique:<id>`, `set:<id>`, `runeword:<name>:<category key of the base>`, else one group per item (`item:<id>`). A new quality with its own row could get `mythic:<id>`. This is a functional choice: ask the user. `groupKey` of `frontend/src/itemGroups.ts` holds the same rule for the lists of the overlay: change it too, with its tests in `itemGroups.test.ts`. The new key also goes into `CLAUDE.md` ("Result grouping keys"), `api.md` and the tests of `group_key`. `Catalogue::key_of` (`d2r-core` `collection_catalogue.rs`) gives `ItemGroup.catalogue_key`. Change `key_of` when the new quality has entries in the collection.
5. **Search**: nothing to do. The label is already in the searched text (`search_index.rs` `append_item`).

### A5. Contract

In `doc/technical/openapi.yaml` **and** `backend/testdata/openapi.yaml` (identical):

1. add `mythic` to `components/schemas/Quality` (`enum`);
2. add it to `QualityFacetKey`, in the order of `QUALITY_ORDER`, `unknown` last;
3. for a new sheet, also add it to the sheet enum of the export (`enum: [uniques, sets, runewords, rares, tempered, …]`).

The golden files do not change unless a reference save holds such an item. See [Contract and golden files](#contract-and-golden-files).

### A6. Front end

The front end has no list of qualities. It receives `quality` (key) and `qualityLabel` (label, in the item language) from the backend. `qualityClass(quality, runeword, category)` (`frontend/src/store.ts`) returns `q-<key>` (`q-runeword` for a runeword, `q-rune` for an item of category `rune`).

1. In `frontend/src/style.css`, add a variable in `:root` next to the others (`--q-tempered: #e08cff;`). Add a class next to `.q-tempered`:

   ```css
   --q-mythic: #rrggbb;
   /* … */
   .q-mythic {
     color: var(--q-mythic);
   }
   ```

   - The colour is the game's colour of that quality. The strings give it as a colour code, `ÿc<n>`: the game puts this code in a text to colour what follows.
   - Check its contrast on the tooltip background and on `--panel` (see the comment at the top of `style.css`).
   - This class colours the item name everywhere:
     - `ItemsView` (banner of a group) and `ItemResultRow` (a result);
     - the `ItemGrid` and `EquipmentDoll` tiles and their border, via `currentColor`. `ItemGrid` passes an empty category, so a rune tile keeps the border of its quality;
     - the `ItemTooltip` name, picture and base line;
     - the `ItemTypeIcon` tint;
     - `ItemSearchPicker`, `StashStacks`, `SheetItems`, `FavouriteEntries`, `SpareRow`.
   - It also colours the facet chip of the Items tab (`ItemFilters.vue`, `'q-' + f.key`). The chip has this colour only while the search finds an item of this quality.
2. In `ItemTooltip.vue`, the base line is grey (`q-inferior`) for a runeword or a normal item. Otherwise it takes the quality's colour. Decide whether the new quality follows this rule.
3. Tests and texts:
   - no i18n key on the front: the labels come from the backend;
   - no Vitest test is required for CSS alone; `store.test.ts` already covers `qualityClass`;
   - if a component gets a rule specific to the quality, test it in its `*.test.ts`.
4. Visual check on a copy of the saves holding such an item (see [Checks](#checks)).

## Procedure B: a new per-item field

First decide how far the field goes, with the levels below. Ask the user for anything visible.

| Level | Example today | Layers touched |
|---|---|---|
| **B1. Skip** (read to move forward, value unused) | realm data (`read_realm_data`), chronicle (`read_chronicle`), gold amount (`read_gold`) | `d2r-save` only |
| **B2. Keep** in the raw model | `identifier`, `auto_affix` (32 / 11 bits, in `Item`) | `d2r-save`, uses in `d2r-core` / `d2r-app` |
| **B3. Expose** in the API | `graphic` (`Item.graphic` → `DescribedItem.graphic` → `api.ts` → images, favourites snapshot) | all the backend, contract, golden files, `api.ts` |
| **B4. Show** in the interface | `ethereal` (flag → `DescribedItem.ethereal` → badge, tooltip, filter, search words) | B3 + components, i18n, CSS, user guide |

### B1. `d2r-save`: read the field (every level)

File `backend/crates/d2r-save/src/item.rs`.

1. **Place**: put the read exactly where the game writes it, in the order of [the field table](#order-of-the-fields-of-a-complete-item):
   - in `read_complete` (complete items), `read_compact` (compact items), or both;
   - a field of the socketed items is read by the same functions (`read_item` is recursive): nothing else to do for them.
2. **Version**: a new field almost always comes with a new save version. Gate it on `version`, as the existing fields do:

   | Function | Gate |
   |---|---|
   | `read_quantity` | presence bit when `version > 104` |
   | `read_chronicle` | returns when `version <= 99` |
   | `read_stack_size` | `match version` |
   | `read_name` | `version > 97` |

   [new-save-format.md](new-save-format.md) covers the versions accepted and their codec tables (`CodecTables::for_version`, `read_d2s`, `read_d2i`). Do that procedure first if the version is new.
3. **Flag**: a new bit of the 32-bit flags gets:
   - a `pub const FLAG_<NAME>: u32`, with its doc comment;
   - a method of `ItemFlags`: `pub fn is_<name>(self) -> bool`;
   - a test: one line `assert_flag(FLAG_<NAME>, ItemFlags::is_<name>)`, like `the_ethereal_flag`.

   A flag that must not be kept goes into `REMOVED_FLAGS` (`item.rs`). `read_item` clears these bits from the flags it keeps. To add one:

   1. add `+ FLAG_<NAME>` to the constant: `FLAG_LOW_QUALITY + FLAG_0X80000 + FLAG_<NAME>`;
   2. join the flags with `+`, never with `|`. Each flag is a different bit, so `+` gives the same value as `|`. With `|`, cargo-mutants would replace it with `^`, which also gives the same value: a mutant that no test can catch.
4. **Width**: read with one of these:

   | Reader | Use |
   |---|---|
   | `read_bool` | one bit |
   | `read_bits_u8::<N>`, `read_bits_u16::<N>` | N bits into a `u8` / `u16` |
   | `read_u8` / `read_u16` / `read_u32` | a whole number of bytes |
   | `read_bits(n)` | n bits, returns `u32` |
   | `skip_bits(n)` | for B1: skips n bits, no check of the skipped bits |
   | `read_value(reader, stat_of(tables, <id>)?)` | a value whose width comes from `itemstatcost.txt` (subtracts `Save Add`). `stat_of` (`codec_tables.rs`) gives the row of the stat |

5. **Tests first**, in item.rs's `mod tests`:
   1. Build the item bit by bit with `BitWriter` (`stored(…)`, `complete_item(flags, code, quality)`, `.write(value, bits)`, `.write_code("xyz ")`).
   2. Follow it with a rune (`rune(version, x)`), and read both with `read_all(version, &[&item, &rune])`.
   3. Assert `items[1] == expected_rune(x, item.len())`: it proves the field has exactly the right width.
   4. Cover each branch:
      - field present / absent;
      - each version boundary: the version before keeps the old layout, so add a case with the old version;
      - compact and complete, if both have it.
   5. Add a check on a real save if one exists (`backend/crates/d2r-save/tests/reference_saves.rs`). A new reference save in `backend/testdata/saves/` needs the user's approval.

For **B2 and beyond**, keep the value:

6. Add a `pub` field to `Item`, with a doc comment (what, width, when it is `None`):
   - its default in `Item::new`, and in its doc comment, which lists the defaults;
   - the field in the full literal `expected_rune` of the tests (the compiler lists every literal without `..`).
7. Decide whether `golden_parse.rs` (`item_value`) writes it. If so, add `put("<camelCaseName>", …)` and regenerate the `parse/` golden files. The map's keys are sorted when written. `identifier` and `auto_affix` are not in them today.

### B2. `d2r-core`: use it in the description

1. **Expose** (B3): add a field to `DescribedItem` (`backend/crates/d2r-core/src/describe/described_item.rs`), with a doc comment, and fill it in `describe_item`.
   - The struct is `#[serde(rename_all = "camelCase")]`, so `my_field` is sent as `myField`.
   - Tests in `described_item.rs`'s `mod tests`:
     - a test like the one of `graphic` (`the_picture_variant_is_kept`: several values in, the same out);
     - the JSON test of the serialisation (`a_described_item_is_written_with_the_names_and_values_of_the_api`: the whole expected JSON, in the field order of the struct).
2. Fix the full literals of `DescribedItem` that the compiler reports: `described_item.rs` tests, `d2r-app/src/item_move/buffer_view.rs`, `d2r-app/src/scan/search_index.rs`, `d2r-http/src/router/buffer/tests.rs`… Those with `..described` need nothing.
3. In `backend/crates/d2r-core/tests/golden_describe.rs`, function `described_value`, add `"myField": item.my_field` in its alphabetical place, then regenerate `describe/en|fr/`.
4. If the field changes a **text** (a property line, the name, a requirement):
   - change the function concerned (`describe/stats.rs`, `name.rs`, `required_level.rs`, `required_attributes.rs`), with its tests;
   - change the texts in `translations/en.json` / `fr.json` (backend texts), or the game strings (item texts, in the **item language**).

### B3. `d2r-app`, `d2r-infra`, `d2r-http`

| Use | Where | What to do |
|---|---|---|
| **API DTOs** | `ItemRecord` (`d2r-app/src/scan/items_dto.rs`) | nothing; see below |
| **Search text** (B4) | `scan/search_index.rs` `append_item` | see below |
| **Filter** (B4) | `ItemQuery`, `ItemParams`, `items()` | see below |
| **Export** | `export/rows.rs` | see below |
| **Favourites snapshot** | `favourites/` | only if the list must show it when the item is gone; see below |

**API DTOs**: `ItemRecord` embeds `DescribedItem` as `item`. So a field of `DescribedItem` reaches `/api/items`, `/api/character`, `/api/stash`, the buffer and the move routes.

**Search text**: `append_item` writes the searched text. It writes a boolean as fixed words in both languages (`"ethere ethereal\n"`). For the sockets, `socket_text` of `d2r-core` `search` writes the number before each word of both languages. Test it in the module (`search_text` / `matching`).

**Filter**:

1. a field of `ItemQuery` (`search_index.rs`). One of two functions applies the filter:
   - `search`, called by `search_items` (`item_search.rs`), when the filter reads the group key or a facet;
   - `matching` (`search_index.rs`), in the other cases;
2. a parameter of `ItemParams` and `items()` in `backend/crates/d2r-http/src/router.rs`. Typed parameters use `deserialize_with = "boolean"` / `"number"`, giving the existing 400 errors;
3. tests in `router/tests.rs` (query parsing) and `item_search.rs` / `search_index.rs`;
4. the parameter in `openapi.yaml` and `api.md`;
5. an exchange in the golden files, which records the filter's request and its response:
   1. choose a name, such as `items-<parameter>`;
   2. add it to `API_REQUESTS` in `backend/crates/d2r-replay/src/index.rs`. This array lists the golden exchanges in the order the replay sends them. Put the name with the other `items-*` searches, for example after `items-combined`. Raise the size of the array by one (`[&str; N]`);
   3. create `backend/testdata/golden/api/en/<name>.json` and `backend/testdata/golden/api/fr/<name>.json`. The test `the_index_names_each_golden_file_of_each_language_once` (`index.rs`) requires one file per language for each name. Each file holds only the request:

      ```json
      {
        "request": {
          "method": "GET",
          "path": "/api/items",
          "params": { "<parameter>": "<value>" },
          "body": null
        }
      }
      ```

   4. run the update mode of the golden files ([Golden files](game-data-update.md#golden-files)). It sends the request and writes the `response` into both files;
   5. from `backend/`, review the written response with `git diff testdata/golden`.

**Export**: a column is a key of `HEADERS` and a cell of `row()` in `export/rows.rs`. Its header text is `export.column.<name>` in `translations/*.json`. Write the tests in `rows.rs`, and update RG-EXP in `functional-specification.md`.

**Favourites snapshot**:

1. `FavouriteItem` / `StoredFavourite` in `favourites/favourite_list.rs`;
2. filled in `stored` of `favourites/favourite_items.rs`;
3. the store tests of `d2r-infra/src/json_favourites_store.rs`;
4. `storage.md` (format of the favourites file) and the `FavouriteItem` schema;
5. an old list file has no such key: make the field optional on reading (`#[serde(default)]`), and test reading an old file.

### B4. Front end

1. `frontend/src/api.ts`: the field in `interface DescribedItem` (`number | null` for an `Option`), and in `FavouriteItem` if persisted.
2. Test fixtures that build a whole `DescribedItem` without a helper fail `vue-tsc` (`npm run build` also checks test files). Add the field there:
   - `BufferPanel.test.ts`, `ItemCardColumn.test.ts`, `ItemResultRow.test.ts`, `ItemTooltip.test.ts`, `ItemsView.test.ts` and `favourites.fixture.ts` hold `qualityLabel:` literals;
   - the helpers `item(over: Partial<DescribedItem>)` in `itemBadges.test.ts`, `ItemTooltip.test.ts`, `ItemTypeIcon.test.ts`, `ItemBadges.test.ts` need one default each;
   - `referenceItem.fixture.ts` builds a `ReferenceItem`, not a `DescribedItem`. This type takes only chosen fields of `DescribedItem`. The fixture needs the new field only when you also add it to `ReferenceItem` in `api.ts`. In that case, add it too to `ReferenceBase` or `ReferenceItem` (`d2r-core`), to the schema `ReferenceItem` of both `openapi.yaml` and to the golden files `reference-*`.
3. Show it, tests first (`src/**/<module>.test.ts`, API mocked with `vi.spyOn(api, …)`):

   | Shown as | Where | Test |
   |---|---|---|
   | a status icon in the lists | one rule in `frontend/src/itemBadges.ts` (see below) | `itemBadges.test.ts` |
   | a line of the item card | `components/common/item-card/ItemTooltip.vue`, with **`tItem()`** (item language), not `t()` | `ItemTooltip.test.ts` |
   | a filter | four files (see below) | `ItemFilters.test.ts`, `ItemsView.test.ts` |

   A badge rule is a `Rule` added to `RULES`. The order of `RULES` is the display order. The rule gives a colour, paths, and a `title` from `tItem('badge.<name>')`. It can also give `words`, from `tItem('badge.words.<name>')`. The words give the meaning of the badge in short form. The Items tab and the list of a sheet write them after the text of the badge, when the column is wide enough (`ItemBadges.vue`).

   The `title` and the `words` describe the item, so they are in the item language. A text with a count goes through `tItemCount`.

   A filter goes through four files:

   1. `itemFilters.ts`: its empty value, in `NO_FILTER`;
   2. `components/items/ItemFilters.vue`: its `field` and its control;
   3. `components/items/ItemsView.vue`: the `watch` of the query fields, and `activeFilters`;
   4. `api.ts`: the query string built by `items()`.

4. i18n: every new key in `locales/en.ts` (which defines the keys) **and** `locales/fr.ts`. `fr.ts` is typed `Record<Key, string>`: a missing key fails `vue-tsc`, and the parity test of `i18n.test.ts` checks it again.
5. CSS in the component or in `style.css`. A new colour or pattern goes into `ui-design.md`.

## Contract and golden files

1. `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` stay identical. Edit one, copy it over the other, then check:
   ```bash
   cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml
   ```
   - Every object is closed (`additionalProperties: false`). So a new `DescribedItem` field must go into `required` and `properties`. Otherwise `backend/crates/d2r-http/tests/contract_golden.rs` refuses the golden exchanges.
   - Bump nothing: the version changes only at a release.
2. Regenerate the golden files after an **intended** change of the output: see [Golden files](game-data-update.md#golden-files). This applies to procedure B3, and to procedure A when a reference save holds the new quality.
   - Review the diff line by line. A new `DescribedItem` field touches every item of `describe/` and `api/`. Check a few items against the game, and check that no other key moved.
   - Commit it with the change and the contract.
   - Details: [backend/testdata/golden/README.md](../../backend/testdata/golden/README.md).
3. A key added to a golden JSON goes in its alphabetical place. The reason: `cargo test --workspace` enables serde_json's `preserve_order`, but cargo-mutants does not.

## Checks

1. Run the tests: see [Running the tests](game-data-update.md#running-the-tests). Then run the mutations of the changed files. `cargo.exe xtask verify` runs all the mutations.
2. Run the application on a **copy** of the saves that holds the new items: see [Running on a copy of the saves](game-data-update.md#running-on-a-copy-of-the-saves).
3. Compare with the game:
   - the Scans tab has no error for the file;
   - each new item has the game's name, colour, quality label (en and fr), required level, defense, durability, sockets and properties;
   - the item **after** it in the same grid is right too: proof that the width is right;
   - the Items tab facet shows the new quality in its place, and the sort by quality puts it there;
   - the export puts it in the expected sheet;
   - move the item on the copy, then read the file in the game: the item is intact.

## Documents to update

| Document | What to write |
|---|---|
| `doc/functional/business-rules.md` | the rules of the new quality or field, each with its source (table and column, or "deduced from the game"): name, required level, colour, how it is saved (widths, version) |
| `doc/functional/functional-specification.md` | [`EF-OBJ-01`](../functional/functional-specification.md#ef-obj-01) (list of qualities, "name according to quality"), [`RG-EXP-02`](../functional/functional-specification.md#rg-exp-02) (sheet of the quality), any new requirement for a shown field or filter (`EF-` / `RG-`, without renumbering the others) |
| `doc/technical/data-model.md` | the `quality` list of `DescribedItem`, the sheet list, a new field of `DescribedItem` / `FavouriteItem` |
| `doc/technical/api.md` | a new filter parameter of `GET /items`, a new grouping key. A new quality: its key in "Lists of values", its place in "Order of the rows" |
| `doc/technical/openapi.yaml` (×2) | see [Contract](#contract-and-golden-files) |
| `doc/technical/storage.md` | a field added to the favourites snapshot |
| `doc/technical/architecture.md` | a new table of `d2r-game-data` (for a quality with its own table), a new module of `d2r-core`, the item reading if its structure changes |
| `doc/technical/ui-design.md` | the colour of the new quality in the "Item qualities" list; a new badge |
| `doc/technical/frontend.md` | a new filter, badge or tooltip line, new i18n keys |
| `doc/development/testing.md` | "Current state", once the checks are green |
| `doc/procedures/game-data-update.md` and this file | the field table above and "How an item is stored in a save", if the item layout changed |
| `doc/functional/user-guide.md` | the new quality or field when it is visible (screenshots retaken if a shown screen changes, PDF regenerated with `npm run user-guide:pdf`) |
| `README.md` | the supported game version, if the patch changes it |
| `CLAUDE.md` | a new grouping key ("Result grouping keys"), a new pitfall |

## Pitfalls

| Pitfall | What to know |
|---|---|
| **Exact widths or nothing** | A bit too many or too few gives no error at that place. The error comes later, on another field or another item, or never. Always prove the width with an item followed by a rune in the tests, and on a real save with the next item. |
| **Two languages** | `qualityLabel` and every text of `DescribedItem` are in the **item language** (`itemLanguage`, `Languages.items` of the scan). The export headers and sheet names, the facet title and the errors are in the **interface language**. On the front, a text that describes an item uses `tItem()`, or `tItemCount()` for a count: the item card, the status icons, the lines that differ between copies (`copyDifferences.ts`). The Skills tab also uses `tItem()`, for the texts of the game, the sources of a level and the title of the skills given by items. The other texts use `t()`. |
| **Runeword label** | A runeword keeps its quality key but takes the label "Runeword" (`quality()`). The facet, the sort and the class use `runeword`. Keep this order of precedence for a new quality. |
| **Translations of the backend** | `en.json` and `fr.json` have the same keys and `{parameters}`, with the keys sorted. Each key is written as a literal in `crates/*/src`. Otherwise the `translations` tests fail. |
| **Contract** | `Quality`, `QualityFacetKey`, the export sheet enum and the closed objects must follow the code. The two copies of `openapi.yaml` must stay identical. |
| **Golden key order** | Alphabetical for the files written by the tests. Review the whole diff. |
| **Hidden items** ([`showMiscItems`](../technical/configuration.md#showmiscitems): the setting that lists the miscellaneous items, [`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01)) | A new field shown in the lists must also be right on the hidden items served in `hiddenItems` for the layouts. The hidden items are not searched nor counted. |
| **Compact items** | They have no quality and few fields. Do not read for them a field that only complete items have. |
| **Lints** | `unreachable_pub`: a helper that stays in the crate is `pub(crate)`. `clippy::cast_possible_truncation`: no truncating `as`, use `read_bits_u8::<N>` / `read_bits_u16::<N>`. |
| **Coverage** | 100 % lines and branches. A new `match` arm with no test fails the gate. Never add a `DEBT` line to a ledger. |
| **`QualityData` is `Copy`** | A variant holding a `String` or a `Vec` breaks it. |
| **Reference saves** | Never modified (alter an in-memory copy). A new one needs the user's approval. |
| **Windows only** | The backend has no WSL fallback. Run `cargo.exe` from WSL, with `WSLENV` for the variables. |

## Checklist

- [ ] Saved layout known: value or flag, widths, version, place in the item, compact or complete
- [ ] `d2r-save`: `Quality` / `QualityData` / `read_quality_data`, or the field read in `read_complete` / `read_compact` (version-gated), `Item` and `Item::new`; tests prove the width with a following rune
- [ ] `d2r-game-data`: the module of the new table, if the quality has one
- [ ] `d2r-core`: key and label (`quality()`), `quality.<key>` in `en.json` and `fr.json`, name, required level, the `_` arms reviewed; or the `DescribedItem` field and `golden_describe.rs`
- [ ] `d2r-app`: `QUALITY_ORDER`, `Sheet::of` (and a sheet if decided), grouping and counts reviewed; search text, filter, export column, favourites snapshot as decided
- [ ] `d2r-http`: filter parameter if any
- [ ] `openapi.yaml` ×2 identical (`cmp`); golden files regenerated twice and reviewed
- [ ] Front: `.q-<key>` and `--q-<key>` in `style.css`; or `api.ts`, fixtures, component, badge, `en.ts` / `fr.ts`
- [ ] Checks green: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`
- [ ] Checked on a copy of the saves against the game (the item after the new one too), the server stopped with `--quit` and its own settings file
- [ ] Documents updated (table above), user guide and its PDF if visible
