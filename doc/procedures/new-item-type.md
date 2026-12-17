# Adding a new item type or category

[← Index](../../llm.md)

Manual procedure (user request, 2026-12-17), to follow when a patch of Diablo II: Resurrected adds a **new item type** (a new row of `itemtypes.txt`: a new family of weapons or armour, a new kind of miscellaneous item, a new quest item kind…) or when the application should show a **new category** (a new chip in the "Type" facet of the Items tab, a new pictogram, a new export sheet rule). Symptoms today: a save that holds an item of a new base code is unreadable ("Unknown item: 'xyz'" in the Scans tab, `UnknownItem`) until the codec tables are refreshed; once they are, an item whose type reaches none of the known category roots is shown as **Misc** (`misc` chip, scroll pictogram), cannot be equipped, and is listed even if it is a consumable that should be hidden. The general steps of a patch (spot the problem, work on a copy of the saves, get the new tables from their sources) are in [game-data-update.md](game-data-update.md); this file covers what is specific to types and categories. A new equipment slot or storage place is in [new-item-location.md](new-item-location.md), a class restriction of a new class in [new-class-or-skills.md](new-class-or-skills.md), a change of the bits of an item in [new-save-format.md](new-save-format.md) and [new-item-quality-or-field.md](new-item-quality-or-field.md).

## Words used here

| Word | Meaning | Where it lives |
|---|---|---|
| **base code** | the 3–4 letter code of an item saved in the file (`cap`, `amu`, `cm3`) | `code` column of `weapons.txt` / `armor.txt` / `misc.txt` |
| **item type** | the `type` column of a base (`helm`, `swor`, `scha`…), a row of `itemtypes.txt` | `ItemBase.type_code` (`d2r-core`) |
| **type tree** | each type of `itemtypes.txt` has up to two parents (`Equiv1`, `Equiv2`); a type "descends from" a root when a chain of parents reaches it | `ItemTypes::descendants` ([`d2r-save/src/codec_tables.rs`](../../backend/crates/d2r-save/src/codec_tables.rs)) |
| **family** | the set of types descending from a root type (`weap`, `h2h`, `bowq`…), used by a rule | computed when the tables are parsed |
| **category** | the grouping the application shows (15 values: `rune`, `gem`, `jewl`, `char`, `ring`, `amul`, `helm`, `tors`, `shld`, `glov`, `boot`, `belt`, `weap`, `poti`, `misc`) | `Category` enum ([`d2r-core/src/codec_tables.rs`](../../backend/crates/d2r-core/src/codec_tables.rs)), serialized as its root type code |

Rule today (`business-rules.md`, "Item types"): the category of a base is the **first** category of `Category::PRIORITY` whose root its type descends from, `misc` otherwise. The type tree is read from `itemtypes.txt`, so a new type that the game attaches under an existing root (a new sword type under `weap`, a new helm type under `helm`) gets its category, families and slots **without any code change**. Code is needed only when the new type is a new root, or when a rule hard-codes a list of types or codes.

## Decide which case you are in

Open the new `itemtypes.txt` (from the sources of [game-data-update.md](game-data-update.md#sources-of-the-game-tables)) and, for the new type, follow `Equiv1` / `Equiv2` up to the roots.

| Case | Example | What to do |
|---|---|---|
| **A. New type under an existing category root** | a new weapon type `Equiv1 = mele` (itself under `weap`); a new body armour type under `tors` | tables only (step 1), then the hard-coded lists of step 2 if one of them should include it; images (step 9) |
| **B. New miscellaneous kind to hide** (`RG-OBJ-01`) | a new consumable under `misc` that should behave like potions or scrolls; a new real quest item | tables, then `MISC_ITEM_TYPES` or `REAL_QUEST_ITEMS` (step 3) |
| **C. New category** (a chip of its own in the Type facet) | a new root type `talm` "Talismans" under `misc` that users should filter on | tables, then a new `Category` variant (step 4), contract (step 6), front pictogram and filters (steps 7–8) |
| **D. New family with game rules** | a new launcher / ammunition pair, a new weapon family mercenaries can hold, a new two-weapon rule | tables, then the rule's hard-coded families (step 2), `business-rules.md` |
| **E. The type changes how the item is saved** | a new root that the game reads with defense / durability without descending from `armo` / `weap`, or with extra bits in normal quality | not a table change: see [new-save-format.md](new-save-format.md); `d2r-save` flags (step 5) |

Most patches are case A: refresh the tables, check that every hard-coded list still says the right thing, add images.

## Impact by layer

### Backend internal

| Crate | Where the type / category is used | Changes when |
|---|---|---|
| `d2r-save` | [`codec_tables.rs`](../../backend/crates/d2r-save/src/codec_tables.rs) `parse_items` (line 155): the flags of `ItemBase` (`armor`, `weapon`, `gold`, `stackable`, `charm`, `body_part`, `player_part`, `scroll_or_book`, `quest`, `quest_difficulty`) from the descendants of the roots `armo`, `weap`, `gold`, `char`, `body`, `play`, `scro`, `book`; [`item.rs`](../../backend/crates/d2r-save/src/item.rs) reads defense and durability for `armor` (line 581), durability for `weapon`, a charm affix / 10 or 5 skipped bits in normal quality (`read_normal_data`, line 728) | always: the tables (`donnees/codec/105/`); code only for case E |
| `d2r-core` | [`codec_tables.rs`](../../backend/crates/d2r-core/src/codec_tables.rs): `Category` (enum, `PRIORITY`, `code()`, `label()`), `ItemBase.category`, `charm`, `throwing_potion`, `misc_item` (`MISC_ITEM_TYPES`, `REAL_QUEST_ITEMS`), `inv_width` / `inv_height`, `tier`; [`placement/equipment.rs`](../../backend/crates/d2r-core/src/placement/equipment.rs): slots (`BodyLoc1` / `BodyLoc2`), class (`Class`), `weap` / `h2h` families, quiver pairs, `MERCENARY_FAMILIES` and `mercenary_slots`; [`placement/attributes.rs`](../../backend/crates/d2r-core/src/placement/attributes.rs) `socketed_properties` (weapon / shield / armour kind for `gems.txt`, line 535), `charm_of_the_inventory`; [`statistics/damage.rs`](../../backend/crates/d2r-core/src/statistics/damage.rs) (mercenary weapon: `Category::Weapon`); [`scan_labels.rs`](../../backend/crates/d2r-core/src/scan_labels.rs) `materials_location` (line 143); [`describe/described_item.rs`](../../backend/crates/d2r-core/src/describe/described_item.rs) (`category`, `category_label`, `equip_slots`, `required_class`, `inv_width`, `inv_height`); [`translations/en.json`, `fr.json`](../../backend/crates/d2r-core/translations/en.json) (`category.*`) | case A: nothing, unless a hard-coded list must include it; B, C, D: code |
| `d2r-app` | [`scan.rs`](../../backend/crates/d2r-app/src/scan.rs) `MiscItems::hides` (line 68, hidden items); [`scan/item_search.rs`](../../backend/crates/d2r-app/src/scan/item_search.rs) (`category` filter line 35, category facet order by `Category::PRIORITY` line 221, base-type facet `codes`, grouping keys); [`scan/search_index.rs`](../../backend/crates/d2r-app/src/scan/search_index.rs) (the category label is searched text, line 153); [`scan/stash_scan.rs`](../../backend/crates/d2r-app/src/scan/stash_scan.rs) (`runes`, `gems` counters by category, line 152); [`export/sheet.rs`](../../backend/crates/d2r-app/src/export/sheet.rs) `Sheet::of` (line 88: potions and throwing potions never exported, charms, runes / gems / normal misc as materials); [`item_move/save_items.rs`](../../backend/crates/d2r-app/src/item_move/save_items.rs) (materials-tab location by category, line 156); [`favourites/`](../../backend/crates/d2r-app/src/favourites/favourite_list.rs) (`StoredFavourite.category`, the code as a string) | C (new variant: facet order is automatic, `Sheet::of` and `materials_location` need a decision), B (hidden), D |
| `d2r-infra` | the favourites JSON store writes `category` as a free string ([`json_favourites_store.rs`](../../backend/crates/d2r-infra/src/json_favourites_store.rs)) | never: the format is unchanged, an old snapshot is refreshed after the next scan |
| `d2r-http` | `GET /api/items?category=` passes the string through ([`router.rs`](../../backend/crates/d2r-http/src/router.rs), line 551); the contract test validates the golden files against `openapi.yaml` | C: the contract enum |
| `d2r-server` | nothing | never |

### Front / back interface

| Element | Today | Changes when |
|---|---|---|
| `DescribedItem.category` / `categoryLabel` (`ItemRecord.item`), `SetMember.category`, `FavouriteItem.category`, `ItemPage.categories` (facet), `ItemPage.codes` (base types of the chosen category), query parameter `category` | `category` is the root type code (serialized by `impl Serialize for Category`), `categoryLabel` the backend text in the **item language** | C: one more enum value in `openapi.yaml` (`Category`, line 1197) and `data-model.md` |
| `DescribedItem.equipSlots`, `invWidth`, `invHeight`, `requiredClass`, `tier` | from the tables | never (values only) |
| `hiddenItems`, `hiddenCells` of `CharacterDetail` / `StashDetail` | from `ItemBase.misc_item` | B: values only |
| Golden files | `backend/testdata/golden/describe/*` and `api/*` hold the category of each item of the reference saves | when a reference item changes category, or a new category appears in a response |

### Front internal

| File | What it does with the category or the code | Changes when |
|---|---|---|
| [`frontend/src/api.ts`](../../frontend/src/api.ts) | `category: string` (lines 195, 249, 840): not a union, no type change needed | never |
| [`frontend/src/itemTypeIcons.ts`](../../frontend/src/itemTypeIcons.ts) | `CATEGORY_PATHS` (one SVG pictogram per category), `CODE_PATHS` (per code, the three charm sizes) | C: a pictogram for the new category; A: optional per-code pictogram |
| [`frontend/src/itemIcons.ts`](../../frontend/src/itemIcons.ts) + `assets/` | real images by code: `assets/items/` (runes, gems, materials), `assets/bases/index.json` (bases), `VARIANTS` (codes whose image depends on `graphic`: `cm1`, `cm2`, `cm3`, `cs2`, `rin`, `amu`, `jew`), `assets/uniques/` | A, C: a new image; a new type with several pictures (`VarInvGfx` of `itemtypes.txt`): `VARIANTS` |
| [`frontend/src/components/ItemTypeIcon.vue`](../../frontend/src/components/ItemTypeIcon.vue) | falls back to `misc` without a category (line 35) | never |
| [`frontend/src/components/ItemsView.vue`](../../frontend/src/components/ItemsView.vue) | category chips from `result.categories` (labels come from the backend); `SUB_TYPE_CATEGORIES = new Set(['char'])` (line 110) enables the base-type chips; their icon is drawn with `category="char"` hard-coded (line 243) | C, if the new category should have sub-type chips |
| [`frontend/src/charmTones.ts`](../../frontend/src/charmTones.ts) | `category !== 'char'` → no tone (line 17) | only if a new charm-like category should be toned |
| [`frontend/src/itemBadges.ts`](../../frontend/src/itemBadges.ts) | `STAT_CODES` (line 136: `cm1`, `cm2`, `cm3`, `jew`, `cjw`, `rin`, `amu`) shows stat icons; the grand charm rule checks `cm3` | only if the new type should get status icons (by code) |
| [`frontend/src/components/StashDetail.vue`](../../frontend/src/components/StashDetail.vue) | `MATERIALS` (line 160) groups the stacks of the materials tab by code into keys, organs, essences, shards, statues, `other` otherwise | a new material code (see [new-item-location.md](new-item-location.md) for a new tab) |
| `frontend/src/locales/*.ts` | no category key: the labels come from the backend | never |

## What happens today with an unknown value

Found by reading the code (2026-12-17).

| Where | Unknown value | What happens |
|---|---|---|
| `d2r-save` reading | base code missing from `weapons.txt` / `armor.txt` / `misc.txt` of the codec | `CodecTables::item` returns `ReadError::UnknownItem` ([`d2r-save/src/codec_tables.rs:130`](../../backend/crates/d2r-save/src/codec_tables.rs)); the item list of that save (or stash tab) fails, the file shows in the Scans tab with "Unknown item: '{code}'" (`error.read.unknownItem`) |
| `d2r-save` reading | known code whose type is missing from `itemtypes.txt`, or descends from none of the eight roots | every flag false: no defense, no durability, no charm affix, nothing skipped in normal quality. Correct only if the game saves it the same way (case E otherwise: misalignment, then `UnknownStat` or garbage a little further) |
| `d2r-core` category | type outside every category root, or type missing from `itemtypes.txt` | `Category::Misc` (`map_or(Category::Misc, …)`, [`d2r-core/src/codec_tables.rs:348`](../../backend/crates/d2r-core/src/codec_tables.rs)); tested by `takes_the_first_category_containing_the_type` (`"zzz"`, `""`) |
| `d2r-core` hidden items | new consumable type outside `MISC_ITEM_TYPES` roots, new quest code outside `REAL_QUEST_ITEMS` | `misc_item = false` (line 369): the item is **listed**, searched and counted like any item |
| `d2r-core` equipment | type without a row, or without `BodyLoc1` / `BodyLoc2` | `EquipmentTypes::slots` returns no slot ([`placement/equipment.rs:606`](../../backend/crates/d2r-core/src/placement/equipment.rs)): `equip_slots` is `[]`, a move to a doll is refused `NotEquippable` (line 467); a type whose `Class` is not in `CLASS_CODES` has no class restriction (`class_id`, line 618) |
| `d2r-core` sockets | category other than `Weapon` / `Shield` | runes and gems give their **armour** properties (`_ => Socketed::InArmor`, [`placement/attributes.rs:538`](../../backend/crates/d2r-core/src/placement/attributes.rs)) |
| `d2r-core` materials tab | category other than `Rune` / `Gem` | the stack goes to the "Materials" tab (`_ => Location::StashMaterials`, [`scan_labels.rs:147`](../../backend/crates/d2r-core/src/scan_labels.rs)) |
| `d2r-core` description | base code unknown to the description tables | `describe_item` panics (`expect("base of a read item")`, [`describe/described_item.rs:127`](../../backend/crates/d2r-core/src/describe/described_item.rs)); cannot happen while both crates read the same `SOURCES_105` (the description reads the codec files of `d2r-save`) |
| `d2r-app` export | category `Misc` | normal quality → sheet "Runes, gems and materials"; other qualities → the sheet of the quality (`Sheet::of`, [`export/sheet.rs:100`](../../backend/crates/d2r-app/src/export/sheet.rs)) |
| `d2r-app` search | `category=` value that is no category | no item matches (`category == item.category.code()`, [`scan/item_search.rs:35`](../../backend/crates/d2r-app/src/scan/item_search.rs)): an empty page, no error |
| `d2r-app` facet order | category key not in `Category::PRIORITY` | last (`ordered`, `unwrap_or(usize::MAX)`, line 280); cannot happen with the enum |
| Contract | a category value outside the `Category` enum of `openapi.yaml` | nothing at run time; `contract_golden.rs` fails if a golden response holds it |
| Front icon | category without an entry in `CATEGORY_PATHS` | the `misc` scroll pictogram (`CATEGORY_PATHS[category] ?? CATEGORY_PATHS.misc`, [`itemTypeIcons.ts:66`](../../frontend/src/itemTypeIcons.ts)); tested by "prend le parchemin des objets divers pour une catégorie inconnue" in `itemTypeIcons.test.ts` |
| Front icon | code without image | `itemImage` returns `undefined` ([`itemIcons.ts`](../../frontend/src/itemIcons.ts)), then the code pictogram, then the category pictogram |
| Front Type facet | new category | a chip with the backend label and count, no sub-type chips (`SUB_TYPE_CATEGORIES`) |
| Favourites | stored `category` of an old snapshot | any string is accepted; the icon falls back to `misc` if unknown; the snapshot is refreshed after the next scan that finds the item |

## Procedure

Strict TDD (see [testing.md](../development/testing.md)): for each step that changes code, the test first (red), then the code (green), then refactor; tests go through the runners; 100% line and branch coverage. Work on a feature branch `feature/<short-name>` created from `main`.

### 1. Refresh the type and base tables (all cases)

Files: `backend/crates/d2r-save/donnees/codec/105/itemtypes.txt`, `armor.txt`, `weapons.txt`, `misc.txt` (tab-separated, same columns, same line endings: these files are `-text`, see `backend/.gitattributes`). The description (`d2r-core`) and the equipment rules read **the same files** (`SOURCES_105`), so there is a single copy to update. Strings of the new bases: `backend/crates/d2r-core/donnees/strings/item-names.json` (`Key` = `namestr` of the base, `enUS`, `frFR`).

1. Compare with the embedded tables first and report the differences to the user ([game-data-update.md](game-data-update.md#refreshing-the-embedded-tables)).
2. Replace the files.
3. For the new type, write down: its roots (`Equiv1` / `Equiv2` chain), `BodyLoc1` / `BodyLoc2`, `Class`, `Shoots` / `Quiver`, `VarInvGfx`, `Throwable`, `Beltable`; for each new base: `code`, `type`, `type2`, `namestr`, `invwidth`, `invheight`, `stackable`, `quest`, `normcode` / `ubercode` / `ultracode`.

Tests to write or update:

- `d2r-save` [`codec_tables.rs`](../../backend/crates/d2r-save/src/codec_tables.rs) `reads_the_item_bases_of_the_game_tables`: add one new base code and assert its flags (`armor`, `weapon`, `charm`…), so the new type is proven to reach its root.
- `d2r-core` [`codec_tables.rs`](../../backend/crates/d2r-core/src/codec_tables.rs) `reads_the_items_of_the_game_tables`: assert the `ItemBase` of one new base (category, `type_code`, size, tier, `misc_item`).
- A reference save holding the new item, if the user provides one (copy of a real save, added to `backend/testdata/saves/` only with the user's approval): `d2r-save/tests/reference_saves.rs` reads it; the golden files then cover it (step 6).

### 2. Check every hard-coded family (cases A and D)

These lists are **not** derived from the tables. Reread each one against the new type and decide, with the user when it is a game rule nobody documented:

| List | File | Meaning | Add the new type when |
|---|---|---|---|
| roots of the codec flags `["armo", "weap", "gold", "char", "body", "play", "scro", "book"]` | `d2r-save/src/codec_tables.rs` `parse_items` | which bits follow in the save | never for a table update (case E) |
| `Category::PRIORITY` and `Category::code()` | `d2r-core/src/codec_tables.rs` | categories | case C |
| `MISC_ITEM_TYPES` (`poti`, `book`, `scro`, `key`, `bowq`, `xboq`, `tpot`, `play`) | `d2r-core/src/codec_tables.rs` line 314 | hidden items (`RG-OBJ-01`) | case B, a new root of consumables |
| `REAL_QUEST_ITEMS` (14 codes) | same file, line 320 | quest items that are hidden | case B, a new quest item that is a real quest item (others of type `ques` stay listed) |
| `["char", "tpot"]` | same file, `parse_items` | `charm`, `throwing_potion` (never exported) | a new throwing consumable outside `tpot` |
| `family("weap")`, `family("h2h")` | `d2r-core/src/placement/equipment.rs` `EquipmentTypes::parse` | two weapons (barbarian), two claws (assassin) | a new claw-like family |
| quiver pairs `(bowq, bow)`, `(xboq, xbow)` | same, `quivers` | ammunition only with its launcher | a new launcher / ammunition pair (the game has `Shoots` / `Quiver` columns, not read today) |
| `MERCENARY_FAMILIES` and `mercenary_slots` | same, line 461 and `mercenary_slots` | what each mercenary holds | a new type a mercenary can hold |
| `BARBARIAN`, `ASSASSIN` | same | class rules of the hands | a new class: [new-class-or-skills.md](new-class-or-skills.md) |
| `Socketed::InWeapon` / `InShield` / `InArmor` | `d2r-core/src/placement/attributes.rs` `socketed_properties` | which column of `gems.txt` | a new category that the game treats as a weapon or shield (`gems.txt` only knows the three kinds) |
| `materials_location` | `d2r-core/src/scan_labels.rs` | tab of a materials stack | a new stack category with its own tab ([new-item-location.md](new-item-location.md)) |
| `Sheet::of` | `d2r-app/src/export/sheet.rs` | export sheet | a new category that should not follow "normal misc = materials" |
| `stash_scan` counters `runes`, `gems` | `d2r-app/src/scan/stash_scan.rs` | the summary of a shared stash | a new counted kind (that is a DTO field: [new-item-quality-or-field.md](new-item-quality-or-field.md)) |

Tests: each list has a unit test next to it, built on small inline tables (`items(types, weapons, armor, misc)` in `d2r-core` `codec_tables.rs` tests, `character(…)` helpers in `equipment.rs` tests); extend the one of the list you change, e.g. `a_misc_item_has_a_type_descending_from_a_hidden_root_type` (add the new root to `hidden` and its descendant to the inline tree), `the_misc_items_of_the_game_tables` (add a real code of the new tables), the quiver tests of `equipment.rs` (`check(&armed, quiver, Slot::LeftHand)` pattern), `potions_and_throwing_potions_are_never_exported` of `sheet.rs`.

### 3. A new hidden kind (case B)

1. Test first in `d2r-core/src/codec_tables.rs`: in `a_misc_item_has_a_type_descending_from_a_hidden_root_type`, add the new root and one descendant to the inline `types` and to `hidden`; in `the_misc_items_of_the_game_tables`, add one real code. For a quest item, `only_the_real_quest_items_are_misc_items` (move the code from `others` to `real`).
2. Code: add the root to `MISC_ITEM_TYPES` (bump the array length `[&str; 8]`) or the code to `REAL_QUEST_ITEMS` (`[&str; 14]`); update their doc comments and the doc comment of `ItemBase.misc_item`.
3. No other code: `MiscItems::hides` ([`d2r-app/src/scan.rs`](../../backend/crates/d2r-app/src/scan.rs)) reads `misc_item`; the hidden items go to `hiddenItems` / `hiddenCells`, and the move refuses them to a shared stash or the buffer (`HIDDEN_ITEM_TO_SHARED_STASH`, `HIDDEN_ITEM_NOT_BUFFERABLE`).
4. `d2r-app/src/scan.rs` test `the_misc_items_are_hidden_only_while_the_setting_hides_them` lists codes: add the new one.
5. Documents: `RG-OBJ-01` of `functional-specification.md` (the list of kinds), `CLAUDE.md` "Hidden items" (the list), `business-rules.md`.

### 4. A new category (case C)

Example: a new root `talm` (Talismans). In [`backend/crates/d2r-core/src/codec_tables.rs`](../../backend/crates/d2r-core/src/codec_tables.rs):

1. **Tests first**, in the same file:
   - `a_category_is_written_as_its_key_of_the_game`: the expected JSON list gets `"talm"` at its place in `PRIORITY`;
   - `takes_the_first_category_containing_the_type`: add the root to the inline `types` (with its parent, e.g. `talm\tmisc\t\n`), a descendant, and the case `("<descendant>", Category::Talisman)`; if the new type also descends from another category root, add a case proving which one wins;
   - a label test (the existing tests of `label` / translations check that every key exists in both languages).
2. **Enum**: add the variant with its doc comment (`/// \`talm\`.`), in `Category`.
3. **Priority**: insert it in `Category::PRIORITY` and bump the length (`[Category; 15]` → `16`). The position is a decision: it is both the detection order (the first root containing the type wins; `Misc` must stay last, it contains almost everything) and the order of the chips in the Type facet (`Facets::sorted` in `item_search.rs`). Put it before any category whose root it also descends from.
4. **`code()`**: `Category::Talisman => "talm",` (the root type code of `itemtypes.txt`; it is also the API value).
5. **`label()`**: `Category::Talisman => "category.talisman",`, and the key in **both** [`translations/en.json`](../../backend/crates/d2r-core/translations/en.json) and `fr.json`, in alphabetical place (`"category.talisman": "Talismans"` / `"Talismans"`); the tests of `d2r_core::translations` check the same keys in both files, sorted, each used as a literal.
6. The `match` of `code()` and `label()` are exhaustive: the compiler lists them. Every other `match` on `Category` has a wildcard (`Sheet::of`, `materials_location`, `socketed_properties`): decide for each whether the wildcard is right and, if not, add an arm with its test (`sheet.rs` tests, `scan_labels.rs` `materials_location` test, `attributes.rs` socketed tests).
7. Nothing to do in `item_search.rs`: the facet order comes from `PRIORITY`; but add a case to its tests if the order matters to the user (`search_items` tests build items with `kind(…, Category::…, …)`).
8. Favourites: nothing (the code is stored as a string).

### 5. A type that changes the bits (case E)

If the game reads the new root with its own bits (defense, durability, an extra field in normal quality), the reading must learn it in `d2r-save`: a new flag of `ItemBase` (`d2r-save/src/codec_tables.rs`, its root added to the list of `parse_items`), read in `read_complete` / `read_normal_data` of [`item.rs`](../../backend/crates/d2r-save/src/item.rs), with a test on a save that holds such an item (`skips_the_bits_specific_to_body_parts_scrolls_and_books` is the model). This is a format change: follow [new-save-format.md](new-save-format.md) for the version handling, and bit widths always through `read_bits_u8::<N>` / `read_bits_u16::<N>` (`clippy::cast_possible_truncation`).

### 6. Contract and golden files

Only when a response changes (case C, or a reference item changes category, size, slots…):

1. Both copies of the contract, identical: `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml`, schema `Category` (line 1197): add the code to `enum` (keep the order of `PRIORITY`). Check with `cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml`.
2. Regenerate the golden files (see [`backend/testdata/golden/README.md`](../../backend/testdata/golden/README.md)):

   ```bash
   export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
   cd backend
   D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast
   # a second time if a read-only test ran before its writer
   git diff testdata/golden
   ```

   Review the diff line by line: only the items of the new type may change (`category`, `categoryLabel`, `equipSlots`, the `categories` facets of `api/*/items-*.json`). An unexpected difference is a bug.
3. A new reference save (with the user's approval) adds `parse/`, `describe/en|fr/` files and possibly API exchanges (`API_REQUESTS` of `d2r-replay`).

### 7. Front end: icon and image

1. **Pictogram** of a new category (case C): [`frontend/src/itemTypeIcons.ts`](../../frontend/src/itemTypeIcons.ts), one entry in `CATEGORY_PATHS`, key = the category code, value = SVG paths in a `0 0 24 24` viewBox, stroke only (the other entries are the model; keep the French comment style of the file). Test first in `itemTypeIcons.test.ts`: extend "dessine le pictogramme de la catégorie d'un objet sans image" with the new category (expects `kind: 'svg'` and the new paths, not those of `misc`).
2. **Per-code pictogram** (optional, e.g. sizes of a family, like the charms): `CODE_PATHS`.
3. **Real image** of a new base: PNG in `frontend/src/assets/bases/` and its line in `assets/bases/index.json` (`"<code>": "<file name without .png>"`), source and rules in `assets/bases/README.md`; a material image in `assets/items/<code>.png`. Test: `itemIcons.test.ts` / `itemTypeIcons.test.ts` ("prend l'image réelle quand le projet en a une").
4. **Image variants** (`VarInvGfx` > 0 in `itemtypes.txt`: the save carries a `graphic` number): add the code to `VARIANTS` of [`itemIcons.ts`](../../frontend/src/itemIcons.ts) with its images in the order of the game (checked on game screenshots), files in `assets/charms/` or `assets/jewelry/` (the glob only reads these two folders). Test: "tient compte de la variante et de l'unique de l'objet".

### 8. Front end: filters and badges

1. **Sub-type chips** (case C, when users must tell the bases of the category apart, like charm sizes): add the code to `SUB_TYPE_CATEGORIES` in [`ItemsView.vue`](../../frontend/src/components/ItemsView.vue) (line 110), and replace the hard-coded `category="char"` of the chip icon (line 243) by `:category="query.category"`, otherwise the sub-type chips of the new category draw the charm pictogram when the base has no image. The backend already returns `codes` for any category asked. Tests in `components/ItemsView.test.ts` (the `.sub-types` tests around line 337: the chips appear for the category, not for another; the click sets `code`).
2. **Status icons** by code: `STAT_CODES` and the rules of [`itemBadges.ts`](../../frontend/src/itemBadges.ts), tests in `itemBadges.test.ts` (one rule per icon, see `CLAUDE.md` "Icons").
3. **Charm tone**: [`charmTones.ts`](../../frontend/src/charmTones.ts) only if the new category is a kind of charm.
4. **Materials tab** grouping: `MATERIALS` of `StashDetail.vue`, with its i18n labels (`locales/en.ts` defines the key, every `locales/<code>.ts` gets it, `i18n.test.ts` checks parity).
5. **i18n**: nothing for the category itself (the label comes from the backend in the item language). Any new front text goes into every `locales/<code>.ts`.

### 9. Checks

1. Through the runners (never run them yourself in the orchestrated workflow): `cd backend && cargo.exe xtask verify --without-mutants`; `cd frontend && npm run test:coverage && npm run build`.
2. On a **copy** of the saves (never the real ones), with a save of the new version holding the new item, a temporary settings file, a port other than 8080, no tray icon, and a copy of `frontend/dist/`:

   ```bash
   cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
     --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192 --d2r.tray=false \
     --d2r.web-dir='C:/path/to/copy-of-dist/'
   # stop it with the same settings file:
   cargo.exe run --release -p d2r-server -- --quit --d2r.settings-file='C:\path\to\tmp\settings.json'
   ```

   (see [development.md](../development/development.md#running-without-touching-the-real-saves)).
3. Compare with the game: the item is read (no line in the Scans tab), its name and size in the grid, its chip in the Type facet (`category` chip, count), its icon, the doll slots where it can be dropped (`equipSlots`), its class restriction, whether it is hidden when "Show miscellaneous items" is off, the sheet it goes to in the export, its properties with a rune in it (weapon / shield / armour column of `gems.txt`).

## Documents to update

| Document | What to write |
|---|---|
| [`business-rules.md`](../functional/business-rules.md) | "Item types": the list of categories (in `PRIORITY` order) and of the families with their roots; "Hands" / "Equipment slots" for a new family rule; the source of each rule (table and column, or "deduced from the game") |
| [`functional-specification.md`](../functional/functional-specification.md) | `RG-OBJ-01` for a new hidden kind; `EF-RECH-03` for new sub-filters; `RG-EXP-*` if the export sheets change; `EF-OBJ-03` for images |
| [`data-model.md`](../technical/data-model.md) | the comment listing the `category` values (line 16) |
| `openapi.yaml` (×2) | `Category` enum (step 6) |
| [`api.md`](../technical/api.md) | only if the meaning of `category` / `code` of `/items` changes |
| [`frontend.md`](../technical/frontend.md) | Items tab (`SUB_TYPE_CATEGORIES`), icons |
| [`ui-design.md`](../technical/ui-design.md) | a new pictogram, sub-type chips, item images |
| [`architecture.md`](../technical/architecture.md) | only if a module is added (a new flag or family module) |
| [`user-guide.md`](../functional/user-guide.md) | the Items tab facets (line 205) if a category or sub-filter is visible; screenshots retaken and PDF regenerated (`npm run user-guide:pdf`) when a screen changes |
| [`CLAUDE.md`](../../CLAUDE.md) | "Hidden items" list (case B), "Icons" |
| `README.md` | game version, only with the patch ([game-data-update.md](game-data-update.md)) |
| [`testing.md`](../development/testing.md) | "Current state" once the tests are validated |
| `assets/bases/README.md`, `assets/uniques/README.md` | the source of each new image |

## Pitfalls

- **Two languages**: `categoryLabel` is written in the **item language** (`itemLanguage`, `Languages.items`), not the interface language; the Type facet labels therefore follow the item language. The category key (`category`) never changes with the language.
- **Priority order**: a type with two parents in two categories takes the first one of `PRIORITY` (`hybrid` → `Helm` in the tests); `type2` of a base is ignored (`the_second_type_does_not_change_the_category`). Adding a category before another one can move existing items: review the golden diff.
- **Hidden items** stay in the grids (their cells are occupied, `hiddenCells`), even if a new kind is hidden; potions and throwing potions are never exported, whatever the setting.
- **Item positions**: the size of a new base comes from `invwidth` × `invheight`; a size of 0 or an unknown base takes one cell and cannot be moved (`UNKNOWN_SIZE`).
- **Contract enum**: the `Category` enum of `openapi.yaml` does not hold `poti` today (see gap below); a response with a value outside the enum only fails in `contract_golden.rs`, so a category that no reference save holds is not checked by any test.
- **Two `ItemTypes` readers**: `d2r-save::codec_tables::ItemTypes` is the only tree; `d2r-core` and `placement::equipment` reuse it with `SOURCES_105`. Do not copy the tables into `d2r-core`.
- **Lints**: `unreachable_pub` (a new helper not used outside its crate is `pub(crate)`), `clippy::cast_possible_truncation` (no truncating `as`), arrays sized by hand (`[Category; 15]`, `[&str; 8]`, `[&str; 14]`): the compiler reports a wrong length.
- **Translations**: a `category.*` key in `en.json` and `fr.json`, sorted, same parameters, used as a literal in `crates/*/src` (the four tests of `d2r_core::translations`).
- **Golden key order**: no new key here, but a new field added with a category would go in its alphabetical place.
- **Front**: `api.ts` types `category` as `string`: no compile error warns that the front lacks a pictogram; the test of `itemTypeIcons.ts` is the guard. `vue-tsc` also checks the test files.
- **Windows only**: run Rust from WSL through `cargo.exe`; the golden update needs `WSLENV`.
- **Never** test on the real saves; stop only the server you started (`--quit` with the same `--d2r.settings-file`).

## Gaps between code and documentation noticed (2026-12-17)

- `openapi.yaml` `Category` enum lists 14 values without `poti`, while `Category::Potion` serializes as `poti` and its description says potions are returned while `showMiscItems` is on; [`data-model.md`](../technical/data-model.md) line 16 says "poti never returned", which `RG-OBJ-01` contradicts ("lists them all like any item, potions included"). To fix with the next contract change (add `poti` to the enum and correct `data-model.md`).
- The `Shoots` / `Quiver` columns of `itemtypes.txt` are not read: the launcher / ammunition pairs are hard-coded (`bowq`/`bow`, `xboq`/`xbow`).
- The sub-type chips of `ItemsView.vue` draw their fallback pictogram with `category="char"` whatever the category.

## Checklist

- [ ] Case identified (A, B, C, D or E) from the `Equiv1` / `Equiv2` chain of the new type
- [ ] Codec tables (`itemtypes.txt`, `armor.txt`, `weapons.txt`, `misc.txt`) and `item-names.json` refreshed after reporting the differences to the user
- [ ] Every hard-coded list of step 2 reread; the changed ones have a test first
- [ ] Case B: `MISC_ITEM_TYPES` / `REAL_QUEST_ITEMS` and their tests; `RG-OBJ-01` and `CLAUDE.md`
- [ ] Case C: `Category` variant, `PRIORITY` (length and place), `code()`, `label()`, `category.*` in `en.json` and `fr.json`; every wildcard `match` on `Category` reviewed
- [ ] Case E: handled as a format change ([new-save-format.md](new-save-format.md))
- [ ] `openapi.yaml` ×2 identical (`cmp`), golden files regenerated and reviewed
- [ ] Front: `CATEGORY_PATHS`, images and `index.json`, `VARIANTS`, `SUB_TYPE_CATEGORIES` (and the hard-coded `category="char"`), badges
- [ ] Runners green: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`
- [ ] Checked on a copy of the saves against the game
- [ ] Documents updated (table above), user guide and its PDF if a screen changed
