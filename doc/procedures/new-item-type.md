# Adding a new item type or category

[← Index](../../llm.md)

Manual procedure to follow in two situations:

- a patch of Diablo II: Resurrected adds a **new item type**, that is a new row of `itemtypes.txt`, the game table of item types. Examples: a new family of weapons or armour, a new kind of miscellaneous item, a new quest item kind;
- the application should show a **new category**: a new chip in the "Type" facet of the Items tab, a new pictogram, a new export sheet rule.

**Symptoms today.**

- A save that holds an item of a new base code is unreadable until the codec tables are refreshed. The Scans tab shows "Item 'xyz' unreadable (bit …): Unknown item: 'xyz'". The error is `UnknownItem` wrapped in `UnreadableItem`. `xyz` stands for the new base code.
- Once the tables are refreshed, an item whose type reaches none of the known category roots is shown as **Misc** (`misc` chip, scroll pictogram).
- Such an item cannot be equipped.
- It is listed even if it is a consumable that should be hidden.

**Related procedures.**

| Topic | Procedure |
|---|---|
| General steps of a patch: spot the problem, work on a copy of the saves, get the new tables from their sources | [game-data-update.md](game-data-update.md) |
| A new equipment slot or storage place | [new-item-location.md](new-item-location.md) |
| A class restriction of a new class | [new-class-or-skills.md](new-class-or-skills.md) |
| A change of the bits of an item | [new-save-format.md](new-save-format.md) and [new-item-quality-or-field.md](new-item-quality-or-field.md) |

This file covers only what is specific to types and categories.

## Words used here

| Word | Meaning | Where it lives |
|---|---|---|
| **base code** | the 3–4 letter code of an item saved in the file (`cap`, `amu`, `cm3`) | `code` column of `weapons.txt` / `armor.txt` / `misc.txt` |
| **item type** | the `type` column of a base (`helm`, `swor`, `scha`…), a row of `itemtypes.txt` | `ItemBase.type_code` (`d2r-game-data`) |
| **type tree** | each type of `itemtypes.txt` has up to two parents (`Equiv1`, `Equiv2`). A type "descends from" a root when a chain of parents reaches it | `ItemTypes::descendants` ([`d2r-game-data/src/codec_sources.rs`](../../backend/crates/d2r-game-data/src/codec_sources.rs)), which lists the types under a root. `ItemTypes::descends_from` answers for one type and one root |
| **family** | the set of types descending from a root type (`weap`, `h2h`, `bowq`…), used by a rule | computed when the tables are parsed |
| **category** | the grouping the application shows. 15 values: `rune`, `gem`, `jewl`, `char`, `ring`, `amul`, `helm`, `tors`, `shld`, `glov`, `boot`, `belt`, `weap`, `poti`, `misc` | `Category` enum ([`d2r-game-data/src/codec_tables.rs`](../../backend/crates/d2r-game-data/src/codec_tables.rs)), serialized as its root type code |

### Game codes named in this file

Item types (`Code` column of `itemtypes.txt`, name from its `ItemType` column):

| Type code | Name in `itemtypes.txt` | Type code | Name in `itemtypes.txt` |
|---|---|---|---|
| `armo` | Any Armor | `misc` | Miscellaneous |
| `weap` | Weapon | `poti` | Potion |
| `mele` | Melee Weapon | `book` | Book (tomes) |
| `swor` | Sword | `scro` | Scroll |
| `h2h` | Hand to Hand (claws) | `key` | Key |
| `bow` | Bow | `tpot` | Missile Potion (throwing potions) |
| `xbow` | Crossbow | `play` | Player Body Part (ears) |
| `bowq` | Bow Quiver (arrows) | `body` | Body Part |
| `xboq` | Crossbow Quiver (bolts) | `gold` | Gold |
| `helm` | Helm | `ques` | Quest |
| `tors` | Armor (body armour) | `char` | Charm |
| `shld` | Any Shield | `scha` | Small Charm |
| `glov` | Gloves | `rune` | Rune |
| `boot` | Boots | `gem` | Gem |
| `belt` | Belt | `jewl` | Jewel |
| `ring` | Ring | `amul` | Amulet |

`talm` (Talismans) and `hybrid` are not game types. `talm` is the example of a new root in this file. `hybrid` is a type of the unit tests.

Base codes (`code` column of `armor.txt` / `misc.txt`):

| Base code | Item | Base code | Item |
|---|---|---|---|
| `cap` | Cap | `cs2` | Crafted Sunder Charm |
| `amu` | Amulet | `rin` | Ring |
| `cm1` | Small Charm | `jew` | Jewel |
| `cm2` | Large Charm | `cjw` | Colossal Jewel |
| `cm3` | Grand Charm | | |

Columns of the game tables read in this procedure:

| Table | Column | What it holds |
|---|---|---|
| `itemtypes.txt` | `Equiv1`, `Equiv2` | the two parent types |
| `itemtypes.txt` | `BodyLoc1`, `BodyLoc2` | the body locations where the type can be equipped |
| `itemtypes.txt` | `Class` | the three-letter class code of a class-only type (`ama`, `war`…) |
| `itemtypes.txt` | `Shoots` / `Quiver` | the ammunition type a launcher shoots (`bow` → `bowq`) / the launcher of an ammunition type (`bowq` → `bow`) |
| `itemtypes.txt` | `VarInvGfx` | the number of inventory pictures of the type (5 for rings, 3 for charms) |
| `itemtypes.txt` | `Throwable` | 1 for a thrown type (`tpot`, javelins) |
| `itemtypes.txt` | `UICategory` | the category the game sorts the type under in its interface (`axes`, `bows`, `throw`…). Also the key of its label in `item-names.json`, and the type of a unique weapon or armour in the collection |
| `itemtypes.txt` | `Beltable` | 1 for a type that goes in the belt (potions, scrolls) |
| `weapons.txt` / `armor.txt` / `misc.txt` | `code`, `type`, `type2` | the base code, its item type and an optional second type |
| same | `namestr` | the key of its name in the string tables |
| same | `invwidth`, `invheight` | its size in inventory cells |
| `misc.txt` | `stackable` | whether it stacks |
| `weapons.txt` / `armor.txt` / `misc.txt` | `quest` | whether it is a quest item (the number of its quest, 0 otherwise) |
| `armor.txt` | `minac`, `maxac` | the lowest and the highest defense of the base |
| `weapons.txt` / `armor.txt` | `durability` | the maximum durability of the base |
| `weapons.txt` | `minmisdam`, `maxmisdam` | the damage of the base when thrown |
| `weapons.txt` / `armor.txt` | `normcode` / `ubercode` / `ultracode` | the codes of the normal, exceptional and elite versions (they give the tier) |
| `gems.txt` | weapon / shield / armour columns | the properties a rune or gem gives in each kind of item |

### Rule today

(`business-rules.md`, "Item types")

- `Category::PRIORITY` is the ordered list of categories. The category of a base is the **first** category of this list whose root the type of the base descends from.
- Otherwise it is `misc`.
- The application reads the type tree from `itemtypes.txt`. So a new type under an existing root gets its category, families and slots **without any code change**. Examples: a new sword type under `weap`, a new helm type under `helm`.
- Code is needed only when the new type is a new root, or when a rule hard-codes a list of types or codes.

## Decide which case you are in

Open the new `itemtypes.txt` (from the sources of [game-data-update.md](game-data-update.md#sources-of-the-game-tables)). For the new type, follow `Equiv1` / `Equiv2` up to the roots.

| Case | Example | What to do |
|---|---|---|
| **A. New type under an existing category root** | a new weapon type `Equiv1 = mele` (itself under `weap`); a new body armour type under `tors` | tables only (step 1); then the hard-coded lists of step 2 if one of them should include it; images (step 7) |
| **B. New miscellaneous kind to hide** ([`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01)) | a new consumable under `misc` that should behave like potions or scrolls; a new real quest item | tables, then `MISC_ITEM_TYPES` or `REAL_QUEST_ITEMS` (step 3) |
| **C. New category** (a chip of its own in the Type facet) | a new root type `talm` "Talismans" under `misc` that users should filter on | tables; a new `Category` variant (step 4); contract (step 6); front pictogram and filters (steps 7–8) |
| **D. New family with game rules** | a new launcher / ammunition pair; a new weapon family mercenaries can hold; a new two-weapon rule | tables; the rule's hard-coded families (step 2); `business-rules.md` |
| **E. The type changes how the item is saved** | a new root that the game reads with defense / durability without descending from `armo` / `weap`, or with extra bits in normal quality | tables (step 1), but they are not enough: see [new-save-format.md](new-save-format.md). Then the flags of `save_codec.rs` (step 5) |

Most patches are case A:

1. refresh the tables;
2. check that every hard-coded list still says the right thing;
3. add images.

```mermaid
flowchart TD
    T[New type in itemtypes.txt] --> S{Changes the bits of the item?}
    S -- yes --> E[Case E: new-save-format.md, step 5]
    S -- no --> R{Under an existing category root?}
    R -- no, a new root shown on its own --> C[Case C: steps 4, 6, 7, 8]
    R -- yes --> H{Consumable or real quest item to hide?}
    H -- yes --> B[Case B: step 3]
    H -- no --> F{New game rule on a family?}
    F -- yes --> D[Case D: step 2]
    F -- no --> A[Case A: steps 1, 2, 7]
```

## Impact by layer

### Backend internal

| Crate | Changes when |
|---|---|
| `d2r-game-data` | always: the tables (`donnees/codec/105/`, and `105-expansion/` when the Expansion changes). Cases B, C and E: code |
| `d2r-save` | case E only: code |
| `d2r-core` | case A: nothing, unless a hard-coded list must include the type. Cases C and D: code |
| `d2r-app` | C (new variant: the facet order is automatic, `Sheet::of` and `materials_location` need a decision), B (hidden), D |
| `d2r-infra` | never: the format is unchanged, an old snapshot is refreshed after the next scan |
| `d2r-http` | C: the contract enum |
| `d2r-server` | never: it uses nothing of the type or category |

#### The reading: `d2r-game-data` `save_codec.rs` and `d2r-save`

| File / function | What it does with the type |
|---|---|
| [`save_codec.rs`](../../backend/crates/d2r-game-data/src/save_codec.rs) `parse_items` (`d2r-game-data`) | sets the flags of `ItemBase` from the descendants of eight roots (table below) |
| [`item.rs`](../../backend/crates/d2r-save/src/item.rs) | reads defense and durability for `armor`, durability for `weapon` |
| `item.rs` `read_normal_data` | reads a charm affix, or skips 10 or 5 bits, in normal quality |

| Flag of `ItemBase` (`save_codec.rs`) | Root type |
|---|---|
| `armor` | `armo` |
| `weapon` | `weap` |
| `gold` | `gold` |
| `stackable` | from the `stackable` column |
| `charm` | `char` |
| `body_part` | `body` |
| `player_part` | `play` |
| `scroll_or_book` | `scro`, `book` |
| `quest` | from the `quest` column |
| `quest_difficulty` | from the `questdiffcheck` column |

#### The description: `d2r-game-data` `codec_tables.rs` and `d2r-core`

| File | Function / type | What it does with the type or category |
|---|---|---|
| [`codec_tables.rs`](../../backend/crates/d2r-game-data/src/codec_tables.rs) | `Category` (enum, `PRIORITY`, `code()`) | the categories, their order and their API code |
| same | `ItemBase.category`, `charm`, `throwing_potion` | the category and the families of a base |
| same | `ItemBase.misc_item` (`MISC_ITEM_TYPES`, `REAL_QUEST_ITEMS`) | whether the base is a hidden miscellaneous item |
| same | `ItemBase.max_sockets` (column `gemsockets`) | the highest number of sockets of the base. The range of sockets of a unique or set item never goes above it |
| same | `ItemBase.defense` (columns `minac`, `maxac`) | the defense range of an armour. None for any other base |
| same | `ItemBase.durability` (column `durability`) | the maximum durability of a weapon or an armour |
| same | `ItemBase.throw_damage` (columns `minmisdam`, `maxmisdam`) | the damage of a thrown weapon. None for any other base |
| same | `ItemBase.quest_item` (column `quest` not 0) | whether the base is a quest item. The collection leaves out a unique or a set item on it (`collected_base` of `collection_catalogue.rs`) |
| same | `inv_width` / `inv_height`, `tier` | the size in cells and the tier of a base |
| same | `ItemBase.ui_category` (`UICategory` of the type) | the type of a unique weapon or armour in the collection, and the key of its label |
| `describe/reference_base.rs` | `ItemDescriber::reference_base` | the base part of a unique or set item described from the tables. It shows a damage for the category `Weapon` only. `describe/reference.rs` uses it for the whole description |
| [`placement/equipment.rs`](../../backend/crates/d2r-core/src/placement/equipment.rs) | slots (`BodyLoc1` / `BodyLoc2`), class (`Class`) | where a type can be equipped, and by which class |
| same | `weap` / `h2h` / `grim` families, quiver pairs | two-weapon rules, two-handed weapon with a grimoire, ammunition with its launcher |
| same | `MERCENARY_FAMILIES` and `mercenary_slots` | what a mercenary can hold |
| [`placement/attributes.rs`](../../backend/crates/d2r-core/src/placement/attributes.rs) | `socketed_properties` | weapon / shield / armour kind for `gems.txt` |
| same | `charm_of_the_inventory` | whether a charm in the inventory is active |
| [`statistics/damage.rs`](../../backend/crates/d2r-core/src/statistics/damage.rs) | mercenary weapon | recognised by `Category::Weapon` |
| [`scan_labels.rs`](../../backend/crates/d2r-core/src/scan_labels.rs) | `materials_location` | the tab of a materials stack |
| same | `category_label` | the text key of a category and its label |
| [`describe/described_item.rs`](../../backend/crates/d2r-core/src/describe/described_item.rs) | `category`, `category_label`, `equip_slots`, `required_class`, `inv_width`, `inv_height` | the fields of the described item |
| [`translations/en.json`, `fr.json`](../../backend/crates/d2r-core/translations/en.json) | `category.*` | the category labels |
| [`collection_catalogue.rs`](../../backend/crates/d2r-core/src/collection_catalogue.rs) | `UniqueFamily::of`, `EntryKind::Unique.item_type`, `CodecTables::items_of(Category::Rune)` | the family of a unique in the collection (weapons, armour, jewellery and charms) and its sub-group by type; the runes of the collection |

#### `d2r-app`

| File | Function / type | What it does with the type or category |
|---|---|---|
| [`scan.rs`](../../backend/crates/d2r-app/src/scan.rs) | `MiscItems::hides` | hides the hidden items |
| [`scan/item_search.rs`](../../backend/crates/d2r-app/src/scan/item_search.rs) | search | the `category` filter, the category facet order by `Category::PRIORITY`, the base-type facet `codes`, the grouping keys |
| [`scan/search_index.rs`](../../backend/crates/d2r-app/src/scan/search_index.rs) | search index | the category label is searched text |
| [`scan/stash_scan.rs`](../../backend/crates/d2r-app/src/scan/stash_scan.rs) | `runes`, `gems` | counters by category |
| [`export/sheet.rs`](../../backend/crates/d2r-app/src/export/sheet.rs) | `Sheet::of` | the export sheet of an item (table below) |
| [`scan/numbered_items.rs`](../../backend/crates/d2r-app/src/scan/numbered_items.rs) | `NumberedItem::listed` | the materials-tab location by category |
| [`favourites/`](../../backend/crates/d2r-app/src/favourites/favourite_list.rs) | `StoredFavourite.category` | the code, stored as a string |
| [`collection/collection_view.rs`](../../backend/crates/d2r-app/src/collection/collection_view.rs) | `Place::of`, `Kind`, `tiers` | the type of a unique on the wall of the collection, then its tier. The type is `ItemBase.ui_category` for a weapon or an armour. It is `ItemBase.category` for jewellery and charms, or when the `ui_category` is empty |

`Sheet::of` gives the export sheet of an item. The first row that matches wins:

| Item | Sheet |
|---|---|
| category `Potion`, or a throwing potion | none: never exported |
| runeword | `Runewords` |
| category `Charm`, any quality | `Charms` |
| category `Rune` or `Gem`, any quality | `RunesGemsMaterials` |
| category `Misc`, normal quality | `RunesGemsMaterials` |
| any other item | the sheet of its quality: `Uniques`, `Sets`, `Rares`, `Tempered`, `Crafted`, `Magic`, otherwise `Normal` |

#### `d2r-infra`, `d2r-http`, `d2r-server`

| Crate | What it does with the category |
|---|---|
| `d2r-infra` | the favourites JSON store writes `category` as a free string ([`json_favourites_store.rs`](../../backend/crates/d2r-infra/src/json_favourites_store.rs)) |
| `d2r-http` | `GET /api/items?category=` passes the string through, one category or several separated by commas ([`router.rs`](../../backend/crates/d2r-http/src/router.rs)). The contract test validates the golden files against `openapi.yaml` |
| `d2r-server` | nothing |

### Front / back interface

| Element | Today | Changes when |
|---|---|---|
| `DescribedItem.category` / `categoryLabel` (`ItemRecord.item`), `SetMember.category`, `FavouriteItem.category`, `ReferenceItem.category`, `ItemPage.categories` (facet), `ItemPage.codes` (base types of the chosen categories), query parameter `category` | `category` is the root type code, serialized by `impl Serialize for Category`. `categoryLabel` is the backend text in the **item language** | C: one more enum value in `openapi.yaml` (`Category`) and `data-model.md` |
| `DescribedItem.equipSlots`, `invWidth`, `invHeight`, `requiredClass`, `tier` | from the tables | never (values only) |
| `hiddenItems`, `hiddenCells` of `CharacterDetail` / `StashDetail` | from `ItemBase.misc_item` | B: values only |
| Golden files | `backend/testdata/golden/describe/*` and `api/*` hold the category of each item of the reference saves | when a reference item changes category, or a new category appears in a response |

### Front internal

| File | What it does with the category or the code | Changes when |
|---|---|---|
| [`frontend/src/api.ts`](../../frontend/src/api.ts) | types `category: string`: not a union, no type change needed | never |
| [`frontend/src/itemTypeIcons.ts`](../../frontend/src/itemTypeIcons.ts) | `CATEGORY_PATHS`: one SVG pictogram per category. `CODE_PATHS`: per code, the three charm sizes | C: a pictogram for the new category. A: optional per-code pictogram |
| [`frontend/src/itemIcons.ts`](../../frontend/src/itemIcons.ts) + `assets/` | real images by code (folders below) | A, C: a new image. A new type with several pictures (`VarInvGfx` of `itemtypes.txt`): `VARIANTS` |
| [`frontend/src/components/common/item-list/ItemTypeIcon.vue`](../../frontend/src/components/common/item-list/ItemTypeIcon.vue) | the icon of an item; falls back to `misc` without a category | never |
| [`frontend/src/components/items/ItemFilters.vue`](../../frontend/src/components/items/ItemFilters.vue) | category chips, from the prop `facets.categories` and the reference values. Their labels come from the backend. The base-type chips show for one category only. Their icon takes the selected category | C, if the new category should have sub-type chips |
| [`frontend/src/itemFilters.ts`](../../frontend/src/itemFilters.ts) | `SUB_TYPE_CATEGORY = 'char'`: the one category that has base-type chips. `useReferenceValues` reads every value of the filters, and the base types of this category | C, if the new category should have sub-type chips |
| [`frontend/src/charmTones.ts`](../../frontend/src/charmTones.ts) | the tone of a charm: `category !== 'char'` → no tone | only if a new charm-like category should be toned |
| [`describe/badges.rs`](../../backend/crates/d2r-core/src/describe/badges.rs) (backend) | `STAT_CODES` (`cm1`, `cm2`, `cm3`, `jew`, `cjw`, `rin`, `amu`): the bases whose statistics are shown as icons. `SKILL_TAB_CODE` (`cm3`): the base whose skill tab is shown as an icon | only if the new type should get status icons (by code) |
| [`frontend/src/components/stash/StashStacks.vue`](../../frontend/src/components/stash/StashStacks.vue) | `MATERIALS` groups the stacks of the materials tab by code into keys, organs, essences, shards, statues, `other` otherwise | a new material code (see [new-item-location.md](new-item-location.md) for a new tab) |
| `frontend/src/locales/*.ts` | the dictionaries of the interface: no category key, the labels come from the backend | never |

The image folders of `itemIcons.ts`:

| Folder / list | What it holds |
|---|---|
| `assets/items/` | runes, gems, materials |
| `assets/bases/index.json` | the bases |
| `VARIANTS` | the codes whose image depends on `graphic` (the picture number saved in the item): `cm1`, `cm2`, `cm3`, `cs2`, `rin`, `amu`, `jew` |
| `assets/uniques/` | the own image of uniques and set items |

## What happens today with an unknown value

Found by reading the code (2026-12-17).

### Reading the save (`d2r-save`)

**Base code missing** from `weapons.txt` / `armor.txt` / `misc.txt` of the codec:

- `CodecTables::item` ([`d2r-game-data/src/save_codec.rs`](../../backend/crates/d2r-game-data/src/save_codec.rs)) finds nothing.
- `base_of` ([`d2r-save/src/codec_tables.rs`](../../backend/crates/d2r-save/src/codec_tables.rs)) then returns `ReadError::UnknownItem`.
- The item list that holds it fails, with the lists after it. For a shared stash, only that tab's list fails.
- The file shows in the Scans tab with "Item '{code}' unreadable (bit …): Unknown item: '{code}'" (`error.read.unreadableItem` wrapping `error.read.unknownItem`).

**Known code whose type is missing** from `itemtypes.txt`, or descends from none of the eight roots:

- Every flag is false. The reading expects no defense, no durability and no charm affix, and skips nothing in normal quality.
- This is correct only if the game saves the item the same way. Otherwise it is case E: the reading gets misaligned, then hits `UnknownStat` or garbage a little further.

### Domain (`d2r-game-data`, `d2r-core`)

| Where | Unknown value | What happens |
|---|---|---|
| category | type outside every category root, or type missing from `itemtypes.txt` | `Category::Misc` (`map_or(Category::Misc, …)`, [`d2r-game-data/src/codec_tables.rs`](../../backend/crates/d2r-game-data/src/codec_tables.rs), `parse_items`). Tested by `takes_the_first_category_containing_the_type` (`"zzz"`, `""`) |
| hidden items | new consumable type outside the `MISC_ITEM_TYPES` roots, new quest code outside `REAL_QUEST_ITEMS` | `misc_item = false`: the item is **listed**, searched and counted like any item |
| equipment | type without a row, or without `BodyLoc1` / `BodyLoc2` | `EquipmentTypes::slots` returns no slot ([`placement/equipment.rs`](../../backend/crates/d2r-core/src/placement/equipment.rs)). `equip_slots` is `[]`. A move to a doll is refused with `NotEquippable` |
| equipment | type whose `Class` is not in `CLASS_CODES` (the class codes) | no class restriction (`class_id`) |
| sockets | category other than `Weapon` / `Shield` | runes and gems give their **armour** properties (`_ => Socketed::InArmor`, [`placement/attributes.rs`](../../backend/crates/d2r-core/src/placement/attributes.rs), `socketed_properties`) |
| collection | a new base whose `quest` is not 0 | the catalogue of the collection leaves out a unique or a set item on it (`ItemBase.quest_item`, `collected_base` of [`collection_catalogue.rs`](../../backend/crates/d2r-core/src/collection_catalogue.rs)). The counts of the catalogue tests change |
| collection | category other than the armour (helm, body armour, shield, gloves, boots, belt) and jewellery (ring, amulet, jewel, charm) ones | a unique on such a base is in the weapons family (`_ => UniqueFamily::Weapons`, [`collection_catalogue.rs`](../../backend/crates/d2r-core/src/collection_catalogue.rs), `UniqueFamily::of`) |
| materials tab | category other than `Rune` / `Gem` | the stack goes to the "Materials" tab (`_ => Location::StashMaterials`, [`scan_labels.rs`](../../backend/crates/d2r-core/src/scan_labels.rs), `materials_location`) |
| description | base code unknown to the description tables | `describe_item` panics (`expect("base of a read item")`, [`describe/described_item.rs`](../../backend/crates/d2r-core/src/describe/described_item.rs)). This cannot happen in Reign of the Warlock: the reading and the description use the same `SOURCES_105` of `d2r-game-data`. In the Expansion, the scan ignores such an item before its description (`scan::is_ignored` of `d2r-app`) |

### Use cases (`d2r-app`)

| Where | Unknown value | What happens |
|---|---|---|
| export | category `Misc` | normal quality → sheet "Runes, gems and materials"; other qualities → the sheet of the quality (`Sheet::of`, [`export/sheet.rs`](../../backend/crates/d2r-app/src/export/sheet.rs)) |
| collection | a weapon or armour type without `UICategory`, or whose `UICategory` has no string | its uniques go to a type group of the collection (table below). The test `every_weapon_and_armour_of_the_game_has_a_ui_category_the_strings_name` of `d2r-game-data` `codec_tables.rs` fails first. Decide the type with the user |
| search | `category=` value that is no category | the value keeps no item (`keeps(&categories, item.category.code())`, [`scan/item_search.rs`](../../backend/crates/d2r-app/src/scan/item_search.rs), `search`, called by `search_items`). Given alone, it answers an empty page, without error. In a list, the other values still keep their items |
| facet order | category key not in `Category::PRIORITY` | it comes last (`ordered`, `unwrap_or(usize::MAX)`). This cannot happen with the enum |

The type group of a unique in the collection, for a weapon or armour type:

| Type | Type group of its uniques |
|---|---|
| without `UICategory` | the group of the category of their base (`weap`, `helm`, `shld`…), labelled as the category facet (`Place::of` of [`collection/collection_view.rs`](../../backend/crates/d2r-app/src/collection/collection_view.rs)) |
| with a `UICategory` the strings lack | a group whose key and label are that `UICategory` (`Kind::key_and_label`) |

### Contract, front end, favourites

| Where | Unknown value | What happens |
|---|---|---|
| Contract | a category value outside the `Category` enum of `openapi.yaml` | nothing at run time. `contract_golden.rs` fails if a golden response holds it |
| Front icon | category without an entry in `CATEGORY_PATHS` | the `misc` scroll pictogram (`CATEGORY_PATHS[category] ?? CATEGORY_PATHS.misc`, [`itemTypeIcons.ts`](../../frontend/src/itemTypeIcons.ts)). Tested by "takes the scroll of the miscellaneous items for an unknown category" in `itemTypeIcons.test.ts` |
| Front icon | code without image | `itemImage` returns `undefined` ([`itemIcons.ts`](../../frontend/src/itemIcons.ts)), then the code pictogram, then the category pictogram |
| Front Type facet | new category | a chip with the backend label and count, no sub-type chips (`SUB_TYPE_CATEGORY`) |
| Favourites | stored `category` of an old snapshot | any string is accepted. The icon falls back to `misc` if unknown. The snapshot is refreshed after the next scan that finds the item |

## Procedure

Work rules:

- strict TDD (see [testing.md](../development/testing.md)). For each step that changes code: the test first (red), then the code (green), then refactor. See [Running the tests](game-data-update.md#running-the-tests);
- 100% line and branch coverage;
- work on a feature branch `feature/<short-name>` created from `main`.

### 1. Refresh the type and base tables (all cases)

Files to replace:

| File | What it holds |
|---|---|
| `backend/crates/d2r-game-data/donnees/codec/105/itemtypes.txt` | the item types and their tree |
| `armor.txt`, `weapons.txt`, `misc.txt` (same folder) | the bases |
| the same four files of `backend/crates/d2r-game-data/donnees/codec/105-expansion/` | the types and the bases of the Expansion, when the patch changes the Expansion too |
| `backend/crates/d2r-game-data/donnees/strings/item-names.json` | the strings of the new bases (`Key` = `namestr` of the base, `enUS`, `frFR`) |

- The `.txt` files are tab-separated. Keep the same columns and the same line endings. These files are `-text` (see `backend/.gitattributes`).
- Each folder has its uses:

  | Folder | Used by |
  |---|---|
  | `105/` | the reading of the saves of both kinds of game, the description of Reign of the Warlock, the body slots and the class of an item type for both kinds |
  | `105-expansion/` | the description of the Expansion |

- The source of each folder is in [Tables of each kind of game](game-data-update.md#tables-of-each-kind-of-game).

Steps:

1. Compare with the embedded tables first and report the differences to the user ([game-data-update.md](game-data-update.md#comparing-a-new-table-with-the-embedded-one)).
2. Replace the files.
3. For the new type, write down (columns explained in [Game codes named in this file](#game-codes-named-in-this-file)):
   - its roots (`Equiv1` / `Equiv2` chain);
   - `BodyLoc1` / `BodyLoc2`, `Class`;
   - `Shoots` / `Quiver`, `VarInvGfx`, `Throwable`, `Beltable`, `UICategory` (for a weapon or armour type, with its label in `item-names.json`).
4. For each new base, write down:
   - for every base: `code`, `type`, `type2`, `namestr`, `invwidth`, `invheight`, `stackable`, `quest`, `normcode` / `ubercode` / `ultracode`;
   - for an armour, also `minac`, `maxac`;
   - for a weapon, also `minmisdam`, `maxmisdam`;
   - for an armour or a weapon, also `durability`.

Tests to write or update:

| Crate | Test | What to add |
|---|---|---|
| `d2r-game-data` | [`save_codec.rs`](../../backend/crates/d2r-game-data/src/save_codec.rs) `reads_the_item_bases_of_the_game_tables` | one new base code and its flags (`armor`, `weapon`, `charm`…). This proves that the new type reaches its root |
| `d2r-game-data` | [`codec_tables.rs`](../../backend/crates/d2r-game-data/src/codec_tables.rs) `reads_the_items_of_the_game_tables` | the `ItemBase` of one new base: category, `type_code`, size, tier, `misc_item` |
| `d2r-game-data` | same file, `every_armour_of_the_game_has_a_defense_range_and_no_other_base_has_one` | the new number of armours. A new category of armour goes in `is_armour`, a function of the tests |
| `d2r-game-data` | same file, `the_weapons_and_the_armours_alone_have_a_durability_0_for_phase_blade` | a new weapon with a durability of 0 |
| `d2r-game-data` | same file, `the_javelins_and_the_throwing_knives_and_axes_are_the_bases_with_a_throw_damage` | a new thrown weapon type |
| `d2r-save` | `d2r-save/tests/reference_saves.rs` | reads a reference save holding the new item, if the user provides one. It is a copy of a real save, added to `backend/testdata/saves/` only with the user's approval; the golden files then cover it (step 6) |

### 2. Check every hard-coded family (cases A and D)

These lists are **not** derived from the tables. Reread each one against the new type and decide. Decide with the user when it is a game rule nobody documented.

| List | File | Meaning | Add the new type when |
|---|---|---|---|
| roots of the codec flags `["armo", "weap", "gold", "char", "body", "play", "scro", "book"]` | `d2r-game-data/src/save_codec.rs` `parse_items` | which bits follow in the save | never for a table update (case E) |
| `Category::PRIORITY` and `Category::code()` | `d2r-game-data/src/codec_tables.rs` | categories | case C |
| `MISC_ITEM_TYPES` (`poti`, `book`, `scro`, `key`, `bowq`, `xboq`, `tpot`, `play`) | `d2r-game-data/src/codec_tables.rs` | hidden items ([`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01)) | case B, a new root of consumables |
| `REAL_QUEST_ITEMS` (14 codes, table below) | same file | quest items that are hidden | case B, a new quest item that is a real quest item (others of type `ques` stay listed) |
| `["char", "tpot"]` | `d2r-game-data/src/codec_tables.rs` `parse_items` | `charm`, `throwing_potion` (never exported) | a new throwing consumable outside `tpot` |
| `family("weap")`, `family("h2h")` | `d2r-core/src/placement/equipment.rs` `EquipmentTypes::of` | two weapons (barbarian), two claws (assassin) | a new claw-like family |
| quiver pairs `(bowq, bow)`, `(xboq, xbow)` | same, `quivers` | ammunition only with its launcher | a new launcher / ammunition pair |
| `MERCENARY_FAMILIES` and `mercenary_slots` | same | what each mercenary holds | a new type a mercenary can hold |
| `family("grim")` | same, `grimoires` | what a Warlock holds next to a two-handed weapon | a new type a Warlock holds that way and that does not descend from `grim` |
| `BARBARIAN`, `ASSASSIN`, `WARLOCK` | same | class rules of the hands | a new class: [new-class-or-skills.md](new-class-or-skills.md) |
| families of the collection: armour and jewellery categories, the rest weapons | `d2r-core/src/collection_catalogue.rs` `UniqueFamily::of` | where a unique goes on the collection wall | a new category of armour or jewellery that can be unique |
| `Socketed::InWeapon` / `InShield` / `InArmor` | `d2r-core/src/placement/attributes.rs` `socketed_properties` | which column of `gems.txt` | a new category that the game treats as a weapon or shield (`gems.txt` only knows the three kinds) |
| `materials_location` | `d2r-core/src/scan_labels.rs` | tab of a materials stack | a new stack category with its own tab ([new-item-location.md](new-item-location.md)) |
| `Sheet::of` | `d2r-app/src/export/sheet.rs` | export sheet | a new category that should not follow "normal misc = materials" |
| `stash_scan` counters `runes`, `gems` | `d2r-app/src/scan/stash_scan.rs` | the summary of a shared stash | a new counted kind. It is a DTO field: see [new-item-quality-or-field.md](new-item-quality-or-field.md) |

The quiver pairs are hard-coded in `EquipmentTypes::of`. The code does not read the `Shoots` / `Quiver` columns of `itemtypes.txt`.

The 14 codes of `REAL_QUEST_ITEMS` (base codes of `misc.txt`, all of type `ques`):

| Code | Item | Code | Item |
|---|---|---|---|
| `bks` | Scroll of Inifuss | `tr1` | Horadric Scroll |
| `bkd` | Key to the Cairn Stones | `mss` | Mephisto's Soulstone |
| `xyz` | Potion of Life | `ass` | Book of Skill |
| `j34` | A Jade Figurine | `qey` | Khalim's Eye |
| `g34` | The Golden Bird | `qhr` | Khalim's Heart |
| `bbb` | Lam Esen's Tome | `qbr` | Khalim's Brain |
| `ice` | Malah's Potion | `tr2` | Scroll of Resistance |

**Tests.** Each list has a unit test next to it. These tests build small inline tables: `items(types, weapons, armor, misc)` in the `d2r-game-data` `codec_tables.rs` tests, the `character(…)` helpers in the `equipment.rs` tests. Extend the test of the list you change:

| Test | File | What to add |
|---|---|---|
| `a_misc_item_has_a_type_descending_from_a_hidden_root_type` | `d2r-game-data` `codec_tables.rs` | the new root in `hidden`, its descendant in the inline tree |
| `the_misc_items_of_the_game_tables` | same | a real code of the new tables |
| the quiver tests | `equipment.rs` | a case following the `check(&armed, quiver, Slot::LeftHand)` pattern |
| `potions_and_throwing_potions_are_never_exported` | `sheet.rs` | the new throwing or potion kind |

### 3. A new hidden kind (case B)

1. **Test first**, in `d2r-game-data/src/codec_tables.rs`:
   - in `a_misc_item_has_a_type_descending_from_a_hidden_root_type`, add the new root and one descendant to the inline `types` and to `hidden`;
   - in `the_misc_items_of_the_game_tables`, add one real code;
   - for a quest item, `only_the_real_quest_items_are_misc_items`: move the code from `others` to `real`.
2. **Code**:
   - add the root to `MISC_ITEM_TYPES` (bump the array length `[&str; 8]`), or the code to `REAL_QUEST_ITEMS` (`[&str; 14]`);
   - update their doc comments and the doc comment of `ItemBase.misc_item`.
3. **No other code.**
   - `MiscItems::hides` ([`d2r-app/src/scan.rs`](../../backend/crates/d2r-app/src/scan.rs)) reads `misc_item`.
   - The hidden items go to `hiddenItems` / `hiddenCells`.
   - The move refuses them to a shared stash or the buffer ([`HIDDEN_ITEM_TO_SHARED_STASH`](../technical/api.md#hidden-item-to-shared-stash), [`HIDDEN_ITEM_NOT_BUFFERABLE`](../technical/api.md#hidden-item-not-bufferable)).
4. The `d2r-app/src/scan.rs` test `the_misc_items_are_hidden_only_while_the_setting_hides_them` lists codes: add the new one.
5. Documents:
   - [`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01) of `functional-specification.md` (the list of kinds);
   - `CLAUDE.md` "Hidden items" (the list);
   - `business-rules.md`.

### 4. A new category (case C)

Example: a new root `talm` (Talismans). Everything happens in [`backend/crates/d2r-game-data/src/codec_tables.rs`](../../backend/crates/d2r-game-data/src/codec_tables.rs) unless named otherwise.

1. **Tests first**, in the same file unless named otherwise:
   - `a_category_is_written_as_its_key_of_the_game`: the expected JSON list gets `"talm"` at its place in `PRIORITY`;
   - `takes_the_first_category_containing_the_type`: add to the inline `types` the root with its parent (e.g. `talm\tmisc\t\n`) and a descendant. Add the case `("<descendant>", Category::Talisman)`. If the new type also descends from another category root, add a case that proves which one wins;
   - `labels_of_the_categories_in_french_and_in_english`, in [`scan_labels.rs`](../../backend/crates/d2r-core/src/scan_labels.rs): the French and English labels at the place of the category in `PRIORITY`. The tests of the translations check that every key exists in both languages.
2. **Enum**: add the variant to `Category`, with its doc comment (`/// \`talm\`.`).
3. **Priority**: insert it in `Category::PRIORITY` and bump the length (`[Category; 15]` → `16`).
   - The position is a decision.
   - It is the detection order: the first root that contains the type wins. `Misc` must stay last, as it contains almost everything.
   - It is also the order of the chips in the Type facet (`Facets::sorted` in `item_search.rs`).
   - Put it before any category whose root it also descends from.
4. **`code()`**: `Category::Talisman => "talm",`. This is the root type code of `itemtypes.txt`. It is also the API value.
5. **`category_label`**, in [`scan_labels.rs`](../../backend/crates/d2r-core/src/scan_labels.rs): `Category::Talisman => "category.talisman",`.
   - Add the key to **both** [`translations/en.json`](../../backend/crates/d2r-core/translations/en.json) and `fr.json`, in alphabetical place (`"category.talisman": "Talismans"` / `"Talismans"`).
   - The tests of `d2r_core::translations` check the same keys in both files, sorted, each used as a literal.
6. **Other `match` on `Category`.** The `match` of `code()` and `category_label` name every variant and have no wildcard. Until steps 4 and 5 are done, the build fails on them with a "non-exhaustive patterns" error that names the missing variant. Every other `match` has a wildcard, so the compiler says nothing about it. For each one, decide whether the wildcard is right. If it is not, add an arm with its test:

   | `match` | File | Its test |
   |---|---|---|
   | `Sheet::of` | `d2r-app/src/export/sheet.rs` | `sheet.rs` tests |
   | `UniqueFamily::of` | `d2r-core/src/collection_catalogue.rs` | `a_unique_is_in_the_family_of_its_base` of `collection_catalogue/tests.rs` |
   | `materials_location` | `d2r-core/src/scan_labels.rs` | the `materials_location` test of `scan_labels.rs` |
   | `socketed_properties` | `d2r-core/src/placement/attributes.rs` | the socketed tests of `attributes.rs` |

7. Nothing to do in `item_search.rs`: the facet order comes from `PRIORITY`. Add a case to its tests if the order matters to the user. The `search_items` tests build items with `kind(…, Category::…, …)`.
8. Favourites: nothing, the code is stored as a string.

### 5. A type that changes the bits (case E)

The game may read the new root with its own bits: defense, durability, an extra field in normal quality. Then the code that reads a save must learn these bits:

1. add a flag to `ItemBase` in `d2r-game-data/src/save_codec.rs`, and its root to the list of `parse_items`;
2. read the flag in `read_complete` / `read_normal_data` of `d2r-save` [`item.rs`](../../backend/crates/d2r-save/src/item.rs);
3. write a test on a save that holds such an item. `skips_the_bits_specific_to_body_parts_scrolls_and_books` is the model.

This is a format change:

- follow [new-save-format.md](new-save-format.md) for the version handling;
- read bit widths always through `read_bits_u8::<N>` / `read_bits_u16::<N>` (`clippy::cast_possible_truncation` forbids a truncating `as`).

### 6. Contract and golden files

Only when a response changes: case C, or a reference item changes category, size, slots…

1. **Contract.** Change both copies, identically: `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml`.
   - Schema `Category`: add the code to `enum`, keeping the order of `PRIORITY`.
   - Check that they are identical:
     ```bash
     cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml
     ```
2. **Regenerate the golden files**: [Golden files](game-data-update.md#golden-files).
   - In the diff, only the items of the new type may change: `category`, `categoryLabel`, `equipSlots`, the `categories` facets of `api/*/items-*.json`.
   - An unexpected difference is a bug.
3. **A new reference save** (with the user's approval) adds `parse/` and `describe/en|fr/` files, and possibly API exchanges (`API_REQUESTS` of `d2r-replay`, the list of the replayed requests).

### 7. Front end: icon and image

1. **Pictogram** of a new category (case C), in [`frontend/src/itemTypeIcons.ts`](../../frontend/src/itemTypeIcons.ts):
   - one entry in `CATEGORY_PATHS`: key = the category code, value = SVG paths in a `0 0 24 24` viewBox, stroke only;
   - the other entries are the model. Write the comments you add in English;
   - test first in `itemTypeIcons.test.ts`: extend "draws the pictogram of the category of an item without an image" with the new category. It expects `kind: 'svg'` and the new paths, not those of `misc`.
2. **Per-code pictogram** (optional, e.g. sizes of a family, like the charms): `CODE_PATHS`.
3. **Real image** of a new base:
   - a PNG in `frontend/src/assets/bases/` and its line in `assets/bases/index.json` (`"<code>": "<file name without .png>"`);
   - source and rules in `assets/bases/README.md`;
   - a material image goes to `assets/items/<code>.png`;
   - test: `itemIcons.test.ts` / `itemTypeIcons.test.ts` ("takes the real image when the project has one").
4. **Image variants**, when `VarInvGfx` > 0 in `itemtypes.txt` (the save then carries a `graphic` number):
   - add the code to `VARIANTS` of [`itemIcons.ts`](../../frontend/src/itemIcons.ts), with its images in the order of the game (checked on game screenshots);
   - files in `assets/charms/` or `assets/jewelry/`: the glob only reads these two folders;
   - test: "takes the variant and the unique of the item into account".

### 8. Front end: filters and badges

1. **Sub-type chips** (case C, when users must tell the bases of the category apart, like charm sizes):
   - `SUB_TYPE_CATEGORY` of [`itemFilters.ts`](../../frontend/src/itemFilters.ts) holds the one category with sub-types. Turn it into a list of category codes.
   - `useReferenceValues`, in the same file, reads the base types with one search inside this category. Make it run one search per category. Keep the base types of each category apart.
   - `values` of [`ItemFilters.vue`](../../frontend/src/components/items/ItemFilters.vue) compares the chosen category with `SUB_TYPE_CATEGORY`. Make it accept the new category. Make it take the base types of the chosen category. `sizesToCome`, in the same function, also tests `SUB_TYPE_CATEGORY`: it waits for the base types of the next answer. Make it test the chosen category too.
   - The chip icons need no change: they take the selected category.
   - The backend needs no change: it already returns `codes` for any categories asked.
   - Extend the tests of `components/items/ItemFilters.test.ts`: values at 0, sizes of the charms.
   - Extend the tests of `components/items/ItemsView.test.ts`, around the `.sub-types` tests. The chips appear for the category, not for another. The click sets `code`.
2. **Status icons**: the backend chooses them by code, with `STAT_CODES` of [`describe/badges.rs`](../../backend/crates/d2r-core/src/describe/badges.rs) and its tests. Nothing to do on the front end, unless a new statistic needs a drawing (`STAT_BADGES` of `itemBadges.ts`).
3. **Charm tone**: [`charmTones.ts`](../../frontend/src/charmTones.ts), only if the new category is a kind of charm.
4. **Materials tab** grouping: `MATERIALS` of `StashStacks.vue`, with its i18n labels. `locales/en.ts` defines the key, every `locales/<code>.ts` gets it, `i18n.test.ts` checks parity.
5. **i18n**: nothing for the category itself, as the label comes from the backend in the item language. Any new front text goes into every `locales/<code>.ts`.

### 9. Checks

1. The tests: [Running the tests](game-data-update.md#running-the-tests).
2. The application on a **copy** of the saves, with a save of the new version holding the new item: [Running on a copy of the saves](game-data-update.md#running-on-a-copy-of-the-saves).
3. Compare with the game:
   - the item is read (no line in the Scans tab);
   - its name and size in the grid;
   - its chip in the Type facet (`category` chip, count);
   - its icon;
   - the doll slots where it can be dropped (`equipSlots`);
   - its class restriction;
   - whether it is hidden when "Show miscellaneous items" is off;
   - the sheet it goes to in the export;
   - its properties with a rune in it (weapon / shield / armour column of `gems.txt`).

## Documents to update

| Document | What to write |
|---|---|
| [`business-rules.md`](../functional/business-rules.md) | "Item types": the list of categories (in `PRIORITY` order) and of the families with their roots. "Hands" / "Equipment slots" for a new family rule. The source of each rule (table and column, or "deduced from the game") |
| [`functional-specification.md`](../functional/functional-specification.md) | [`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01) for a new hidden kind. [`EF-RECH-03`](../functional/functional-specification.md#ef-rech-03) for new sub-filters. `RG-EXP-*` if the export sheets change. [`EF-OBJ-03`](../functional/functional-specification.md#ef-obj-03) for images |
| [`data-model.md`](../technical/data-model.md) | the comment listing the `category` values |
| `openapi.yaml` (×2) | `Category` enum (step 6) |
| [`api.md`](../technical/api.md) | only if the meaning of `category` / `code` of `/items` changes |
| [`frontend.md`](../technical/frontend.md) | Items tab (`SUB_TYPE_CATEGORY`), icons |
| [`ui-design.md`](../technical/ui-design.md) | a new pictogram, sub-type chips, item images |
| [`architecture.md`](../technical/architecture.md) | only if a module is added (a new flag or family module) |
| [`user-guide.md`](../functional/user-guide.md) | the Items tab facets if a category or sub-filter is visible. Screenshots retaken and PDF regenerated (`npm run user-guide:pdf`) when a screen changes |
| [`CLAUDE.md`](../../CLAUDE.md) | "Hidden items" list (case B), "Icons" |
| `README.md` | game version, only with the patch ([game-data-update.md](game-data-update.md)) |
| [`testing.md`](../development/testing.md) | "Current state" once the tests are validated |
| `assets/bases/README.md`, `assets/uniques/README.md` | the source of each new image |

## Pitfalls

- **Two languages.**
  - `categoryLabel` is written in the **item language** (`itemLanguage`, `Languages.items`), not the interface language.
  - The Type facet labels therefore follow the item language.
  - The category key (`category`) never changes with the language.
- **Priority order.**
  - A type with two parents in two categories takes the first one of `PRIORITY` (`hybrid` → `Helm` in the tests).
  - `type2` of a base is ignored (`the_second_type_does_not_change_the_category`).
  - Adding a category before another one can move existing items: review the golden diff.
- **Hidden items** stay in the grids, even those of a new hidden kind. Their cells are occupied (`hiddenCells`). Potions and throwing potions are never exported, whatever the setting.
- **Item positions**: the size of a new base comes from `invwidth` × `invheight`. A base unknown to the tables of the kind of the save takes its size in the tables of Reign of the Warlock. A size of 0 or a base unknown to both takes one cell and cannot be moved ([`UNKNOWN_SIZE`](../technical/api.md#unknown-size)).
- **Contract enum.**
  - The `Category` enum of `openapi.yaml` must list every `Category` code (`poti` included).
  - Only `contract_golden.rs` fails on a response with a value outside the enum. So no test checks a category that no reference save holds.
- **One `ItemTypes` tree.**
  - `ItemTypes` of `codec_sources.rs` (`d2r-game-data`) is the only tree of the types (`Code`, `Equiv1`, `Equiv2`). It is private to its crate.
  - `EquipmentTypes::of` of `placement/equipment.rs` (`d2r-core`) reaches it through `CodecTables::type_family`.
  - `codec_tables.rs` (`d2r-game-data`) also reads other columns of `itemtypes.txt`: `UICategory` in `parse_items`, `BodyLoc1`, `BodyLoc2` and `Class` in `parse_type_rows`. `CodecTables::item_type` gives the last three.
  - Do not copy the tables into `d2r-core`.
- **Lints.**
  - `unreachable_pub`: a new helper not used outside its crate is `pub(crate)`.
  - `clippy::cast_possible_truncation`: no truncating `as`.
  - Arrays sized by hand (`[Category; 15]`, `[&str; 8]`, `[&str; 14]`): the compiler reports a wrong length.
- **Translations**: a `category.*` key goes in `en.json` and `fr.json`. The keys are sorted, have the same parameters in both files and are used as literals in `crates/*/src`. The tests of `d2r_core::translations` check this.
- **Golden key order**: no new key here. A new field added with a category would go in its alphabetical place.
- **Front.**
  - `api.ts` types `category` as `string`: no compile error warns that the front lacks a pictogram. The test of `itemTypeIcons.ts` is the guard.
  - `vue-tsc` also checks the test files.
- **Windows only**: run Rust from WSL through `cargo.exe`. The golden update needs `WSLENV`.
- **Never** test on the real saves. Stop only the server you started (`--quit` with the same `--d2r.settings-file`).

## Checklist

- [ ] Case identified (A, B, C, D or E) from the `Equiv1` / `Equiv2` chain of the new type
- [ ] Codec tables (`itemtypes.txt`, `armor.txt`, `weapons.txt`, `misc.txt`) and `item-names.json` refreshed after reporting the differences to the user
- [ ] Every hard-coded list of step 2 reread; the changed ones have a test first
- [ ] Case B: `MISC_ITEM_TYPES` / `REAL_QUEST_ITEMS` and their tests; [`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01) and `CLAUDE.md`
- [ ] Case C: `Category` variant, `PRIORITY` (length and place), `code()`, `category_label`, `category.*` in `en.json` and `fr.json`; every wildcard `match` on `Category` reviewed
- [ ] Case E: handled as a format change ([new-save-format.md](new-save-format.md))
- [ ] `openapi.yaml` ×2 identical (`cmp`), golden files regenerated and reviewed
- [ ] Front: `CATEGORY_PATHS`, images and `index.json`, `VARIANTS`, `SUB_TYPE_CATEGORY`, the `'char'` test of `charmTones.ts`, badges
- [ ] Checks green: `cargo xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`
- [ ] Checked on a copy of the saves against the game
- [ ] Documents updated (table above), user guide and its PDF if a screen changed
