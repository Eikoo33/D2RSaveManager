# Updating the game data after a D2R patch

[← Index](../../llm.md)

Manual procedure, kept in `doc/procedures/` like every manual procedure. It is written so that a developer who does not know the code can follow it.

**When to follow it**: after a patch or an expansion of Diablo II: Resurrected, when one of these appears:

- the saves of the new version show read errors:
  - "Unknown item: 'xyz'" (a base code the application does not know);
  - "Unknown stat: 512" (a stat identifier it does not know);
  - a missing section;
  - inside an item, these errors come wrapped as "Item 'xyz' unreadable (bit …): …";
- items are named by their base instead of their own name;
- a property is missing, or shown as a raw key (`ModStr9z`, a string key of the game that has no text in the embedded strings);
- or simply to keep the embedded tables up to date.

**What this file holds**: it is the entry point of every game change.

- It says which layer each kind of change touches.
- It gives the general steps: spot the problem, work on a copy, get the tables, compare, replace, check.
- It details the two cases that need only data or little code: **content in existing categories** (Case 1) and **a new base or a new stat of a known kind** (Case 2).
- The other cases have their own procedure, linked from the table below.
- Its sections [Golden files](#golden-files) and [Checks](#checks) are the steps common to every procedure of this folder.

## Impact of a game change by layer

What the game adds, what it breaks today, and what each layer needs. The three layers:

| Layer | What it covers |
|---|---|
| Backend internal | the Rust inside `backend/`, crate by crate |
| Front / back interface | what crosses the REST API: the DTOs, the API contract and the golden files |
| Front internal | `frontend/src/`: types of `api.ts`, components, lists, CSS, i18n of `locales/`, assets |

The parts of the front / back interface:

| Part | What it is | Where |
|---|---|---|
| DTOs | the objects the API returns | `d2r-app`, in the files listed below |
| API contract | the description of the API | `doc/technical/openapi.yaml` and its copy `backend/testdata/openapi.yaml` |
| Golden files | the expected outputs of the reference saves | `backend/testdata/golden/` |

The files of `d2r-app` that hold the DTOs:

- the files `<topic>_dto.rs` of each domain;
- `move_answer.rs` and `buffer_view.rs` of `item_move/`;
- `favourites_view.rs` of `favourites/`.

The nine kinds of game change:

| # | The game adds | Procedure |
|---|---|---|
| 1 | **Content in existing categories** | This file, [Case 1](#case-1-content-in-existing-categories) |
| 2 | **New base or new stat of a known kind** | This file, [Case 2](#case-2-new-base-or-new-stat-of-a-known-kind) |
| 3 | **New item type or category** | [new-item-type.md](new-item-type.md) |
| 4 | **New item quality, or a new per-item field** of the save | [new-item-quality-or-field.md](new-item-quality-or-field.md) |
| 5 | **New location** | [new-item-location.md](new-item-location.md) |
| 6 | **New class or new skills / skill trees** | [new-class-or-skills.md](new-class-or-skills.md) |
| 7 | **New save format version** (layout change of `.d2s` / `.d2i`) | [new-save-format.md](new-save-format.md) |
| 8 | **New language** (interface or game) | [new-language.md](new-language.md) |
| 9 | **New kind of game** (characters kept apart from the others, like Reign of the Warlock) | [new-game-mode.md](new-game-mode.md) |

### 1. Content in existing categories

What it is: a unique, a set item, a set, a runeword, a magic / rare affix, changed values (requirements, set bonuses, gem bonuses, mercenaries), changed strings.

- **Backend internal**: data only.
  - The tables of `backend/crates/d2r-game-data/donnees/excel/` and `strings/`. `excel/` has one folder per kind of game ([Tables of each kind of game](#tables-of-each-kind-of-game)).
  - The tests that pin game values (`*_of_the_game` tests) are extended.
  - A new unique, set item or runeword: decide with the user whether it only exists in Reign of the Warlock. Also decide whether, in Reign of the Warlock, it replaces a row that then only exists in the Expansion ([collection-kind-only-lists.md](collection-kind-only-lists.md)).
- **Front / back interface**: no DTO change.
  - Golden files change only where the reference saves or the tables show the new data: `describe/`, `describe/stats/`, `api/*/set-*.json`, `api/*/items-*.json`.
- **Front internal**: optional.
  - Own image of a new unique / set item: `assets/uniques/`, `assets/charms/`, `assets/jewelry/` and their `index.json`.
  - No change of `itemBadges.ts` (the drawings of the status icons) for a changed property text.

### 2. New base or new stat of a known kind

What it is:

- a weapon, armour, misc item, rune, gem or material whose type descends from a known type;
- a stat read and described like the existing ones;
- a stat whose display function (`descfunc` of `itemstatcost.txt`) is new.

- **Backend internal**:
  - the codec tables `backend/crates/d2r-game-data/donnees/codec/105/` (data);
  - for a new `descfunc`: an arm in `d2r-core` `describe/stat.rs` (the text of one stat);
  - for a `descfunc` whose text does not show the saved number: `shown_value` of `describe/stat.rs`, which the advanced statistics use too. Today it converts the functions 5 and 10, percentages saved in 128ths;
  - for a `descfunc` whose text shows the opposite sign of the saved number: `shown_sign` of `describe/stat.rs`, for the advanced statistics. A string that writes the minus itself (`-%d`) needs nothing;
  - for a stat saved with followers: `d2r-save` `item.rs` `paired_stats` (the stats saved right after another one, without identifier), and `d2r-core` `describe/stats.rs` to pair them on one line;
  - a new real quest item: in `REAL_QUEST_ITEMS` (the quest items hidden like misc items).
- **Front / back interface**: no DTO change.
  - The `describe/stats/<lang>.json` golden files (every stat 0 to 519) change.
  - Their cases may need adding by hand.
- **Front internal**:
  - base image in `assets/bases/` + `index.json` (or `assets/items/` for a rune, gem, material);
  - a new material: `MATERIALS` of `components/stash/StashStacks.vue` (the sub-groups of the Materials tab) and its `stash.sub.*` i18n key.

### 3. New item type or category

What it is: a new family of weapons, armour or misc items.

- **Backend internal**:
  - `d2r-game-data` `codec_tables.rs`: `Category` (category of an item, from its type) and `Category::PRIORITY` (the categories in detection priority order);
  - equipment slots, hands and class rules of `placement` (where an item can go);
  - `MISC_ITEM_TYPES` (the types of the hidden misc items);
  - if the type changes the bits read: the families of `ItemBase` (`d2r-game-data` `save_codec.rs`) and their reading (`d2r-save` `item.rs`).
- **Front / back interface**:
  - `category` values of `ItemRecord` / `DescribedItem` (enum in `openapi.yaml`);
  - category filter of `/api/items`;
  - golden files.
- **Front internal**:
  - category pictogram (`CATEGORY_PATHS` of `itemTypeIcons.ts`);
  - filter lists;
  - i18n of the category.

### 4. New item quality, or a new per-item field

- **Backend internal**:
  - `d2r-save` `item.rs`: `Quality` (quality of an item, saved on 4 bits), `QualityData` (the data saved for each quality), `read_quality_data` (reads that data), the field read;
  - `d2r-core` `describe/`: name, required level, and the base part of an item described from the tables (`reference_base.rs`). `reference.rs` builds the whole description on it;
  - search.
- **Front / back interface**:
  - new field or value in `DescribedItem` / `ItemRecord`;
  - `openapi.yaml` ×2, `data-model.md`;
  - golden files.
- **Front internal**: type in `api.ts`, quality colour (CSS), badges, filters, i18n.

### 5. New location

What it is: more stash tabs, a bigger stash, a new equipment slot, a new save section.

- **Backend internal**:
  - `d2r-save` `character.rs` / `stash.rs`: the readers of the sections and of the tabs;
  - `d2r-core` `placement`: grids and slots;
  - `scan_labels` (the labels of the scan: where an item lies, names of tabs);
  - the item move: `graft` (an item cut out of or inserted into a `.d2s`) and `stash_graft` (the same for a `.d2i` tab).
- **Front / back interface**:
  - `location` values;
  - `x` / `y` of equipped items;
  - `hiddenCells` (cells taken by hidden items);
  - golden files.
- **Front internal**: layout components (grids, paper doll), `StashDetail.vue` tabs, i18n of the location.

### 6. New class or new skills / skill trees

- **Backend internal**:
  - `d2r-game-data` `skills_and_classes.rs` (reads `charstats.txt`, `skills.txt`, `skilldesc.txt`);
  - `d2r-game-data` `missiles.rs` (reads `missiles.txt`, the damage of the missiles of the skills);
  - `d2r-game-data` `states.rs` (reads `states.txt`, the groups of the states that exclude each other);
  - `d2r-game-data` `skill_effects.rs` (reads the parameters, the attack rating, the damages and the statistics of `skills.txt`) and `skill_formulas.rs` (calculates their formulas);
  - `d2r-game-data` `skill_screen.rs` (reads the columns of `skilldesc.txt` that tell how the game shows a skill);
  - `d2r-game-data` `skill_use.rs` (reads the columns of `skills.txt` that tell how a skill uses the weapons);
  - `d2r-game-data` `skill_buttons.rs` (reads the columns of `skills.txt` that tell which skill buttons accept a skill);
  - description functions 13, 14, 27 (they show class names);
  - `d2r-save` class field.
- **Front / back interface**: `class` values, Skills tab DTOs, golden files.
- **Front internal**:
  - class portrait (`assets/classes/`);
  - skill icons (`assets/skills/`);
  - class colours of `classIcons.ts`;
  - i18n.

### 7. New save format version

What it is: a layout change of `.d2s` / `.d2i`.

- **Backend internal**:
  - `d2r-game-data` `save_codec.rs`: `CodecTables::for_version` (picks the codec tables of a save version);
  - a new `donnees/codec/<version>/` folder of `d2r-game-data`, embedded by `codec_sources.rs`;
  - `d2r-save` `character.rs` / `stash.rs`;
  - the item move (byte grafting).
- **Front / back interface**:
  - supported versions in the docs;
  - golden files, if a reference save of the new version is added.
- **Front internal**: nothing, unless a field reaches the screen.

### 8. New language

- **Backend internal**:
  - `d2r-game-data` `language.rs` (the languages of the game texts);
  - `translations/<code>.json` (the backend texts);
  - a column of every string table (`strings/*.json` hold only `enUS` / `frFR`).
- **Front / back interface**: `language` / `itemLanguage` values of the settings, `openapi.yaml` ×2.
- **Front internal**: `locales/<code>.ts`, `LANGUAGES` of `i18n.ts`.

### 9. New kind of game

What it is: a group of characters that never meets the others, like Reign of the Warlock after the Expansion. It adds two game modes: its softcore and its hardcore.

How to recognise it: the new characters carry a game version of 4 or more. `GameKind::of_game_version` (`d2r-game-data` `game_kind.rs`) gives the kind of a character from its game version. It knows only 2 (Expansion) and 3 (Reign of the Warlock). So these characters are listed in every mode, without a kind of game. The other symptoms are in [new-game-mode.md](new-game-mode.md).

- **Backend internal**:
  - `d2r-game-data` `game_kind.rs`: `GameKind` (the kinds of game);
  - `d2r-core` `game_mode.rs`: `GameMode` (the modes: their order, their shared stash files, their backup suffix);
  - `d2r-core` texts, `scan_labels.rs` and the catalogue of the collection of the new kind;
  - `d2r-app` `mode_label` (the name of a mode in a refusal).
- **Front / back interface**: the enum `GameKind` of `openapi.yaml` ×2, golden files.
- **Front internal**: `GAME_KINDS` of `api.ts` (the kinds the selector of the header offers), i18n of the kind.
- **Installer**: the page "Game mode" of the setup.

### Which case you are in

How to tell, from what the user sees in the Scans tab, or in the log `logs/d2r-save-manager.log` of the data folder:

| Symptom | Probable case |
|---|---|
| "Unknown item: 'xyz'" (usually after "Item 'xyz' unreadable (bit …):") | 2 (new base), or 3 if its type is new too |
| "Unknown stat: N" | 2 (new stat), or 7 if many saves fail at once (format change) |
| A section marker not found, end of file, a save of version 106 or later that fails | 7 |
| An item named by its base, no set bonuses, a wrong required level | 1 |
| A property missing from a card, shown as a raw key (`ModStr9z`), or without its value | 1 (strings) or 2 (new `descfunc`) |
| A class or a skill tree unknown | 6 |
| An item that reads but lands in no grid or in the wrong slot | 5 |

## Sources of the game tables

The game tables are embedded in the binary. Their folder is `backend/crates/d2r-game-data/donnees/`. Their origins are listed in the README ("Sources and licences"). After a D2R patch, update them from the sources below. This list is the place to look for them.

### Tables of each kind of game

The Expansion and Reign of the Warlock each have their own game tables. In the game files, the tables of Reign of the Warlock are in `data/global/excel/`. Those of the Expansion are in `data/global/excel/base/`. The application embeds both sets.

| Folder | Kind of game | What it holds |
|---|---|---|
| `backend/crates/d2r-game-data/donnees/excel/reign-of-the-warlock/` | Reign of the Warlock | the 19 description tables |
| `backend/crates/d2r-game-data/donnees/excel/expansion/` | Expansion | the same 19 tables |
| `backend/crates/d2r-game-data/donnees/codec/105/` | Reign of the Warlock | `itemstatcost`, `itemtypes`, `weapons`, `armor`, `misc`. They read every save of version 104 and later, of both kinds. They also describe the items |
| `backend/crates/d2r-game-data/donnees/codec/105-expansion/` | Expansion | the same five tables, for the description only |

What the code reads:

| Use | Tables |
|---|---|
| Reading a save (`d2r-save`) | the codec of its version: `codec/105/` for both kinds |
| Describing an item, its required level, the set bonuses, the statistics, the skills, the placement, the export, the messages | the tables of the kind of the save |
| The collection catalogue | the tables of Reign of the Warlock, for both kinds (below) |
| The equipment slots of an item type (`EquipmentTypes` of `placement/equipment.rs`) | `itemtypes.txt` of Reign of the Warlock, for both kinds (below) |

- `itemtypes.txt` of the Expansion lacks `csch`. It leaves the column `Class` of `warl` and `grim` empty. No base of the Expansion has these types.
- The kind of a character comes from its game version. The application describes a version that is no kind of game with Reign of the Warlock, the latest kind.
- The kind of a shared stash comes from its file name (`Modern…` for Reign of the Warlock).
- The table modules are `CodecTables`, `UniquesAndSets`, `Runewords`, `Affixes`, `Properties`, `Gems`, `Experience`, `Mercenaries`, `Missiles`, `States` and `SkillsAndClasses`. Each one loads its two sets on first use. `<Table>::game(kind)` gives the set of a kind. `ItemDescriber::game(kind)` gathers them. The loader is `PerKind` of `d2r-game-data` `per_kind.rs`.
- A row of Reign of the Warlock only is an unknown row in the Expansion. For example, the Expansion describes a unique of `*ID` 426 to 437 as an item of its quality, without its unique name. Nothing panics.
- A base of Reign of the Warlock only (`cs2`) is unknown to the Expansion. The codec still reads such an item, so the items after it stay in place. The scan then ignores it (`scan::is_ignored`, from `known_items::knows`). The scan only keeps the cells of the item, at its size in Reign of the Warlock ([Item of a base unknown to its kind of game](../technical/rules-implementation.md#item-of-a-base-unknown-to-its-kind-of-game)). A new base of Reign of the Warlock only needs no code. Check it with `a_base_of_reign_of_the_warlock_only_is_unknown_to_the_expansion`.
- The collection of the Expansion leaves out what the Chronicle of Reign of the Warlock leaves out. The Expansion tables have no `disableChronicle` column. So both catalogues are built from the tables of Reign of the Warlock. The catalogue of the Expansion then leaves out the content of Reign of the Warlock only ([Keeping the lists of what only exists in one kind of game](collection-kind-only-lists.md)).

**One set of tables reads both kinds of game.** The codec reads a save with the tables of its version, never of its kind. The Expansion gives every field of a save the same width as Reign of the Warlock. The test `codec_tables_per_kind.rs` (`backend/crates/d2r-game-data/tests/`) checks it:

| Test | What it checks |
|---|---|
| `every_stat_of_the_expansion_is_saved_with_the_widths_of_reign_of_the_warlock` | the 368 rows of `itemstatcost.txt`: same `*ID`, `Stat`, `Save Bits`, `Save Add`, `Save Param Bits`, `CSvBits` |
| `every_base_of_the_expansion_is_read_like_in_reign_of_the_warlock` | `type`, `stackable`, `quest`, `questdiffcheck` of every base the Expansion has. A base of Reign of the Warlock only keeps its code in the Expansion, with no type (the grimoires `wa1`…`waf`, the fragments and materials) |
| `every_item_type_of_the_expansion_has_the_parents_of_reign_of_the_warlock` | `Equiv1`, `Equiv2` of every type |
| `every_column_read_is_in_both_kinds_of_game_or_in_neither` | the columns that `d2r-game-data` reads |
| `indestructible_comes_before_chance_to_cast_in_reign_of_the_warlock_only` | the `descpriority` of `item_indesctructible`, `item_skillonhit`, `item_skillonattack` (below) |

**Both sets keep the same rows.** A save records identifiers: the row of a unique or a set item (`*ID`), the row of an affix (its position), the string of a runeword. A row of the Expansion must name the same thing in Reign of the Warlock. The test `game_tables_per_kind.rs` (`backend/crates/d2r-game-data/tests/`) checks it:

| Test | What it checks |
|---|---|
| `a_row_of_the_expansion_names_the_same_thing_in_reign_of_the_warlock` | each row of the Expansion has the same key at the same position in Reign of the Warlock (below) |
| `the_tables_read_by_row_position_have_as_many_rows_in_both_kinds_of_game` | `magicprefix`, `magicsuffix`, `automagic`, `rareprefix`, `raresuffix`, `lowqualityitems` |
| `every_table_has_the_columns_read_in_both_kinds_of_game` | the columns of [Where each table is read](#where-each-table-is-read) |
| `the_patches_3_3_and_3_4_change_…`, `summon_tainted_and_sigil_death_are_fire_skills_…` | the values the patches 3.3 and 3.4 changed in Reign of the Warlock only (below) |

- The keys are `*ID`, `index`, `code`, `Name`, `skill`, `Level`, `Id`, `Missile` and `state`.
- The other naming cells of a row are equal, or empty in the Expansion (content of Reign of the Warlock only).
- `properties.txt` and `skilldesc.txt` are matched by their key, because their rows are not in the same order.

What the rows of the two sets do not share:

| Table | Rows of Reign of the Warlock only, missing from the Expansion |
|---|---|
| `uniqueitems.txt` | the last 12 rows (`*ID` 426 to 437): the charms of the ruptures, "Latent" and "Renewed" |
| `skills.txt` | the last 2 rows: `*Id` 427, 428 (below) |
| `skilldesc.txt` | 31 rows: the skills of the Warlock and `otownportal` |
| `itemtypes.txt`, `misc.txt` | `csch`, `cs2` |
| `missiles.txt` | the last 6 rows: `miasmaboltcloudmaker`, `heraldspawner`, `heraldmist`, `heraldbolt`, `heraldorb`, `colossal thunderstorm` |

- In `skills.txt`, the Expansion keeps the rows 373 to 426 with their name but no `*Id`. These rows are the Warlock's skills and monster skills of Reign of the Warlock. `SkillsAndClasses::parse` leaves out a row without `*Id`. So these skills are unknown in the Expansion (test `a_row_without_an_identifier_is_an_unknown_skill`).
- The prefix at row 707 is named `Tainted` in the Expansion and `TaintedAffix` in Reign of the Warlock. It is an affix of Reign of the Warlock only. The text of `Tainted` is in `monsters.json`. The text of `TaintedAffix` is in `item-nameaffixes.json`.
- In `missiles.txt`, the Expansion keeps the names of most missiles of the Warlock's skills, with empty cells. Example: `ringoffire`. Such a missile is known in the Expansion, with a damage of 0.
- `uniqueitems.txt` and `setitems.txt` of the Expansion have no `disableChronicle` column. The Chronicle came with Reign of the Warlock.
- `properties.txt` of the Expansion is the whole game file, with its `Expansion` separator row. The one of Reign of the Warlock is converted from d2data, without it.

What differs between the two sets on the columns read:

| Table, column | Row | Expansion | Reign of the Warlock |
|---|---|---|---|
| `uniqueitems.txt` `lvl req` | The Battlebranch (`*ID` 51) | 25 | 17 |
| `uniqueitems.txt` `lvl req` | The Atlantean (`*ID` 161) | 42 | 35 |
| `sets.txt` `FCode5`, `FMin5`, `FMax5` | Angelical Raiment | empty | `allskills` 1 (+1 to all skills) |
| `sets.txt` `FMin5`, `FMax5` (`FCode5` = `move2`, run and walk speed) | Isenhart's Armory | 20 | 30 |
| `sets.txt` `FCode6`, `FMin6`, `FMax6` | Isenhart's Armory | empty | `balance1` 25 (faster hit recovery) |
| `skills.txt` `EType` (element) | Summon Tainted, Sigil Death | empty | `fire` |
| `itemstatcost.txt` `descpriority` (order of the lines of a card, decreasing) | `item_skillonattack`, `item_skillonhit` and the other "chance to cast" stats | 160 | 158 |
| `itemstatcost.txt` `descpriority` | `item_elemskill`, `item_allskills`, `item_aura`, `item_charge_noconsume` | 2 more than in Reign of the Warlock | |
| `itemstatcost.txt` `descpriority` | `item_pierce_*_immunity` | 100 | 159 |
| `uniqueitems.txt`, `setitems.txt` `disableChronicle` | 24 uniques (Azurewrath, Constricting Ring, Darkfear… and the rupture charms), the 5 items of Warlord's Glory | no column | 1 |

- "Indestructible" (`item_indesctructible`) has 160 in both. So in Reign of the Warlock it comes before "x% chance to cast…". In the Expansion both lines have 160 and keep the order of the stats in the item.
- The rest is content of Reign of the Warlock only: the Warlock, its items, its affixes, the sets Bane's Garments and Horazon's Splendor, the runewords Authority, Void, Coven, Vigilance and Ritual.

**Where each set comes from**:

| Tables | Reign of the Warlock (patch 3.4) | Expansion |
|---|---|---|
| `uniqueitems`, `setitems`, `sets`, `runes`, `magicprefix`, `magicsuffix`, `skills`, `skilldesc`, `itemstatcost`, `itemtypes`, `weapons`, `armor`, `misc` | the game file of D2ItemToolkit `data/d2r/excel/` (commit `925dfbd5`, before patch 3.3), with the values of d2data `json/` (commit `85b25c06`) applied on it ([how](#applying-d2data-on-a-game-file)) | the game file of D2ItemToolkit `data/d2r/excel/base/` (commit `83a585e6`), copied whole |
| `automagic` | the game's archives (3.4.95032) | the game file of D2ItemToolkit `data/d2r/excel/base/`, copied whole |
| `experience`, `properties` | converted from d2data `json/` | the game file of D2ItemToolkit `data/d2r/excel/base/`, copied whole |
| `hireling` | the game's archives (3.4.95032) | a copy of the file of Reign of the Warlock |
| `missiles` | the game's archives (3.4.95032), `data/global/excel/missiles.txt` | the game's archives (3.4.95032), `data/global/excel/base/missiles.txt` |
| `states` | the game's archives (3.4.95032), `data/global/excel/states.txt` | the game's archives (3.4.95032), `data/global/excel/base/states.txt` |
| `rareprefix`, `raresuffix`, `lowqualityitems` | D2ItemToolkit `data/d2r/excel/` | a copy of the file of Reign of the Warlock |
| `gems` | converted from d2data `json/` | a copy of the file of Reign of the Warlock |
| `charstats` | D2ItemToolkit `data/d2r/excel/`, with d2data `json/` applied | the file of Reign of the Warlock with d2data `json/base/` applied (below) |

- D2ItemToolkit `base/` has no `gems`, `hireling`, `charstats`, `rareprefix`, `raresuffix`, `lowqualityitems`.
- For these six tables, d2data `json/base/` (the Expansion) was applied on the file of Reign of the Warlock. It changes no cell of five of them. So the five copies are the tables of the Expansion too.
- It changes one cell of `charstats`: `HealthPotionPercent` of the Warlock row.

  | Set of tables | `HealthPotionPercent` of the Warlock |
  |---|---|
  | `expansion/charstats.txt` | 100, the value of d2data `json/base/charstats.json` |
  | `reign-of-the-warlock/charstats.txt` | 150 |

- The Warlock row exists in the file of the Expansion for two reasons. The file is a copy of the one of Reign of the Warlock. And d2data `json/base/charstats.json` has a Warlock row too. Keeping this row also keeps the rows of both files at the same positions. The application does not read `HealthPotionPercent`.
- Both sets, except `missiles.txt` and `states.txt`, were checked against the raw game tables of build 3.4.95032: see [Comparing with d2data](#comparing-with-d2data).

**After a patch**:

1. Read the patch notes. A change may be in Reign of the Warlock only, or in both kinds of game. The changes of the patches 3.3 and 3.4 are in Reign of the Warlock only.
2. Update the folder of each kind of game the patch changed, from its source above.
3. Keep the rows of the two sets matched. A save records the position of a row. So a row must keep its position in both sets:
   1. Never add, remove nor move a row by hand. Copy each file whole from its source.
   2. Six tables of the Expansion are copies of the ones of Reign of the Warlock: `gems`, `hireling`, `rareprefix`, `raresuffix`, `lowqualityitems`, `charstats`. For each of them, copy the new file of Reign of the Warlock again. For `charstats`, then apply d2data `json/base/` on it ([how](#applying-d2data-on-a-game-file)).
   3. Run `a_row_of_the_expansion_names_the_same_thing_in_reign_of_the_warlock`. For each row of the Expansion, Reign of the Warlock must have the same key at the same position. `properties` and `skilldesc` are matched by their key instead. The other naming cells must be equal, or empty in the Expansion.
   4. A new row of Reign of the Warlock may also be in the source of the Expansion. There, its naming cells are empty (like the rows 373 to 426 of `skills.txt`). The test accepts it.
   5. A new row of Reign of the Warlock may be missing from the source of the Expansion. The test accepts it only after the last row of the Expansion (like the uniques 426 to 437). Placed before that row, it shifts the rows of the Expansion and the test fails. In that case, report it to the user before going on.
   6. Run `the_tables_read_by_row_position_have_as_many_rows_in_both_kinds_of_game`. The six tables read by position (`magicprefix`, `magicsuffix`, `automagic`, `rareprefix`, `raresuffix`, `lowqualityitems`) must have as many rows in both sets. Update the counts of the test only when the patch notes explain the new rows.
4. Run the tests of `game_tables_per_kind.rs` and `codec_tables_per_kind.rs`. A new difference between the two sets must be explained by the patch notes.
5. When `skills.txt` changed, run these tests. What to do when one fails is in [new-class-or-skills.md](new-class-or-skills.md#2-game-tables-d2r-game-data).
   - The tests of `skill_effects.rs` and `skill_screen.rs` show a new column, a new formula and a changed value.
   - The tests of `statistics/selected_skill.rs` show a new skill. Those of `statistics/spell_damage.rs`, `statistics/shield_and_boots.rs` and `statistics/lasting_damage.rs` show a changed damage. Run them too when `skilldesc.txt` or `missiles.txt` changed.
   - The tests of `skill_buttons.rs` show a skill that goes on another button.
   - The tests of `statistics/passives.rs` and `statistics/with_skills.rs` show a new passive skill and a changed value of the sheet.
   - The tests of `statistics/timed_skills.rs` show a new skill with a duration. Run them too when `states.txt` changed.
   - The tests of `statistics/auras.rs` show a new aura and a new statistic of an aura. Run them too when `hireling.txt` changed.
   - The tests of `statistics/mercenary_skills.rs` and `statistics/attacker.rs` show another skill of a mercenary and a changed value. Run them too when `hireling.txt` changed.
6. When `missiles.txt` or `skilldesc.txt` changed, run the tests of `missiles.rs`. What to do when one fails is in [new-class-or-skills.md](new-class-or-skills.md#2-game-tables-d2r-game-data).

```mermaid
flowchart TD
    row[New row in Reign of the Warlock] --> has{Does the source of the Expansion have it?}
    has -->|yes| empty[It stays at the same position,<br/>its naming cells empty in the Expansion]
    has -->|no| last{Is it after the last row of the Expansion?}
    last -->|yes| ok[Accepted: unknown in the Expansion]
    last -->|no| stop[The test fails: report it to the user]
```

### blizzhackers/d2data

**[blizzhackers/d2data](https://github.com/blizzhackers/d2data)** (MIT, "Diablo 2 Resurrected 3.0 JSON Data", folder `json/`).

- **What is taken from it**:
  - for the tables of Reign of the Warlock, the table below gives what d2data `json/<table>.json` does to each one. Its applied values bring a game file to patch 3.4 ([how](#applying-d2data-on-a-game-file)):

    | Tables of Reign of the Warlock | d2data `json/` |
    |---|---|
    | `uniqueitems`, `setitems`, `sets`, `runes`, `skills`, `skilldesc`, `charstats`, `weapons` | applied on the game file; it changes cells |
    | `magicprefix`, `magicsuffix`, `itemstatcost`, `itemtypes`, `armor`, `misc` | applied on the game file; it changes no cell |
    | `gems`, `properties`, `experience` | the whole table converted from `json/gems.json`, `json/properties.json`, `json/experience.json` |
    | `automagic`, `hireling`, `missiles` | not applied: taken from the game's archives |
    | `rareprefix`, `raresuffix`, `lowqualityitems` | not applied: taken from D2ItemToolkit |

    The comparison covers these tables except `missiles`. It finds the 22 tables equal to d2data on every cell d2data gives. The only exception is the values d2data loses ([Comparing with d2data](#comparing-with-d2data));
  - the values of the Expansion (`json/base/<table>.json`), applied on `charstats.txt`, and checked on the five copies of the Expansion ([Tables of each kind of game](#tables-of-each-kind-of-game)).
- **Columns kept** (the embedded header):

  | File | Columns kept |
  |---|---|
  | `gems.txt` | `name`, `code` and the 36 mod columns |
  | `properties.txt` | 29 columns, `set1…7` included though not read (see below) |
  | `experience.txt` | every column |

  The `set` columns of `properties.txt`:

  - There is one `set` column next to each of the 7 stats of a property.
  - `set` is a yes / no value. The functions 1 and 3 of the `func` column read it:

    | `set` | Effect |
    |---|---|
    | 1 | the value replaces the current value of the stat |
    | 0 or empty | the value is added to the current value |

  - Only one cell of the table is filled: `set1` is 1 on the `color` row. The stat of that row, `item_lightcolor`, is the colour of the light of the item.
  - The application does not read these columns. It shows the stats an item carries, it does not compute them.

  Source of the meaning: the description of `set1` in the community [D2R Data Guide](https://locbones.github.io/D2R_DataGuide). The guide says it may hold errors. It does not describe `set2…7`: the same meaning for them is a hypothesis.

- **Format**: tab-separated, CRLF, in `lineNumber` order (the row number d2data gives each row). So the `MaxLvl` row of `experience.txt` comes first.
- **Current commit**: `85b25c06` (2026-11-14).
- **Other tables**: the repository also holds `uniqueitems`, `setitems`, `sets`, `hireling`, `itemstatcost`…, useful to check a patch.
- **Read it without cloning**:

  ```bash
  ~/.local/opt/gh/bin/gh api "repos/blizzhackers/d2data/contents/json/<file>.json?ref=<commit>" --jq .content | base64 -d
  ```

- **Its last commits**:

  ```bash
  gh api "repos/blizzhackers/d2data/commits?path=json/<file>.json&per_page=3"
  ```

### Other sources

| Source | Licence | What it gives |
|---|---|---|
| [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) | MIT | a GitHub repository that holds the game's Excel tables and strings (`data/d2r/strings/`): the source of most embedded tables. `data/d2r/excel/` holds Reign of the Warlock, `data/d2r/excel/base/` the Expansion |
| [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) | MIT | decoding tables of older save versions |
| [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel) | none | the raw game tables of build 3.4.95032, at commit `7871977d`. The root holds Reign of the Warlock, `base/` the Expansion. The repository has no licence. It serves to compare only: nothing embedded comes from it |
| The game's own archives, extracted with [CascLib](https://github.com/ladislav-zezula/CascLib) | | `hireling.txt` and `automagic.txt` of Reign of the Warlock, `missiles.txt` and `states.txt` of both kinds of game (build 3.4.95032) |

What is taken from D2ItemToolkit:

- the Excel tables of Reign of the Warlock (`data/d2r/excel/`, commit `925dfbd5`), copied whole except `lowqualityitems.txt` (its `Name` column only), then brought to patch 3.4 with d2data;
- the Excel tables of the Expansion (`data/d2r/excel/base/`, commit `83a585e6`), copied whole;
- the strings:
  - `quests.json` and `levels.json` are reduced to the 27 quest titles `qstsa<act>q<n>` and the 39 waypoint areas, matched on their `enUS` value;
  - `monsters.json`, `npcs.json` and `objects.json` keep every entry;
  - each copied string table keeps only `id`, `Key`, `enUS` and `frFR`;
  - written as compact UTF-8 JSON without BOM;
  - current commit of `data/d2r/strings/`: `925dfbd5` (2026-10-05).

The game's own archives are only read: never touch the game installation. The scripts of [Extracting the data of the game](game-data-extraction.md) copy them, read the copy, then delete it.

## Where each table is read

Every embedded file, the code that reads it, the columns it reads and how rows are matched.

- The application does not read a column that is not listed. A patch that only changes such a column changes nothing in the application.
- "Key" is what an item of a save points to.
- When the key is a **row position**, the order of the rows matters, and a row must never be removed or moved.

### Codec tables (`backend/crates/d2r-game-data/donnees/codec/<version>/`)

The codec tables tell the reader how many bits each field of an item takes.

- **Folders**: `97/` (versions up to 98), `99/` (99 to 103) and `105/` (104 and later).
- **Choice**: `CodecTables::for_version` (`backend/crates/d2r-game-data/src/save_codec.rs`) chooses the folder. It returns the tables of a save version.
- **Format**: the five files are **whole game files** (every column, tab-separated, CRLF), embedded by the `sources!` macro of `codec_sources.rs`.
- **Shared with the description**: the files of `105/` are also the **description tables** of Reign of the Warlock. `codec_tables.rs` of the same crate reads them again, through `SOURCES_105`. One copy serves both the reading and the description.
- **The Expansion**: `105-expansion/` holds the same five tables of the Expansion. They are never used to read a save ([Tables of each kind of game](#tables-of-each-kind-of-game)).

| File | Read by | Columns read | Key |
|---|---|---|---|
| `itemstatcost.txt` | `d2r-game-data` `save_codec.rs` `parse_stats` (reading) | `*ID` (else `ID`, else the row number: `stat_id`), `Save Bits`, `Save Add`, `Save Param Bits`, `CSvBits` | stat identifier (9 bits in the save, 0 to 511; 511 ends a list) |
| `itemstatcost.txt` | `d2r-game-data` `codec_tables.rs` `parse_stats` (description) | `Stat`, `descpriority`, `descfunc`, `descstrpos`, `descstrneg`, `descstr2`, `dgrp`, `dgrpfunc`, `dgrpstrpos`, `dgrpstr2`, `op`, `op param`, `op stat1`, `advdisplay`, `damagerelated` | same identifier; the last row of an identifier wins |
| `itemtypes.txt` | `ItemTypes::parse` of `d2r-game-data` `codec_sources.rs` | `Code`, `Equiv1`, `Equiv2` | type code |
| same | `d2r-game-data` `codec_tables.rs` `parse_type_rows` (`CodecTables::item_type`, used by `d2r-core` `placement/equipment.rs`) | `Code`, `BodyLoc1`, `BodyLoc2`, `Class` | same; the last row of a code wins |
| same | `d2r-game-data` `codec_tables.rs` `parse_items` (`ItemBase.ui_category`) | `Code`, `UICategory` | same; the last row of a code wins |
| `weapons.txt`, `armor.txt`, `misc.txt` | `d2r-game-data` `save_codec.rs` `parse_items` (reading) | `code`, `type`, `stackable`, `quest`, `questdiffcheck` | base code; read in the order weapons, armour, misc; the first row of a code wins |
| same | `d2r-game-data` `codec_tables.rs` `parse_items` (description) | `code`, `namestr`, `type`, `normcode`, `ubercode`, `ultracode`, `levelreq`, `reqstr`, `reqdex`, `2handed`, `1or2handed`, `mindam`, `maxdam`, `2handmindam`, `2handmaxdam`, `minmisdam`, `maxmisdam`, `StrBonus`, `DexBonus`, `minac`, `maxac`, `durability`, `quest`, `invwidth`, `invheight`, `gemsockets` | same |

**Not read** in `itemstatcost.txt`: `descval`, `dgrpval`, `dgrpstrneg` (see [Description functions](#description-functions-descfunc)).

`parse_items` of `save_codec.rs` gives each base its families: armour, weapon, gold, charm, body part, ear, scroll or book. The families come from the descendants of these types in `itemtypes.txt`:

| Type code | Name in `itemtypes.txt` | Family |
|---|---|---|
| `armo` | Any Armor | armour |
| `weap` | Weapon | weapon |
| `gold` | Gold | gold |
| `char` | Charm | charm |
| `body` | Body Part | body part |
| `play` | Player Body Part | ear |
| `scro`, `book` | Scroll, Book | scroll or book |

What the columns are:

| Column | Table | What it is |
|---|---|---|
| `*ID`, `ID` | `itemstatcost.txt` | identifier of the stat |
| `Save Bits` | `itemstatcost.txt` | width of the value in an item |
| `Save Add` | `itemstatcost.txt` | offset subtracted from the value read |
| `Save Param Bits` | `itemstatcost.txt` | width of the parameter (layer) in an item |
| `CSvBits` | `itemstatcost.txt` | width of the value in the character's statistics |
| `Stat` | `itemstatcost.txt` | name of the stat |
| `descpriority` | `itemstatcost.txt` | order of the line on the card (decreasing) |
| `descfunc` | `itemstatcost.txt` | description function: how the line is built |
| `descstrpos`, `descstrneg` | `itemstatcost.txt` | string key of the text for a positive / negative value |
| `descstr2` | `itemstatcost.txt` | second string key, added after the value by some functions |
| `dgrp`, `dgrpfunc`, `dgrpstrpos`, `dgrpstr2` | `itemstatcost.txt` | description group (several stats shown on one line, such as "all resistances"), its function and its strings |
| `op`, `op param`, `op stat1` | `itemstatcost.txt` | the operation that makes this stat change another one (2: a value per character level), its parameter, the first stat it changes |
| `advdisplay` | `itemstatcost.txt` | whether the stat is on the Advanced Stats screen of the game. Empty or `0`: it is not. The screen follows the order of the rows. Two exceptions are under this table |
| `damagerelated` | `itemstatcost.txt` | whether the stat acts on the hits. When a character or a mercenary holds two weapons, such a stat of a weapon counts for this weapon alone. In the advanced statistics and the attack speed, it counts for the right hand only. The chances to cast and the reanimations of both weapons stay there (`StatDef::acts_by_itself`, `descfunc` 15 and 23) |
| `Code` | `itemtypes.txt` | type code |
| `Equiv1`, `Equiv2` | `itemtypes.txt` | parent types (the type tree) |
| `BodyLoc1`, `BodyLoc2` | `itemtypes.txt` | body slots the type can be worn on |
| `Class` | `itemtypes.txt` | class the type is restricted to, empty for all classes |
| `UICategory` | `itemtypes.txt` | category of the type in the game's interface. It is also the key of its label in `item-names.json`. The wall of the collection shows it as the type of a unique weapon or armour |
| `code`, `type` | item tables | base code, code of its item type |
| `stackable` | item tables | non-zero for a stackable base |
| `quest`, `questdiffcheck` | item tables | `quest`: non-zero for a quest item (the collection leaves out a unique or a set item on such a base). `questdiffcheck`: non-zero for a quest item saved with its quest difficulty |
| `namestr` | item tables | key of the name in the strings |
| `normcode`, `ubercode`, `ultracode` | item tables | codes of the normal, exceptional and elite versions (the tier) |
| `levelreq`, `reqstr`, `reqdex` | item tables | required level, strength, dexterity |
| `gemsockets` | item tables | the highest number of sockets of the base. The range of sockets of a unique or set item never goes above it |
| `2handed`, `1or2handed` | item tables | `2handed`: held in both hands. `1or2handed`: a two-handed sword a barbarian can hold in one hand |
| `mindam`, `maxdam`, `2handmindam`, `2handmaxdam` | item tables | damage held in one hand, in both hands |
| `minmisdam`, `maxmisdam` | `weapons.txt` | damage when thrown. Only the javelins, the throwing knives and the throwing axes have it |
| `StrBonus`, `DexBonus` | item tables | damage percent a point of strength / dexterity gives, in hundredths |
| `minac`, `maxac` | `armor.txt` | lowest and highest defense of the base |
| `durability` | `weapons.txt`, `armor.txt` | maximum durability of the base |
| `invwidth`, `invheight` | item tables | size in the inventory |

Two groups of stats have a value in `advdisplay` and are exceptions:

- The auras, the chances to cast and the reanimations. Only the application shows them.
- The four `item_absorb_…_bytime` stats. They vary with the time of day in the game. The application leaves them out. No item gives them today. After an update, check it: no affix that can appear (`spawnable`) may use a property whose code ends in `/time`.

The bows, the crossbows, the throwing potions and Phase Blade have no durability in the game. Their column `durability` is filled all the same:

- A bow and a crossbow have a number above 0. A save holds this number.
- The six throwing potions have 2.
- Phase Blade has 0.

### Description tables (`backend/crates/d2r-game-data/donnees/excel/<kind of game>/` and `strings/`)

The table below gives the format of the files of Reign of the Warlock. The files of the Expansion are whole game files, except the copies ([Tables of each kind of game](#tables-of-each-kind-of-game)).

| File | Read by (`src/` of `d2r-game-data`) | Columns read | Key | Format kept |
|---|---|---|---|---|
| `uniqueitems.txt` | `uniques_and_sets.rs` | `*ID`, `index`, `code`, `lvl req`, `carry1`, `disableChronicle`, `prop1` … `prop12` with their `par`, `min`, `max` | `*ID` (rows without `*ID`, such as `Expansion`, ignored) | whole game file |
| `setitems.txt` | same | `*ID`, `index`, `set`, `item`, `lvl req`, `add func`, `disableChronicle`, `prop1` … `prop9` with their `par`, `min`, `max`, `aprop1a` … `aprop5b` with their `apar`, `amin`, `amax` | `*ID` | whole game file |
| `sets.txt` | same | `index`, `name`, `PCode2a` … `PCode5b` and `FCode1` … `FCode8` with their `Param`, `Min`, `Max` | `index` (= `set` of `setitems.txt`) | whole game file |
| `runes.txt` | `runewords.rs` | `Name`, `complete`, `Rune1` … `Rune6`, `T1Code1` … `T1Code7` with their `T1Param`, `T1Min`, `T1Max` | the `id` of that key in `strings/item-runes.json` (D2R saves the string id), else the row position | whole game file |
| `magicprefix.txt`, `magicsuffix.txt` | `affixes.rs` | `name`, `levelreq` | **row position** (saved id; 0 = none) | whole game file |
| `rareprefix.txt`, `raresuffix.txt` | `affixes.rs` | `name`, a key of the string files of `string_table.rs`, then of `chronicle_sources.rs` | **row position** (from 1: suffixes then prefixes) | whole game file |
| `lowqualityitems.txt` | `affixes.rs` | `Name` | **row position** (from 0) | the `Name` column only |
| `automagic.txt` | `affixes.rs` | `levelreq` | **row position** (from 1) | whole file, from the game's archives |
| `gems.txt` | `gems.rs` | `code`, `weaponMod1…3Code/Param/Min/Max`, `helmMod…`, `shieldMod…` | `code` | converted from d2data: `name`, `code` and the 36 mod columns |
| `properties.txt` | `properties.rs` | `code`, `func1…7`, `stat1…7`, `val1…7` (`set1…7` kept, not used) | `code` | converted from d2data, 29 columns |
| `experience.txt` | `experience.rs` | `Level` / `MaxLvl` rows, `Amazon` | row | converted from d2data, every column |
| `hireling.txt` | `mercenaries.rs` | see [new-class-or-skills.md](new-class-or-skills.md) | `Id` | whole file, from the game's archives |
| `skills.txt`, `skilldesc.txt`, `charstats.txt` | `skills_and_classes.rs`, `skill_effects.rs` for the formulas of `skills.txt`, `skill_use.rs` for its weapon columns, `skill_buttons.rs` for `leftskill` and `rightskill`, `skill_screen.rs` for those of `skilldesc.txt` | see [new-class-or-skills.md](new-class-or-skills.md) | | whole game files |
| `missiles.txt` | `missiles.rs` | `Missile`, `Range`, `Skill`, `HitShift`, `SrcDamage`, `MinDamage`, `MinLevDam1…5`, `MaxDamage`, `MaxLevDam1…5`, `EType`, `EMin`, `MinELev1…5`, `EMax`, `MaxELev1…5`, `EDmgSymPerCalc`, `ELen`, `ELevLen1…3`, `Param1…5` | `Missile`, in any case | whole file, from the game's archives |
| `states.txt` | `states.rs` | `state`, `group` | `state` | whole file, from the game's archives |
| `strings/item-names.json`, `item-modifiers.json`, `item-nameaffixes.json`, `item-runes.json`, `skills.json`, `ui.json`, `mercenaries.json` | `string_table.rs` (in this order: the first file that has a key wins) | `id`, `Key`, `enUS`, `frFR` | `Key` (exact, or in lower case) | array of `{"id","Key","enUS","frFR"}` objects, compact UTF-8 without BOM, no final line feed |
| `strings/quests.json`, `levels.json` | `quest_names.rs` | same | reduced to the quest titles and waypoint areas | same |
| `strings/monsters.json`, `npcs.json`, `objects.json` | `chronicle_sources.rs` (in this order: the first file that has an `id` wins) | same | `id` (the source saved by the Chronicle), or `Key` (a word of a magic or rare name, such as `GhoulRI` or `Tainted`) | same, every entry kept |

What the readers do:

| Reader | What it does |
|---|---|
| `uniques_and_sets.rs` | unique items and set items with their properties, set names and set bonuses |
| `runewords.rs` | runewords with their properties. A runeword is found by the string id of its name |
| `collection_catalogue.rs` | the catalogue of the collection, built from the readers above and the codec tables: no table of its own |
| `affixes.rs` | names and required levels of the magic, rare, low-quality and automagic affixes |
| `gems.rs` | properties a rune or gem gives in a weapon, a helm or body armour, a shield |
| `properties.rs` | the stats each property code gives |
| `properties/columns.rs` | the properties of a row. Each one has a code, a parameter (a number or the name of a skill), a minimum and a maximum |
| `properties/ranges.rs` | which properties of a unique item, a set item or a runeword have a range of values. It also tells where the item saves the value: in a stat, or in its number of sockets |
| `properties/effects.rs` | what each property of a unique item or a set item gives, from its row alone. It also tells which properties cannot be described |
| `describe/rolls.rs` | for a described item, the value and the range of each of these properties |
| `describe/table_rows.rs` | the lines of a unique item or of a set item from its row, with the ranges |
| `describe/reference.rs` | the whole description of a unique item or of a set item from its row, with the bonuses of its set |
| `experience.rs` | the experience that reaches each level |
| `mercenaries.rs` | the mercenaries |
| `missiles.rs` | the missiles that the skills launch, and their damage by level |
| `skills_and_classes.rs` | skills and character classes |
| `skill_effects.rs` | the parameters of a skill, its attack rating, its damages, and the statistics it gives with their formulas |
| `skill_screen.rs` | what the character screen of the game shows for a skill: the numbers of its calculations, the formulas of its damage and the missile of its description |
| `skill_use.rs` | how a skill uses the weapons: the hand, the types of weapon, the shape, its own damage |
| `skill_buttons.rs` | which of the two skill buttons accept a skill |
| `string_table.rs` | the game texts in English and French, by key |
| `quest_names.rs` | quest titles and waypoint areas |
| `chronicle_sources.rs` | names of the monsters, characters and objects that the Chronicle gives as the source of a find, and the words of a magic or rare name missing from the item strings |

What the columns are:

| Column | Table | What it is |
|---|---|---|
| `*ID` | `uniqueitems.txt`, `setitems.txt` | identifier of the row, saved in the item |
| `index` | `uniqueitems.txt`, `setitems.txt` | key of the name |
| `index` | `sets.txt` | key of the set, named by `set` of `setitems.txt` |
| `code` (`uniqueitems.txt`), `item` (`setitems.txt`) | | code of the base item |
| `lvl req` | `uniqueitems.txt`, `setitems.txt` | required level |
| `carry1` | `uniqueitems.txt` | group of the uniques an inventory holds at most one of |
| `disableChronicle` | `uniqueitems.txt`, `setitems.txt` | 1 when the game leaves the row out of its Chronicle. The collection then leaves it out too, unless its base is a charm |
| `add func` | `setitems.txt` | how the item's own set bonuses come: 1 by the other items of the set worn, 2 by their number, 0 always: they are saved with the ordinary statistics of the item |
| `prop1` … `prop12` | `uniqueitems.txt` | codes of the properties of a unique. An empty column is skipped. A code that `properties.txt` does not have is kept as written |
| `prop1` … `prop9` | `setitems.txt` | codes of the properties of a set item, read in the same way |
| `aprop1a` … `aprop5b` | `setitems.txt` | codes of the item's own set bonuses: five lists of two properties. The figure is the number of the list |
| `par` (both tables), `apar` (`setitems.txt` only) | `uniqueitems.txt`, `setitems.txt` | parameter of each property: a number, or the name of a skill (`skill` of `skills.txt`, whatever the case). Another text gives 0 |
| `min`, `max` (both tables), `amin`, `amax` (`setitems.txt` only) | `uniqueitems.txt`, `setitems.txt` | minimum and maximum of each property |
| `name` | `sets.txt` | key of the name of the set |
| `PCode2a` … `PCode5b` | `sets.txt` | partial bonuses, from 2 to 5 items worn |
| `FCode1` … `FCode8` | `sets.txt` | full set bonuses, when every item of the set is worn |
| `Param`, `Min`, `Max` | `sets.txt` | parameter and values of each bonus |
| `Name` | `runes.txt` | key of the name of the runeword |
| `complete` | `runes.txt` | 1 when the game makes the runeword. The collection counts only those |
| `Rune1` … `Rune6` | `runes.txt` | the runes of the runeword, in order. The collection shows them |
| `T1Code1` … `T1Code7` | `runes.txt` | the properties of the runeword. The properties of its runes are left out |
| `T1Param1` … `T1Param7` | `runes.txt` | the parameter of each property: a number or the name of a skill |
| `T1Min1` … `T1Min7`, `T1Max1` … `T1Max7` | `runes.txt` | the minimum and the maximum of each property. An owned runeword shows the range of its values |
| `name` | affix tables | key of the name of the affix |
| `levelreq` | `magicprefix.txt`, `magicsuffix.txt`, `automagic.txt` | required level |
| `Name` | `lowqualityitems.txt` | key of the name ("Crude", "Cracked"…) |
| `weaponMod…`, `helmMod…`, `shieldMod…` | `gems.txt` | the three properties of the rune or gem in a weapon, a helm or body armour, a shield: code, parameter, minimum, maximum |
| `code`, `func1…7`, `stat1…7`, `val1…7` | `properties.txt` | property code, and for each of its stats: function, stat name, value (`set1…7` kept, not used) |
| `Level`, `MaxLvl`, `Amazon` | `experience.txt` | the row of a level, the row of the highest level, the experience (the same for every class, so only `Amazon` is read) |
| `state` | `states.txt` | name of the state. The columns `aurastate` and `auratargetstate` of `skills.txt` point to it |
| `group` | `states.txt` | group of the state. Two states of the same group exclude each other |
| `Missile` | `missiles.txt` | name of the missile. The columns `descmissile1` to `descmissile3` of `skilldesc.txt` point to it |
| `Range` | `missiles.txt` | formula of the range of the missile. The table puts some of them between double quotes |
| `Skill` | `missiles.txt` | the skill that gives the damage of the missile |
| `Param1` … `Param5` | `missiles.txt` | the parameters of the missile. The formula of the screen of Abyss reads the first one of `abysscenter` |
| `HitShift`, `SrcDamage`, `MinDamage`…, `MaxDamage`…, `EType`, `EMin`…, `EMax`…, `EDmgSymPerCalc`, `ELen`… | `missiles.txt` | the damage of the missile: see [Damage of a missile](../functional/calculation-engine.md#damage-of-a-missile) |
| `id`, `Key`, `enUS`, `frFR` | `strings/*.json` | identifier of the text in the game, its key, the English and French texts |

### Format of the `.txt` files

- All `.txt` files are tab-separated, with CRLF line endings.
- They are read by `TxtTable` (`backend/crates/d2r-game-data/src/txt_table.rs`):
  - BOM and `\r` removed;
  - header case-insensitive;
  - **blank lines ignored**;
  - cells trimmed.
- The `donnees/` folders are `-text` in `backend/.gitattributes`. So git keeps their bytes as they are: it commits the line endings of a file exactly as you write them.

## How an item is stored in a save

Why some game additions break the reading and others do not.

An item of a `.d2s` / `.d2i` is a run of bits. The file does not write the widths of its fields. So the reader must already know what it reads to find where a field ends. `read_item` (`backend/crates/d2r-save/src/item.rs`) reads one item, in this order:

1. 32 bits of flags (ethereal, socketed, runeword, personalized, compact…).
2. The format and the position, then the **code of the base** (`cap` Cap, `amu` Amulet…).
   - The code is Huffman-coded.
   - Its 4 characters take 2 to 9 bits each, from a fixed table of the game (`CODES` in `backend/crates/d2r-save/src/huffman.rs`).
   - A space completes a 3-letter code.
3. For a complete item: the number of socketed items, the game identifier (32 bits), the item level, the **quality**.
4. Depending on the quality, a **number**:
   - superior or inferior row (3 bits);
   - magic prefix and suffix (11 bits each);
   - **set item** (12 bits);
   - **unique** (12 bits);
   - rare or crafted affixes;
   - for a runeword, its **runeword** number (16 bits).
5. Fields that depend on the **base**, found in `armor.txt` / `weapons.txt` / `misc.txt` of the codec:
   - defense for an armor;
   - durability;
   - quantity for a stackable item;
   - sockets.

   Their widths are those of the matching stats of `itemstatcost.txt`.
6. The **list of stats**, until the identifier 511. Each stat is:
   - a 9-bit identifier;
   - its parameter (layer) on `Save Param Bits`;
   - its value on `Save Bits` (minus `Save Add`);
   - for a few stats, the values of their **paired stats**, saved without identifier: 17 → 18, 48 → 49, 50 → 51, 52 → 53, 54 → 55 and 56, 57 → 58 and 59 (`paired_stats`, `item.rs`).

```mermaid
flowchart LR
  F[32 bits of flags] --> P[format, position, base code]
  P --> C[sockets count, game id, item level, quality]
  C --> Q[number of the quality: affixes, set item, unique, runeword]
  Q --> B[fields of the base: defense, durability, quantity, sockets]
  B --> S[stats until 511]
```

So:

| What changes | Depends on | Effect |
|---|---|---|
| A new unique, set item, set or runeword | **independent of the format** | It is only a number (12 or 16 bits) in the item. The reading goes on even when the number is unknown. The tables of `d2r-game-data` only give its name, set bonuses and requirements. |
| New combinations or values of existing stats | **independent of the format** | They are data of the item. |
| A new base code | **the codec tables** | The reader does not know which fields follow nor their widths. |
| A new stat, or a stat whose width changed | **the codec tables** | The reader does not know how many bits its value takes. |
| The layout itself (sections, header, new per-item fields) | **the format** | Needs code: [new-save-format.md](new-save-format.md). |

When a codec table is missing a base or a stat:

- the reading cannot go on;
- the item list that holds the item and the lists after it are lost;
- the lists read before it are kept;
- in a shared stash, only that tab's list is lost: `read_d2i` reads each tab on its own;
- updating `donnees/codec/` is enough, with no code change, unless the new stat is saved with paired stats (see [Case 2](#case-2-new-base-or-new-stat-of-a-known-kind)).

The format is the version at offset 4 of the file (97 to 105). It changes only when Blizzard changes the layout. That comes with major patches rather than content additions. Such a change needs code (`CodecTables::for_version` of `d2r-game-data`, `character.rs` / `stash.rs` of `d2r-save`).

The width of a stat in an **item** is `Save Bits` (with `Save Add` and `Save Param Bits`). `CSvBits` is its width in a different place: the **character's statistics** section of a `.d2s`. `read_stats` of `character.rs` reads that section.

## What a patch changes and how it shows today

What the application reads from a save, and what it takes from the embedded tables:

- **The rolled values of each item come from the save.** Each property is saved as a stat identifier and its value. So are the rolled defense, the runeword stats, the own set bonuses, the sockets, ethereal… So two copies of an item from before and after a patch each show their own values.
- **The tables give what every item of a kind shares**: names, property texts, requirements, base damage of weapons, whole-set bonuses, mercenary statistics. They come from the embedded game version. The game does the same: it recomputes them from its current tables.
- A patch only needs work when it adds something the embedded tables do not know.

How each case shows today (read from the code):

| What the patch changes | What the application does | How it shows |
|---|---|---|
| **New save format version** (106 or later) | Read with the tables of `105/` (details below) | Depends on what moved (details below) |
| **New item base** (code unknown to `armor.txt` / `weapons.txt` / `misc.txt` of the codec) | `UnknownItem`; the item list that holds it fails, with the lists after it (details below) | Error of the file in the Scans tab ("Item 'xyz' unreadable (bit …): Unknown item: 'xyz'"); the other saves are read ([`EF-SCAN-03`](../functional/functional-specification.md#ef-scan-03)) |
| **New stat** (identifier unknown to `itemstatcost.txt` of the codec), or a stat whose item width (`Save Bits`, `Save Add`, `Save Param Bits`) changed | `UnknownStat`, or a misalignment that fails a little further; the item list fails as above | Error of the file ("Item '…' unreadable (bit …): Unknown stat: 512") |
| **New unique, set item, set or runeword** (row unknown to the tables of `d2r-game-data`) | No error; the item is named by its base | Wrong name (the base's), no set bonuses for an unknown set, required level from the base only, image of the base |
| **New stat with a known description function, but its string key missing** from `strings/` | The key is shown instead of the text | A property line showing the raw key (`ModStr9z`) |
| **New stat without description** (`descfunc` empty or 0) | No line | Nothing on the card (like the game) |
| **New description function** (a `descfunc` the describer does not know) | Falls into the default arm: the text formatted with the value, followed by `descstr2` | A line that may be wrong: the value where the text has a `%d`, no value if the text has no `%`, no skill, class or monster name |
| **Changed values in a table** (requirement, set bonus, mercenary) | The embedded values are used | The card or the statistics show the values of the old version until the table is updated |
| **New image** (a new base, unique or set item, or a unique or set item given its own image) | The front end chooses the image from its own folders | No error: a generic image until the image is added |

### Details by case

**New save format version** (106 or later). It is not refused:

- `read_d2s` refuses only a version below 97.
- `CodecTables::for_version` reads every version from 104 on with the tables of `donnees/codec/105/` (98 and below: `97/`, 99 to 103: `99/`).
- If the layout did not change, the save reads normally.
- If a section moved, its marker is not found: the save is unreadable (`MissingSection`).
- If the item format changed, the item list fails (`item_error`, the error of the item lists of a character).
- **Limit**: every header field is read before the `Woo!` marker (the start of the quests section) is checked.
  - A field that changes width shifts the marker and is caught (`MissingSection`).
  - Only a field that moves without changing the total size is read wrongly without an error ([new-save-format.md](new-save-format.md)).
  - Check the character's name, class, level and statistics against the game.

**New item base**:

- `CodecTables::item` (`d2r-game-data/src/save_codec.rs`) gives the base of a code, or nothing when the tables do not have it.
- `base_of` (`d2r-save/src/codec_tables.rs`) calls it. It turns a missing base into `UnknownItem`.
- `read_compact` of `item.rs` calls `base_of`. `read_compact` reads the rest of an item after its flags.
- The reader cannot align the bits of the following items either. So the item list that holds it fails, with the lists after it.
- `character.rs` reads these lists with `read_item_list` (one list) and `read_items` (every list of a character). The order is: inventory, then corpses, mercenary, golem.
- The lists read before are kept. In a shared stash, only that tab's list is lost.
- The message is `error.read.unknownItem` wrapped in `error.read.unreadableItem` (keys of the backend translations).

**New stat**: `stat_of` (`d2r-save/src/codec_tables.rs`) gives the widths of a stat. It returns `UnknownStat` when the codec tables do not have it. Its callers:

| Caller | File | Stats asked | An unknown stat |
|---|---|---|---|
| `read_stats` | `item.rs` | the stats of the list of an item, and their paired stats | the item list fails |
| `read_stats` | `character.rs` | the stats of the character's statistics section | the whole file is unreadable |
| `read_complete` | `item.rs` | the defense and the number of sockets | the item list fails |
| `read_durability` | `item.rs` | the maximum durability and the durability | the item list fails |
| `read_compact` | `item.rs` | the quest difficulty | the item list fails |

A new stat reaches the two `read_stats` only. The other callers ask for stats fixed in the code. They fail only if a table loses one of these stats.

**New unique, set item, set or runeword**:

- `own_name` (`describe/name.rs`) gives the name that comes from the runeword or the quality. It finds no row, so the item keeps the name of its base.
- Its properties are shown from the save.
- `uniqueId` / `setItemId` of its `DescribedItem` are `null`.

**String key missing**: `ItemDescriber::text` (the text of a key in a language) returns the key itself when the string table does not have it. Where: `describe/item_describer.rs`, and `string_table.rs`, `StringTable::get`. For a word of a magic or rare name, `affix_entry` (`describe/name.rs`) then searches `monsters.json`, `npcs.json` and `objects.json`. The key is shown only when none of these files has it.

**Stat without description**: `stat_text` (`describe/stat.rs`, the text of one stat) gives no line.

**New description function**: it falls into the default arm of `describe` (`describe/stat.rs`, which builds the text of a stat from its function).

**New image**: the front end chooses the image in `frontend/src/itemIcons.ts` and `itemTypeIcons.ts`.

- A unique or set item without an entry in `assets/uniques/index.json` takes the image of its base.
- A base code without an image in `assets/bases/` (`index.json`) gets the pictogram of its category (`itemTypeIcons.ts`).

### What a patch does not change

- **The identifier of an item** is the game's own identifier, saved with the item (Backlog task TASK-49). So an item keeps its id across a patch.
- Its favourite lists (`favourites/`) and its place in the move buffer (`move-buffer-<mode>.json`) reference it by that id: they stay valid.
- A favourite entry also keeps a snapshot of the item's name and image. The snapshot is taken when the entry is added, then refreshed after each scan. So an item made unreadable by a patch still shows in its lists as "Not found", with its last known place.

## General procedure after a patch

These steps apply to every case of the [table](#impact-of-a-game-change-by-layer). The case procedures add their own steps between 5 and 7.

```mermaid
flowchart LR
  A[1 Spot] --> B[2 Copy] --> C[3 Get tables] --> D[4 Compare] --> E[5 Branch, test first] --> F[6 Replace] --> G[7 Tests, golden files] --> H[8 Run on copy] --> I[9 Documents]
```

1. **Spot the problem**.
   1. The Scans tab lists the unreadable files with their reason (unknown item code, unknown stat, missing section, end of file). So does the log (`logs/d2r-save-manager.log` of the data folder).
   2. Note the save version: 4 bytes at offset 4 of the `.d2s`, little-endian.

      ```bash
      od -An -tu4 -j4 -N4 <file>.d2s
      ```

   3. Note the game version.
   4. Pick the case with the [symptom table](#which-case-you-are-in).
2. **Work on a copy**, never on the real saves (see [Running without touching the real saves](../development/development.md#running-without-touching-the-real-saves) and `CLAUDE.md`).
   1. Copy the saves that fail, and a save made with the new version, to a temporary folder.
   2. A save that should become a reference save (`backend/testdata/saves/`) is committed only with the user's approval.
3. **Get the new tables** from the installed game, with [Extracting the data of the game](game-data-extraction.md). The other [sources](#sources-of-the-game-tables), D2ItemToolkit and d2data, serve when the game is not installed.
   1. Take them for the game version of the patch, into a temporary folder outside the repository.
   2. Note the commit of each source.
4. **Compare** the new tables with the embedded ones, on the columns the application reads ([Where each table is read](#where-each-table-is-read)). The extraction writes this comparison for every file ([how to read it](game-data-extraction.md#reading-the-comparison)). For a table of another source, see [below](#comparing-a-new-table-with-the-embedded-one).
   1. For d2data, the script that applies it on a game file prints every cell it changes. Its output is the comparison ([Applying d2data on a game file](#applying-d2data-on-a-game-file)).
   2. Compare each kind of game with its own source ([Tables of each kind of game](#tables-of-each-kind-of-game)).
   3. Report every difference to the user before replacing anything: rows added, changed, removed or moved, widths changed.
5. **Branch and test first**.
   1. The work goes on a feature branch `feature/<short-name>` created from `main` (CLAUDE.md, "One branch per feature").
   2. It follows strict TDD: for data, first the test that asserts the new value (red with the old table), then the new table (green).
6. **Replace the files**, keeping their format exactly ([conversion](#converting-the-source-data)):
   - same columns;
   - same order of rows;
   - tab-separated, CRLF for `.txt`;
   - compact JSON for the strings.
7. **Tests and golden files**.
   1. Run the [full checks](#running-the-tests).
   2. Regenerate the golden files when the output changes on purpose, and review the diff line by line ([Golden files](#golden-files)).
8. **Run on the copy** and compare with the game ([Checks](#checks)).
9. **Documents**: [Documents to update](#documents-to-update), then the merge into `main` and, on request, a release.

### Converting the source data

There are three kinds of source data.

**Whole game files** (codec tables, `uniqueitems.txt`, `setitems.txt`, `sets.txt`, `runes.txt`, the affix tables, `skills.txt`…):

1. Copy the new file as it is.
2. If the source gives it with LF endings, convert it to CRLF: `sed 's/$/\r/'` on a file that has no `\r`, or `unix2dos`.
3. Check with `file <name>.txt`: it must say "with CRLF line terminators".
4. Do not sort, filter or reformat rows: several tables are keyed by row position.

**d2data JSON** (`gems.json`, `properties.json`, `experience.json`):

- Each file is an object whose values are the rows.
- Each row is an object column → value, with a `lineNumber`.
- To convert:
  1. Write the header with the columns the embedded file has (its first line).
  2. Write one line per row, in `lineNumber` order. Each cell is the value of that column (`0` stays `0`, an absent key gives an empty cell). Cells are joined by tabs, and the line ends with CRLF.
  3. Diff the result with the embedded file. The rows the patch did not touch must come out identical. Only then trust the result.
- A sketch (Python, on files in a temporary folder):

  ```python
  import json, sys
  rows = json.load(open(sys.argv[1], encoding='utf-8'))          # e.g. gems.json of d2data
  header = open(sys.argv[2], encoding='utf-8').readline().rstrip('\r\n').split('\t')  # embedded gems.txt
  rows = sorted(rows.values(), key=lambda row: row['lineNumber'])
  with open(sys.argv[3], 'w', encoding='utf-8', newline='') as out:
      out.write('\t'.join(header) + '\r\n')
      for row in rows:
          out.write('\t'.join(str(row.get(column, '')) for column in header) + '\r\n')
  ```

**d2data values on a game file** (the tables of Reign of the Warlock): see [below](#applying-d2data-on-a-game-file).

**D2ItemToolkit strings** (`data/d2r/strings/<file>.json`):

- Keep, for each entry, only `id`, `Key`, `enUS`, `frFR`, in this order.
- Write them as compact UTF-8 JSON, without BOM and without a final line feed:

  ```python
  json.dump([{k: e.get(k) for k in ('id', 'Key', 'enUS', 'frFR')} for e in entries], out, ensure_ascii=False, separators=(',', ':'))
  ```

- `quests.json` and `levels.json` keep only the quest titles and waypoint areas (see the sources above).

### Applying d2data on a game file

d2data gives the tables as JSON. The tables of Reign of the Warlock are the game files of D2ItemToolkit with the values of d2data applied on them. The script below rewrites only the cells whose value differs. The file keeps its rows, its columns, its separator rows, its order, its line endings.

How a d2data row is matched to a line of the file:

| The JSON has | Matched by |
|---|---|
| a `lineNumber` in each row (most tables) | `lineNumber`, 0 being the first line after the header |
| no `lineNumber` (`magicprefix`, `magicsuffix`, `automagic`, `hireling`, `rareprefix`, `raresuffix`, `lowqualityitems`) | its numeric key: the same position |
| as many rows as the file, with holes in `lineNumber` (`gems`, `properties`, converted earlier without their separator row) | the rank of `lineNumber` |

The pitfalls of d2data the script handles:

| Pitfall | Example | What the script does |
|---|---|---|
| The separator rows are missing from the JSON. In a table read by position, the key keeps a hole there | `magicprefix` key 118 (`Expansion`), `magicsuffix` 114 | keeps the line as it is |
| A cell left empty by the game is left out of the JSON | a property the patch removed | empties the cell |
| Some text values are lost: the JSON leaves the cell out | `magicprefix` row 153 `Name` = `Null`; `skills` `skill` = `Map`, `skilldesc` = `map`; `itemtypes` `ItemType` = `None`; `skills` `range` and `pettype` = `none` | keeps the cell when its value is `none`, `null` or `map` (any case), and lists it |
| A column is never given | `*eol`, a column empty in every row | keeps its cells |
| Fields added by d2data | `lineNumber`, `multiply`, `add`, `expansion` | ignores them. A column of the file with one of these names (`multiply` and `add` of the affix tables) keeps its cells |
| Dictionary keys | `runes` by `*Rune Name`, `sets` and `setitems` by `index`, `itemstatcost` by `Stat` | matches by `lineNumber`, never by key |
| A list of names | `lowqualityitems.json` maps the position to the name | reads the value as `Name` |

The script stops in two cases:

- a d2data row lands beyond the end of the file;
- a line matches less than half of its d2data row (a shifted match).

1. Save the script as `apply_d2data.py` in a temporary folder outside the repository:

   ```python
   """apply_d2data.py TXT JSON OUT: write TXT with the values of a d2data JSON table applied on it.

   The embedded file keeps its rows, its columns, its separators, its order, its line endings:
   only the cells whose value differs from d2data are rewritten. A d2data row is matched to a
   line of TXT by its `lineNumber` (0 = first line after the header) or, for the tables without
   it, by its numeric key (the same position). Prints what it changed and what it kept.

   Known pitfalls of d2data, handled here:
   - separator rows (`Expansion`...) are missing from the JSON: their lines are kept untouched;
   - d2data leaves out an empty cell: a cell the JSON leaves out is emptied, except the text values
     d2data loses (`Null`, `Map`, `none`), which are kept and listed;
   - a column d2data never gives (`*eol`, or a column empty in every row) keeps its cells;
   - d2data adds fields (`lineNumber`, `multiply`, `add`, `expansion`): ignored, never written
     (a column of the file with one of these names keeps its cells);
   - `lowqualityitems.json` maps the position to the name only.
   """
   import json
   import sys

   ADDED = {'lineNumber', 'multiply', 'add', 'expansion'}
   # text values d2data turns into nothing: a cell holding one of them is kept when the JSON leaves it out
   LOST = {'none', 'null', 'map'}


   def norm(value):
       text = '' if value is None else str(value).strip()
       try:
           number = float(text)
           return str(int(number)) if number == int(number) else repr(number)
       except (ValueError, OverflowError):
           return text


   def fmt(value):
       if isinstance(value, bool):
           return '1' if value else '0'
       if isinstance(value, float) and value == int(value):
           return str(int(value))
       return str(value)


   def main(txt_path, json_path, out_path):
       raw = open(txt_path, 'rb').read().decode('utf-8')
       eol = '\r\n' if '\r\n' in raw else '\n'
       lines = raw.split(eol)
       final = lines[-1] == ''
       if final:
           lines = lines[:-1]
       header = lines[0].split('\t')
       data = json.load(open(json_path, encoding='utf-8'))
       rows = {}
       for key, value in data.items():
           if isinstance(value, str):
               value = {'Name': value}
           position = value.get('lineNumber', key)
           rows[int(position)] = value
       if len(rows) == len(lines) - 1 and set(rows) != set(range(len(rows))):
           # a file converted earlier without the separator rows (gems, properties): match by rank
           print('   matched by the rank of lineNumber (the file has no separator row)')
           rows = dict(enumerate(rows[p] for p in sorted(rows)))
       first = {}
       for index, name in enumerate(header):
           first.setdefault(name, index)
       duplicates = sorted({n for i, n in enumerate(header) if first[n] != i and n})
       json_columns = set().union(*(set(r) for r in rows.values())) - ADDED
       print(f'== {txt_path.split("/")[-1]}: {len(lines) - 1} lines, {len(rows)} d2data rows')
       if duplicates:
           print('   duplicate header names (first one written):', duplicates)
       absent = [n for n in first if n and n not in json_columns]
       if absent:
           print('   columns d2data does not give (kept):', absent)
       extra = sorted(json_columns - set(header))
       if extra:
           print('   d2data columns not in the file (ignored):', extra)
       unmatched = sorted(p for p in rows if p < 0 or p >= len(lines) - 1)
       if unmatched:
           sys.exit(f'   d2data rows beyond the file: {unmatched}')
       out = [lines[0]]
       changed = 0
       for position, line in enumerate(lines[1:]):
           row = rows.get(position)
           if row is None:
               print(f'   line {position + 1} kept (no d2data row): {line[:60]!r}')
               out.append(line)
               continue
           cells = line.split('\t')
           same = sum(1 for n, i in first.items() if n in row and i < len(cells)
                      and norm(cells[i]) == norm(row[n]))
           if same * 2 < sum(1 for n in first if n in row):
               sys.exit(f'   line {position + 1} does not match its d2data row: {line[:60]!r}')
           for name, index in first.items():
               cell = cells[index] if index < len(cells) else ''
               if name in row:
                   value = fmt(row[name])
                   if norm(value) != norm(cell):
                       while len(cells) <= index:
                           cells.append('')
                       print(f'   changed line {position + 1} [{cells[0]}] {name}: {cell!r} -> {value!r}')
                       cells[index] = value
                       changed += 1
               elif name and cell.strip() and name in json_columns:
                   if cell.strip().lower() in LOST:
                       print(f'   kept line {position + 1} [{cells[0]}] {name}: {cell!r} (a value d2data loses)')
                   else:
                       print(f'   emptied line {position + 1} [{cells[0]}] {name}: {cell!r} (left out by d2data)')
                       cells[index] = ''
                       changed += 1
           out.append('\t'.join(cells))
       print(f'   {changed} cells changed')
       with open(out_path, 'wb') as handle:
           handle.write((eol.join(out) + (eol if final else '')).encode('utf-8'))


   if __name__ == '__main__':
       main(*sys.argv[1:4])
   ```

2. Get the JSON of each table, at the commit of d2data you take, into a temporary folder:

   ```bash
   ~/.local/opt/gh/bin/gh api "repos/blizzhackers/d2data/contents/json/<table>.json?ref=<commit>" --jq .content | base64 -d > json/<table>.json
   ```

   A file over 1 MB needs the `git/blobs` API: `gh api "repos/blizzhackers/d2data/git/blobs/<sha>" --jq .content | base64 -d`.
3. Run it on each table of Reign of the Warlock, from the embedded file to a new file:

   ```bash
   R=backend/crates/d2r-game-data/donnees/excel/reign-of-the-warlock
   python3 -I apply_d2data.py $R/uniqueitems.txt json/uniqueitems.json new/uniqueitems.txt
   python3 -I apply_d2data.py backend/crates/d2r-game-data/donnees/codec/105/weapons.txt json/weapons.json new/weapons.txt
   ```

4. Read the output.
   - Each `changed` or `emptied` line is a cell the patch changed.
   - Each `kept` line is a value d2data loses.
   - Every change must be explained by the patch notes, or be on a column the application does not read.
5. Copy the new files over the embedded ones. Check with `git diff --stat` that only the changed lines moved. A whole file changed means wrong line endings.
6. For the Expansion tables that D2ItemToolkit `base/` does not have, run the same script with `json/base/<table>.json` on a copy of the file of Reign of the Warlock.

### Comparing a new table with the embedded one

For the files taken from the installed game, `tools/game-data/compare.sh` does this for every table at once: see [Reading the comparison](game-data-extraction.md#reading-the-comparison). The script below compares one table of any source.

1. Save this script as `compare_table.py` in a temporary folder outside the repository:

   ```python
   """compare_table.py OLD NEW KEY [COLUMNS]: the rows added, removed and changed between two tables.

   KEY: the column that identifies a row ("*ID", "code", "index"), or "#" for the row position.
   COLUMNS: the columns to compare, separated by commas; every column when left out.
   Column names are read regardless of case, as the application does."""
   import sys

   def load(path):
       lines = open(path, encoding='utf-8-sig').read().replace('\r', '').split('\n')
       header = [name.strip().lower() for name in lines[0].split('\t')]
       return header, [(position, [cell.strip() for cell in line.split('\t')])
                       for position, line in enumerate(lines[1:], 1) if line.strip()]

   def filled(names, cells):
       return ', '.join(f'{name}={cell}' for name, cell in zip(names, cells) if cell)

   def column(header, name, path):
       if name.strip().lower() not in header:
           sys.exit(f'{path} has no column "{name}"; it has: {", ".join(header)}')
       return header.index(name.strip().lower())

   def keyed(path, key, names):
       """The cells of each row by its key; a key met again, or missing, is numbered."""
       header, rows = load(path)
       at = [column(header, name, path) for name in names]
       key_at = None if key == '#' else column(header, key, path)
       seen, result = {}, {}
       for position, row in rows:
           cell = lambda i: row[i] if i < len(row) else ''
           name = f'row {position}' if key_at is None else cell(key_at) or f'(no {key}) {cell(0)}'
           seen[name] = seen.get(name, 0) + 1
           result[name if seen[name] == 1 else f'{name} #{seen[name]}'] = [cell(i) for i in at]
       assert len(result) == len(rows), 'a row was lost'
       return result

   old_path, new_path, key = sys.argv[1:4]
   old_header, new_header = load(old_path)[0], load(new_path)[0]
   for name in [n for n in old_header if n not in new_header]: print('column removed', name)
   for name in [n for n in new_header if n not in old_header]: print('column added', name)
   names = sys.argv[4].split(',') if len(sys.argv) > 4 else [n for n in old_header if n and n in new_header]
   old, new = keyed(old_path, key, names), keyed(new_path, key, names)
   for k in old:
       if k not in new: print('removed', k, '|', filled(names, old[k]))
   for k in new:
       if k not in old: print('added', k, '|', filled(names, new[k]))
   for k in old:
       for name, before, after in zip(names, old[k], new.get(k, old[k])):
           if before != after: print('changed', k, name, before or '(empty)', '->', after or '(empty)')
   print(f'{len(old)} rows before, {len(new)} rows after')
   ```

2. Run it on each table, with the key of the table:

   ```bash
   E=backend/crates/d2r-game-data/donnees/excel/reign-of-the-warlock   # or excel/expansion
   python3 compare_table.py $E/uniqueitems.txt new/uniqueitems.txt '*ID'                # every column
   python3 compare_table.py $E/uniqueitems.txt new/uniqueitems.txt '*ID' 'index,code,lvl req'
   python3 compare_table.py $E/magicprefix.txt new/magicprefix.txt '#'                  # by row position
   ```

3. Read the output:
   - the last line gives the number of rows of both files;
   - a row without a key (the `Expansion` separators of `uniqueitems.txt` and `setitems.txt`) is compared too, under `(no *ID)` and its first cell;
   - a column the file does not have stops the script, with the list of those it has.
4. For a table keyed by row position, every old row must still be at the same position. A row inserted in the middle shows as a `changed` line for every row after it, and shifts every saved id.

### Comparing with d2data

The embedded tables were compared with two references, checked on 2026-12-20:

- d2data, commit `85b25c06`;
- the raw game tables of build 3.4.95032 (pinkufairy/D2R-Excel, commit `7871977d`). The repository has no licence. It serves to compare only: nothing embedded comes from it.

| Tables | Result |
|---|---|
| the 22 tables of Reign of the Warlock, against d2data `json/` | equal on every cell d2data gives, except the values it loses (above) |
| the 22 tables of Reign of the Warlock, against the raw tables of 3.4.95032 | equal on every cell, except the separator row that `gems.txt` and `properties.txt` do not have |
| the tables of the Expansion from D2ItemToolkit `base/` | equal to the raw tables of `base/` on every cell |
| the six tables of the Expansion made from Reign of the Warlock | equal to d2data `json/base/` on every cell it gives |

On the columns the application reads, the patches 3.3 and 3.4 changed:

- the required level of two uniques;
- the full bonuses of two sets;
- the element of two skills.

The details are in [Tables of each kind of game](#tables-of-each-kind-of-game). The bonuses of the sets reach the statistics of the wearer (all skills, run and walk speed, hit recovery), not its strength nor its dexterity (see `calculation-engine.md`, "Active items").

The other changes of these patches are on columns the application does not read:

- the properties of 25 uniques and of 6 set items (an item gets them from the save);
- the runeword Eternity;
- the texts of the Warlock's skills;
- the columns of the merchants in `weapons.txt` for the Dagger, the Dirk, the Kriss and the Blade. Each merchant (Akara, Drognan, Cain, Ormus, Jamella, Malah) has five columns:
  - `<merchant>Min` and `<merchant>Max`: how many of the weapon he offers;
  - `<merchant>MagicMin` and `<merchant>MagicMax`: how many magic ones;
  - `<merchant>MagicLvl`;
- the ladder seasons (`firstLadderSeason`, `lastLadderSeason`). They give the window in which an item drops, empty for no limit.

## Case 1: content in existing categories

A new unique, set item, set, runeword, magic or rare affix, or changed values or strings, for bases, stats and types the application already knows. **Data only**: no Rust or TypeScript code, no API change.

### Backend

1. **Tests first** (red): in the `#[cfg(test)] mod tests` of the reader, extend the test that checks the game tables with the new row, as the reader returns it. A file of this table is in `src/` of `d2r-core`, unless its cell names another place. The cell of a file in `src/` of `d2r-game-data` names that crate.

   | New content | Test | File | What it checks |
   |---|---|---|---|
   | a unique | `uniques_of_the_game` | `uniques_and_sets.rs` (`d2r-game-data`) | `UniquesAndSets::game(<kind>).unique(<*ID>)` has the new `name_key`, `code`, `level_req`, `carry_group`, `properties` |
   | a set item or a set | `sets_of_the_game`, `bonuses_of_the_sets_of_the_game` | `uniques_and_sets.rs` (`d2r-game-data`) | `set_item(<*ID>)` (with its `properties` and `own_bonuses`), `set_members("<set index>")`, `set_bonuses("<set index>")` |
   | a unique or a set item, a changed `prop…` or `aprop…` | `the_rows_of_the_game_that_have_a_property` | `uniques_and_sets.rs` (`d2r-game-data`) | the number of rows with a property, and of set items with an own set bonus |
   | a property code of a unique or a set item | `the_codes_of_the_game_that_properties_txt_does_not_have_are_kept` | `uniques_and_sets.rs` (`d2r-game-data`) | the exact list of the codes missing from `properties.txt` |
   | a skill named by a unique item, a set item or a runeword | `every_skill_name_of_the_game_gives_its_skill` | `uniques_and_sets.rs` (`d2r-game-data`) | every name is in `skills.txt`, whatever the case |
   | a runeword | `runewords_of_the_game` | `runewords.rs` (`d2r-game-data`) | `Runewords::game(<kind>).runeword(<string id>)` gives the new `name_key` |
   | a changed `T1Code…` of a runeword | `the_properties_of_runewords_of_the_game` | `runewords.rs` (`d2r-game-data`) | in both kinds of game: `hp/lvl` of Fortitude, `aura` and `oskill` of Insight, and no property for Armageddon. It checks no other property. For a new case, add an assertion on `runeword(<string id>)` with the code, the parameter, the minimum and the maximum of the property |
   | a property code of a runeword | `every_runeword_is_classified` | `properties/ranges.rs` (`d2r-game-data`) | only the number of codes missing from `properties.txt` (`unknown`). See [below](#unknown-code-of-a-runeword) |
   | a unique, a set item, a rune or a runeword, a changed `disableChronicle` or `complete`, a changed `quest` of the base of a unique or a set item | `the_catalogue_of_reign_of_the_warlock_counts_409_uniques_135_set_items_33_runes_and_99_runewords` and `the_catalogue_of_the_expansion_counts_385_uniques_127_set_items_33_runes_and_94_runewords` (rename them with the new counts), `the_catalogue_of_the_tables_leaves_out_the_quest_items_and_what_the_chronicle_leaves_out_but_the_twelve_charms` | `collection_catalogue/tests.rs` | the counts of the catalogues of the collection, and the exact rows left out; then follow [Keeping the lists of what only exists in one kind of game](collection-kind-only-lists.md) |
   | a unique on a weapon or armour base, a changed `type`, `UICategory` or tier of such a base | `the_wall_has_four_categories_and_the_uniques_three_families_split_by_type_then_tier` | `backend/crates/d2r-app/src/collection/collection_service/view_tests.rs` (outside `d2r-core`) | the types of each family of the wall of the collection and the totals of each tier, in both kinds of game; `every_weapon_and_armour_of_the_game_has_a_ui_category_the_strings_name` (`d2r-game-data/src/codec_tables.rs`) checks that every weapon and armour type keeps a `UICategory` with a label |
   | an affix | the tests of `affixes.rs` | `affixes.rs` (`d2r-game-data`) | `magic_prefix_key(<row>)`, `rare_affix_key(<n>)`… |
   | a magic prefix or suffix (`magicprefix.txt`, `magicsuffix.txt`) | `every_magic_affix_of_the_game_has_a_text_in_english_and_in_french` | `describe/name.rs` | every key has a text in English and in French. Update its two numbers of rows (prefixes, suffixes) when the tables have new rows |
   | a word of a rare name (`rareprefix.txt`, `raresuffix.txt`) | `every_rare_affix_of_the_game_has_a_text_in_english_and_in_french` | `describe/name.rs` | every word has a text in English and in French. Update its number of words when the tables have new rows |
   | a gem or rune bonus | the tests of `gems.rs` | `gems.rs` (`d2r-game-data`) | |
   | a property code | the tests of `properties.rs` | `properties.rs` (`d2r-game-data`) | |
   | a unique or a set item, a changed range of one | `every_unique_item_is_classified`, `every_set_item_is_classified` | `properties/ranges.rs` (`d2r-game-data`) | the number of items, of values with a range and of unknown property codes, in each kind of game |
   | a unique or a set item, a changed property of one | `every_property_of_the_unique_items_is_described_or_counted`, `every_property_of_the_set_items_is_described_or_counted` | `backend/crates/d2r-core/tests/described_properties.rs` (outside `src/`) | in each kind of game, the number of properties of each effect and the properties that are not described. See [below](#property-that-cannot-be-described) |
   | a runeword, a changed range of one | `every_runeword_is_classified` | `properties/ranges.rs` (`d2r-game-data`) | the same numbers, for the rows of `runes.txt` |
   | a unique item, a set item or a runeword, a changed range of one | `the_rolls_of_the_game_are_read_as_the_item_saves_them` | `describe/rolls.rs` | the number of values with a range saved on a stat, in each kind of game. The sockets are left out. It also checks the rules under this table |
   | a unique or a set item, a changed `prop…`, `par…`, `min…` or `max…` | `every_unique_and_set_item_is_described` | `backend/crates/d2r-core/tests/table_rows_of_the_game.rs` (outside `src/`) | the number of lines, of ranges and of properties without line, in each kind of game. When the code is known but not the value (`unknown_value`), the property must be a skill cast at the level 0 |
   | an own set bonus of a set item | `every_own_bonus_of_a_set_item_is_described` | the same file | each bonus gives one line. The number of bonuses, in each kind of game |
   | a unique or a set item of the reference saves, a changed `prop…`, `par…`, `min…` or `max…` (not the own set bonuses) | `the_items_of_the_reference_saves_have_the_lines_of_their_rows` | `backend/crates/d2r-core/tests/table_rows_reference_saves.rs` (outside `src/`) | the exact list of the items whose saved fixed values are not those of their row. These values are those of the row of the Expansion. An item made before the patch can enter this list |
   | a function of `properties.txt` (`func1` to `func7`) that no item used before | the same tests | `properties.rs` (`d2r-game-data`), `describe/table_rows.rs` | `STAT_FUNCTIONS` of `properties.rs` or `OTHER_FUNCTIONS` of `describe/table_rows.rs` must list the function. Otherwise the property is `WithoutLine::UnknownValue` |
   | a unique or a set item with a range of sockets, a changed `gemsockets` of its base | `every_base_of_the_game_takes_more_than_the_lowest_number_of_sockets` | `describe/rolls.rs` | for every unique and set item with such a range, the minimum is below what the base takes. Then the exact list of the items whose table gives more sockets than the base takes |
   | the same, a changed `lvl` of the row, a changed `MaxSockets…` of the type of the base | `the_type_of_a_base_never_takes_less_than_the_highest_number_of_sockets_shown` | `describe/rolls.rs` | the type of the base takes at least the maximum shown, at the level of the row. It also checks the number of these ranges |
   | a unique or a set item, a changed base of one | `every_unique_and_set_item_of_the_catalogue_has_a_base_part` | `backend/crates/d2r-core/tests/reference_base.rs` (outside `src/`) | in each kind of game, the number of items described from the tables. Then how many have a set, a defense, a damage, a class, a durability |
   | a property `ease` or `levelreq` of a unique or a set item | `no_unique_nor_set_item_has_a_requirement_percent_in_a_range_nor_a_required_level_property` | same file | no unique nor set item has an `ease` with a range, nor a `levelreq`. See [Base of an item described from the tables](../functional/business-rules.md#base-of-an-item-described-from-the-tables) |
   | a changed row or base of an item of the reference saves | `the_base_part_of_an_owned_item_agrees_with_its_description` | same file | the saved item and its row agree. An item made with the old row becomes an exception of the test |
   | a unique or a set item, a bonus of a set, a changed `add func` | `every_unique_and_set_item_of_the_catalogue_is_described`, `every_unique_and_set_item_of_the_tables_is_described`, `the_two_set_items_without_a_list_show_their_own_bonuses_among_their_properties` | `backend/crates/d2r-core/tests/reference_items.rs` (outside `src/`) | in each kind of game, the number of lines, of groups of bonuses and of properties not described. Then the list of the items whose own bonuses have an empty `add func`. Then every property line of these items |
   | a changed row of an item of the reference saves | `the_items_left_out_by_the_rows_have_the_lines_of_their_reference_description`, `the_own_bonuses_of_a_set_item_are_the_lists_its_copy_saves` | `backend/crates/d2r-core/tests/table_rows_reference_saves.rs` (outside `src/`) | the lines and the own set bonuses of the saved items. An item made with the old row enters the list of the exceptions |
   | a string | the tests of `string_table.rs` | `string_table.rs` (`d2r-game-data`) | `StringTable::game().get("<Key>", Language::Fr)` |
   | a name as the describer gives it, when the new row makes a better example | `a_unique_is_named_by_its_row`, `a_set_item_is_named_by_its_row` | `describe/name.rs` | |

   The test `the_rolls_of_the_game_are_read_as_the_item_saves_them` checks five rules on each value with a range saved on a stat:

   - its range does not hold 0;
   - its text shows the number saved, apart from the sign;
   - the name of its stat does not hold `perlevel`. A value per level is not a roll;
   - the description function of its stat (`descfunc` of `itemstatcost.txt`) is none of 5, 10, 11, 17 and 18. These functions show a number other than the one saved;
   - no other property of the same list adds to it. The properties of the row are one list. The own set bonuses of a set item are another list.

   It also counts the values without text. There are nine in each kind of game.

   When one of these rules fails, `describe/rolls.rs` must handle the new case.

   <a id="property-that-cannot-be-described"></a>**Property that cannot be described.** When one of the two tests `every_property_…` of `described_properties.rs` fails, look at the field of `Count` that changed:

   | Field | What to do |
   |---|---|
   | `written`, `sockets`, `ethereal`, `random` | check that the changed rows explain the difference. Then change the number |
   | `silent` | the game never writes the statistic of this code. Check that its `descfunc` is empty in `itemstatcost.txt`. Then change the list |
   | `undescribed` | find the reason in the list below. Then handle the case, or change the expected list |

   A property is not described for one of these reasons:

   - its code is not in `properties.txt`. The test `the_codes_of_the_game_that_properties_txt_does_not_have_are_kept` changes too;
   - its function is not handled. Add it to `Properties::effect`. When `Properties::stats` gives the right statistics, add it to `STAT_FUNCTIONS` of `properties.rs` too. Otherwise, add it to `OTHER_FUNCTIONS` of `describe/table_rows.rs`;
   - its monster has no name. See the steps below;
   - its skill is not in `skills.txt`;
   - the level of its skill is not from 1 to 63 (`charged`, and the chances to cast a skill);
   - the number of charges of its skill is not from 1 to 255 (`charged`);
   - its row gives no number of sockets (`sock`);
   - its skills are of two classes, or of no class (`skill-rand`).

   To name a monster:

   1. Read its name in the game, in English and in French.
   2. Add a key to `backend/crates/d2r-core/translations/en.json` and `fr.json`, such as `monster.returned`, the existing one.
   3. Add an arm to the `match` of `monster_name` (`describe/stat.rs`): the index of the monster in `monstats.txt`, then the text of this key.
   4. Accept the index in `Properties::effect` (`properties/effects.rs`). It only knows `NAMED_MONSTER`, the index 1.

   These tests also check each property alone. Such a failure does not show two `Count`. Its message holds the identifier of the item and the code of the property:

   | Cause | What the message shows |
   |---|---|
   | a line names a skill or a monster by its number | the identifier and the code |
   | the lowest number of sockets is below 1 or above the highest | the identifier and the code |
   | a property gives no statistic | the identifier and the code, then two empty lists, `left` and `right` |

   <a id="unknown-code-of-a-runeword"></a>**Unknown property code of a runeword.** `the_codes_of_the_game_that_properties_txt_does_not_have_are_kept` reads the uniques and the set items only. For a runeword, `every_runeword_is_classified` gives a number, not the code. Today this number is 0 in the Expansion. It is 1 in Reign of the Warlock: `eternity-update`, on the runeword Eternity. When `unknown` changes:

   1. Find the code by hand: compare `T1Code1` to `T1Code7` of the changed rows of `runes.txt` with the column `code` of `properties.txt`.
   2. If the patch adds the code to `properties.txt`, replace this table too (step 2). The number then goes back to its former value.
   3. Otherwise, change the expected `unknown`. The application never takes such a property as a roll, even when its minimum and its maximum differ.
   4. Name the code in [Properties that are never rolls](../functional/business-rules.md#properties-that-are-never-rolls).

2. **Replace the tables** of `backend/crates/d2r-game-data/donnees/excel/` that changed, in the folder of each kind of game the patch changed ([Tables of each kind of game](#tables-of-each-kind-of-game)). Replace the strings of `donnees/strings/` together with them:
   - a new unique or set item needs its **name string** (`index` → `item-names.json`);
   - a new set needs its `name` string;
   - a new magic affix or a new word of a rare name needs its `name` string. The string can be in any file that `string_table.rs` or `chronicle_sources.rs` reads ([Where each table is read](#where-each-table-is-read)). Example: the text of `strap` is in `ui.json` only. Refresh the file of the game that has the key;
   - a new runeword needs its `Name` key in `item-runes.json`, **with the game's `id`** (D2R saves the runeword as that string id);
   - a new set item or unique on a **new base** needs that base in the codec tables first (Case 2);
   - a new property code used by `sets.txt` or `gems.txt` needs its row in `properties.txt` (converted from d2data);
   - a changed or new **property text** (`descstrpos` key) goes into `item-modifiers.json`.
3. Run the tests of `d2r-game-data` and of `d2r-core`:

   ```bash
   cargo.exe test -p d2r-game-data -p d2r-core
   ```

   1. The test of step 1 turns green.
   2. Tests that pin old game values (`reads_the_item_bases_of_the_game_tables`, requirements, set bonuses) may fail when the patch changed those values. Check each failure against the patch notes.
   3. Change the expected value only when the patch explains it.
4. **Golden files** ([below](#golden-files)):

   | Golden files | Change if |
   |---|---|
   | `describe/en\|fr/*.json` | a reference save holds an item whose row or text changed |
   | `api/en\|fr/set-*.json` | a set of the index gained a member or bonuses |
   | `describe/stats/*.json` | a stat text changed |

### Front end

5. **Own image** of a new unique or set item, only when its `invfile` (the inventory image file, a column of `uniqueitems.txt` / `setitems.txt`) differs from its base's ([Item images](#item-images-front-end)).
6. **Badges** (the status icons of charms, jewels, rings and amulets):
   - they come from the statistics, not from the texts: `d2r-core` `describe/badges.rs`, `BadgeStat::of_stat` (the badge of a stat identifier);
   - a changed text has no effect on them;
   - a new statistic that deserves an icon needs, in order: a `BadgeStat`, its stat identifier, `openapi.yaml`, then its drawing and its short words (`badge.words.*`) in `STAT_BADGES` of `frontend/src/itemBadges.ts` (`vue-tsc` asks for it once the type of `api.ts` has it).

## Case 2: new base or new stat of a known kind

### A new base (weapon, armour, misc item) of a known type

A base whose `type` is an existing code of `itemtypes.txt`, or a new type code whose `Equiv1` / `Equiv2` (its parent types) lead to an existing one. Otherwise: [new-item-type.md](new-item-type.md).

1. **Test first**:
   - in `backend/crates/d2r-game-data/src/save_codec.rs`: extend `reads_the_item_bases_of_the_game_tables` with the new code and its expected `ItemBase` families. `ItemBase` is what reading must know about a base. Or extend `picks_the_tables_by_version`, which already checks that `wa1` (Old Book) exists only in 105;
   - in `backend/crates/d2r-game-data/src/codec_tables.rs`: a test on `CodecTables::game(<kind>).item("<code>")`, checking category, tier, `inv_width` / `inv_height`, `misc_item`;
   - in the same `codec_tables.rs`: the tests of the defense, the durability and the throw damage.

     | New base | Test | What it holds |
     |---|---|---|
     | an armour | `reads_the_defense_range_of_the_game_tables` | its defense range |
     | an armour | `every_armour_of_the_game_has_a_defense_range_and_no_other_base_has_one` | the number of armours of each kind of game |
     | an armour or a weapon | `reads_the_durability_of_the_game_tables` | its durability |
     | a base | `the_weapons_and_the_armours_alone_have_a_durability_0_for_phase_blade` | which bases have a durability. Only Phase Blade has 0 |
     | a weapon | `reads_the_throw_damage_of_the_game_tables` | its damage when thrown |
     | a weapon | `the_javelins_and_the_throwing_knives_and_axes_are_the_bases_with_a_throw_damage` | the list of the thrown weapons |

2. **Replace** `weapons.txt`, `armor.txt`, `misc.txt` and `itemtypes.txt` of `backend/crates/d2r-game-data/donnees/codec/105/` (whole files).
   - The `105/` folder serves every version from 104 on.
   - The description of the Expansion uses `105-expansion/`. When the patch changes the Expansion too, replace the same files there ([Tables of each kind of game](#tables-of-each-kind-of-game)).
   - If the patch changed a width an older save of the same version relies on, it needs a new folder and a version split ([new-save-format.md](new-save-format.md)).
3. **Name**: the `namestr` key of the base goes into `strings/item-names.json`. Otherwise the card shows the key.
4. **Hidden items** ([`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01)).
   - A base whose type descends from one of these types is hidden automatically (`MISC_ITEM_TYPES`, `d2r-game-data/src/codec_tables.rs`):

     | Type code | Name in `itemtypes.txt` |
     |---|---|
     | `poti` | Potion |
     | `book` | Book |
     | `scro` | Scroll |
     | `key` | Key |
     | `bowq` | Bow Quiver |
     | `xboq` | Crossbow Quiver |
     | `tpot` | Missile Potion |
     | `play` | Player Body Part |

   - A new **real quest item** (type `ques`, Quest) is hidden only if its code is added to `REAL_QUEST_ITEMS` (`codec_tables.rs`, with the array length).
   - Add a test in the same file, and update `business-rules.md` ("Miscellaneous items").
5. **A rune, gem or material** (shared stash Runes / Gems / Materials tabs).
   - The order and the sub-groups of the stacks are in `frontend/src/components/stash/StashStacks.vue`:

     | Name | What it does |
     |---|---|
     | `stackOrder` | the order of the stacks |
     | `subgroupOf` | the sub-group of a stack |
     | `MATERIALS` | the lists of material codes, one per sub-group |

   - A rune `r34` fits `/^r\d\d$/` (the runes are `r01` El to `r33` Zod).
   - A rune `r34` also needs its Horadric Cube recipe checked:
     1. `cube_upgrade` (`d2r-core/src/rune_upgrades.rs`) takes runes of the rank just below: 3 up to Pul (`r21`), 2 above. So `r34` would be made from 2 Zod.
     2. Compare with the rune upgrade rows of `cubemain.txt` of the patch.
     3. When they differ, change `cube_upgrade` and its tests. The collection relies on it to tell a rune made in the cube from one picked up.
   - A gem follows `g[cfslp][vybgrw]`: `g`, then the grade (c chipped, f flawed, s plain, l flawless, p perfect), then the colour (v amethyst, y topaz, b sapphire, g emerald, r ruby, w diamond).
   - A new material code falls into the `other` sub-group, sorted last. It stays there until it is added to a list of `MATERIALS`, or to a new list. A new list needs its `stash.sub.<key>` key in every `locales/<code>.ts`. Add a test in `StashStacks.test.ts`.
   - Its icon goes into `frontend/src/assets/items/<code>.png` (named by the code, see `assets/items/README.md`).
6. **Image** of the base ([Item images](#item-images-front-end)).
7. Golden files: unchanged, unless a reference save holds the base.

### A new stat of a known kind

A stat read like the existing ones (an identifier, a layer, a value), and described by a description function the describer already handles: 5, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 22, 23, 24, 27, 28, 29 (`describe/stat.rs`, `describe`).

1. **Test first**:
   - reading: in `backend/crates/d2r-game-data/src/save_codec.rs`, extend `reads_the_stat_definitions_of_the_game_tables` with the new identifier and its `StatDefinition`.
     - This test already checks that 367 `heraldtier` exists in 105.
     - `StatDefinition` is what reading must know about a stat: `Save Bits`, `Save Add`, `Save Param Bits`, `CSvBits`;
   - description: in `backend/crates/d2r-core/src/describe/stat.rs` `mod tests`:
     1. add the identifier as a constant, in the `// itemstatcost.txt` block;
     2. add a test `texts(<ID>, <value>) == pair("<English text>", "<French text>")`, with the texts read in the game.
2. **Replace** `itemstatcost.txt` of `codec/105/`. When the patch changes the Expansion too, replace the same file of `codec/105-expansion/`. The strings of the stat (`descstrpos`, `descstrneg`, `descstr2`) go into `strings/item-modifiers.json`, or the file the source has them in.
3. **What needs code even for a "known kind"**:

   | The stat | What to do | Where |
   |---|---|---|
   | is **saved with followers** (values without identifier after it, like the elemental damages) | add its arm to `paired_stats`, with a test built with the bit writer (see `subtracts_save_add_from_the_paired_stat`). Without it, the reading misaligns | `backend/crates/d2r-save/src/item.rs` and its tests |
   | is a pair **described on one line** (minimum and maximum) | add it to `ELEMENTAL_DAMAGES` (or a new `Pair`), with a test in that file's `mod tests` | `describe/stats.rs` |
   | is **per character level** but not named so | change the condition (on `op`, for example), with a test (see below) | `describe/stat.rs` |
   | is in a **description group** (`dgrp`) | check the group's function (see below) | `describe/stats.rs` |
   | changes the **character's statistics** (strength, dexterity, defense, resistances…) | check `d2r-core` `placement::attributes` and `statistics`, which read stats by identifier; see `calculation-engine.md` ("Active items", "Statistics of a wearer") | `d2r-core` `placement` |

   - **Per level**: a stat per character level is recognised by its **name**. `stat_text` applies `per_level` only if `Stat` contains `perlevel` (`describe/stat.rs`), with `op param` as the shift. `per_level_rule` writes the rule. It assumes the description function 19 (`descfunc`) and the second text `increaseswithplaylevelX`. The test `every_stat_per_level_of_the_game_adds_its_value_over_a_power_of_two_at_each_level` checks both.
   - **Description group**: `groups` (`describe/stats.rs`) builds the lines of the description groups. It assumes that the group's function always gives a text (`.expect("text of a group")`). A group whose function can return `None` (13, 14) would panic.
4. **Golden files**:
   - `describe/stats/en.json` and `fr.json` hold every identifier from 0 to 519 (`STAT_COUNT`, `backend/crates/d2r-core/tests/golden_describe_stats.rs`).
   - Identifiers 368 to 519 are unknown to the current tables and give `lines: []`.
   - The update mode rewrites the `lines` of the existing cases but **never adds cases**.
   - For a new stat that is per level, or that has a layer (class, skill tab, skill, monster): add its cases by hand in both files before regenerating. Copy the cases of a stat of the same function:
     - levels 1, 50 and 99 for a per-level stat;
     - the representative layers at value 7 for a stat with a parameter.

### Description functions (`descfunc`)

How a property line is built (`backend/crates/d2r-core/src/describe/`):

```mermaid
flowchart LR
  I[describe_stats] --> A[described_lines]
  T[describe_rows] --> A
  F[describe_reference] --> A
  A -->|special lines first| L[lines]
  A -->|every other stat| B[stat_text]
  B -->|rule per level| P[per_level_rule]
  P --> L
  B -->|any other value| D[resolved_stat_text]
  D --> C[describe]
  C --> L
  L -->|sorted by decreasing descpriority| R[card]
```

1. `described_lines` (`stats.rs`), for `describe_stats` (a saved item), `describe_rows` and `describe_reference` (a row of the tables, with ranges):
   1. merges the stats of identical identifier and layer;
   2. builds the special lines first:
      - enhanced damage when minimum and maximum are always equal;
      - primary / secondary damage ranges;
      - the four elemental pairs;
      - poison spread over its length;
      - description groups such as "all resistances";
   3. calls `stat_text` for every stat not yet consumed;
   4. sorts the lines by decreasing `descpriority` (stable sort). The priorities are those of the kind of game of the save.
2. `stat_text` (`stat.rs`):
   1. drops a stat without row or with `descfunc` 0;
   2. for a stat per level of a row of the tables, returns the text of `per_level_rule`. The next steps do not run;
   3. for a stat per level of a saved item, computes the value at the level of the character;
   4. calls `resolved_stat_text`.
3. `resolved_stat_text` (`stat.rs`):
   1. chooses `descstrneg` for a negative value and `descstrpos` otherwise;
   2. calls `describe(func, key, str2, layer, value, language)`.
4. `describe`:
   1. looks up the text of the key in the item language (`self.text`);
   2. formats it with `text_format::format`, which handles the game's printf-like formats (`%d`, `%+d`, `%0`, `%1`, `%%`) and the French gender variants.

`summed_stat_text` (`stat.rs`) gives the text of a stat summed over several items. It also calls `resolved_stat_text`, with these differences:

- It does not apply the per-level value: the sum is already resolved.
- It gives nothing for the values by time (functions 17 and 18).
- It tells whether the text shows a number (`SummedStatText.numbered`). It looks for a digit in the text:
  - The texts of function 11 hold a fixed `1` ("Repairs 1 durability per second"). So they always count as numbered.
  - A new text with a digit but no value would be wrongly marked. The test `every_summed_text_is_numbered_when_its_number_changes_it` then fails.

**`descval` is not read**. In D2R, the strings themselves carry the place of the value (`%+d to Strength`). Function 12 is the only one that appends the value itself.

Functions handled (`stat.rs`, `describe`):

| Function | What it shows |
|---|---|
| 5 and 10 | value × 100 / 128 |
| 11 | repair time |
| 12 | text, then `+value` over 1 |
| 13 | all skills of the class of the layer |
| 14 | skill tab (`skill_tab_text`: skill levels of a tab of a class) |
| 15 | chance to cast: value, level and skill from the layer |
| 16 and 28 | skill of the layer |
| 17 and 18 | value by time: bits 12 to 21 minus 256 |
| 22 and 23 | monster of the layer (`monster_name`) |
| 24 | charges |
| 27 | skill and its class (`class_skill_text`) |
| 29 | absolute value, then `descstr2` |
| every other value (19, and today any unknown function) | the default arm: the value formatted, then `descstr2` |

The functions used by the 105 tables are 5, 11, 12, 13, 14, 15, 16, 17, 18, 19, 22, 23, 24, 27, 28, 29. To list those of a new table:

1. Check that `descfunc` is still column 39 of the header:

   ```bash
   head -1 itemstatcost.txt | tr '\t' '\n' | cat -n
   ```

2. List the functions and their counts:

   ```bash
   tr -d '\r' < itemstatcost.txt | awk -F'\t' 'NR>1 && $39!="" {print $39}' | sort -n | uniq -c
   ```

**Adding a new function** (strict TDD, one increment):

1. **Find what the game shows**:
   - the item card in the game, in English and French, for a few values (and layers, if the function uses the parameter);
   - the community descriptions of the function (the data guides of `itemstatcost.txt`), for the rule.
2. **Red**: in `backend/crates/d2r-core/src/describe/stat.rs` `mod tests`, a test per behaviour of the function. Either:
   - through a real stat that uses it (`texts(<ID>, <value>)`, the stat constant added to the `// itemstatcost.txt` block);
   - or, like `function_10_takes_the_value_in_128ths_like_function_5`, by calling `describe` directly with an existing string key:

   ```rust
   #[tag(unit)]
   #[test]
   fn function_30_shows_the_value_in_tenths() {
       let describer = ItemDescriber::game(GameKind::Warlock);
       assert_eq!(
           describer.describe(30, "<a key of item-modifiers.json>", "", 0, 25, En),
           Some("<the text the game shows>".to_owned())
       );
   }
   ```

   Cover every branch (negative value, zero, unknown layer). The gate requires 100% lines and branches. `cargo-mutants` checks that each condition is tested.
3. **Green**: add the arm to the `match func` of `describe`, before the default arm.
   - A function that needs a helper gets a private method next to `skill_tab_text` / `class_skill_text`. Write a plain `fn`, not `pub`: the workspace denies `unreachable_pub`.
   - A function that has nothing to show returns `None` (`return None`, like 13 with a value of 0).
   - No truncating `as` (`clippy::cast_possible_truncation`): use `i64::from` and `try_from`.
   - A text the application writes itself (not a game string) goes into `backend/crates/d2r-core/translations/en.json` **and** `fr.json` (like `monster.returned`). It never goes into the code as an English / French pair.
4. **Refactor**. Then update the comment of the default arm ("function 19, the only other one of the tables") if it stops being true.
5. **Golden files**: regenerate `describe/stats/*.json`, after adding the cases of the stats that use the function (see above). Check that only these stats' lines changed.
6. **Documents**:
   - `business-rules.md`, "Game rules about items": a rule for the function with its source (`itemstatcost.txt` `descfunc`, and "D2R behaviour" with what was checked in the game);
   - `architecture.md`, if a module was added.

## Item images (front end)

The back end sends, for each item, in `DescribedItem`:

| Field | What it is |
|---|---|
| `code` | base code |
| `category` | category of the item |
| `uniqueId` | `*ID` of `uniqueitems.txt` |
| `setItemId` | `*ID` of `setitems.txt` |
| `graphic` | the image variant saved with the item |

The front end picks the image. `itemImage` (`frontend/src/itemIcons.ts`) tries, in order:

1. `assets/items/<code>.png`: runes, gems and materials, named by their code.
2. For a charm, ring, amulet or jewel (codes of `VARIANTS`: `cm1` Small Charm, `cm2` Large Charm, `cm3` Grand Charm, `cs2` Crafted Sunder Charm, `rin` Ring, `amu` Amulet, `jew` Jewel):
   1. the own image of the unique in `assets/charms/index.json` or `assets/jewelry/index.json` (`uniques`: `uniqueId` → image name);
   2. else the variant `graphic % <number of variants>`.
3. The own image of a unique or set item: `assets/uniques/index.json` (`uniques`: `uniqueId` → name, `sets`: `setItemId` → name) → `assets/uniques/<name>.png`.
4. The base image: `assets/bases/index.json` (`code` → name, several codes sharing one image) → `assets/bases/<name>.png`.

Without an image, `itemTypeIcon` (`frontend/src/itemTypeIcons.ts`) draws a pictogram: that of the code (`CODE_PATHS`), else of the category (`CATEGORY_PATHS`), else of `misc`.

To add an image:

| What | File | Entry |
|---|---|---|
| New base (weapon, armour, misc) | `frontend/src/assets/bases/<name>.png` | `"<code>": "<name>",` in `assets/bases/index.json` (see below) |
| Unique or set item with its own image (`invfile` filled in `uniqueitems.txt` / `setitems.txt`, different from the base's) | `frontend/src/assets/uniques/<name>.png` | `"<*ID>": "<name>"` in `uniques` or `sets` of `assets/uniques/index.json` |
| Unique charm | `frontend/src/assets/charms/<name>.png` (or an existing variant) | `"<*ID>": "<name>"` in `uniques` of `assets/charms/index.json` |
| Unique ring, amulet or jewel with an imposed image | `frontend/src/assets/jewelry/<name>.png` | same, in `assets/jewelry/index.json` |
| Rune, gem, material | `frontend/src/assets/items/<code>.png` | none: the file name is the code |
| New variant of a charm, ring, amulet or jewel | the image in `assets/charms/` or `assets/jewelry/` | its place in the lists of `VARIANTS` (`itemIcons.ts`), in the game's order (checked on a screenshot of the game) |

In `assets/bases/index.json`:

- one entry per line;
- codes in alphabetical order;
- an exceptional or elite version usually points to the normal image.

Rules:

- PNG.
- The source and its rules are recorded in the `README.md` of the folder. The images come from diablo2.io. Each file `<name>_graphic.png` is renamed without the suffix.
- The READMEs of `frontend/src/assets/` are in English, like the rest of the documentation.
- The README "Sources and licences" lists the image sources.
- Tests: `frontend/src/itemIcons.test.ts` and `itemTypeIcons.test.ts`.
  - An entry added to an `index.json` is data, covered by the existing tests.
  - Add an assertion when a rule changes, for example a new code in `VARIANTS`.

## Golden files

`backend/testdata/golden/` (see `backend/testdata/golden/README.md`) holds the reading, the description and the API answers of the reference saves.

1. After an intended change of the output, regenerate them:

   ```bash
   export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
   cd backend
   D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast
   # a second time if a test that only reads golden files ran before its writer and failed
   git diff testdata/golden
   ```

2. Review the diff line by line: every changed line must be explained by the patch (a new name, a new text, a new value).

Which files a data change touches:

| Change | Golden files |
|---|---|
| A stat text, a new stat, a new `descfunc` | `describe/stats/en.json`, `fr.json` |
| A name, a requirement, a property text of an item of a reference save | `describe/en\|fr/<save>.json`, `api/en\|fr/character-*.json`, `stash-*.json`, `items-*.json`, `item-*.json` |
| Members or bonuses of a set of the index (Aldur, Immortal King, Mavina) | `api/en\|fr/set-*.json` |
| A new codec field read | `parse/<save>.json` (and the contract if it reaches the API: [new-item-quality-or-field.md](new-item-quality-or-field.md)) |

A data case (1 or 2) changes no DTO: `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` stay as they are. Check that they are still identical with `cmp`.

## Checks

These steps are common to every procedure of this folder. The other procedures link to them.

### Running the tests

1. Run the full checks:

   ```bash
   export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
   export PATH="$(ls -d ~/.local/opt/node-v*/bin | tail -1):$PATH"   # Node.js is not on the default WSL PATH
   (cd backend && cargo.exe xtask verify --without-mutants)         # fmt, clippy, tests, coverage, ledgers, cargo deny: ends with GATES OK
   (cd frontend && npm run test:coverage && npm run build)          # for a front-end change; the build checks the types
   cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml     # the two copies of the contract are identical
   ```

2. While working, one crate or one test is enough:
   - from `backend/`: `cargo.exe test -p d2r-core <part of the test name>`, or `-p d2r-game-data` for a test of the tables;
   - from `frontend/`: `npx vitest run src/<module>.test.ts`.

### Running on a copy of the saves

1. Copy the saves that failed, and a save of the new version, to a temporary folder. Never run on the real saves.
2. Start the server with:
   - a temporary settings file (its folder becomes the data folder);
   - a port other than 8080;
   - no tray icon;
   - a copy of `frontend/dist/`.

   ```bash
   cd backend
   cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
     --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192 --d2r.tray=false \
     --d2r.web-dir='C:/path/to/copy-of-dist/'
   # stop it, with the SAME settings file: without it, --quit stops the instance you use every day
   cargo.exe run --release -p d2r-server -- --quit --d2r.settings-file='C:\path\to\tmp\settings.json'
   ```

3. Open `http://127.0.0.1:18192` in a Windows browser. From WSL, use `/mnt/c/Windows/System32/curl.exe http://127.0.0.1:18192/api/…`.

More: [Running without touching the real saves](../development/development.md#running-without-touching-the-real-saves).

### Comparing with the game

Check that:

- the Scans tab shows no error for the files that failed;
- the new items show:
  - their own name;
  - their image;
  - every property of their in-game card, in English and in French (through the item language);
  - their required level, strength and dexterity;
- a set shows its new members and bonuses (set view);
- a new material lands in its sub-group.

A check that needs the game and cannot be done now goes into a Backlog task of type `game-check`.

## Documents to update

| Document | When | What to write |
|---|---|---|
| `README.md` | always | "Sources and licences": the source commits and dates; the game version the tables come from |
| `backend/crates/d2r-game-data/donnees/LICENSE-*.txt` | the source's notice names a commit | the commit |
| `doc/functional/business-rules.md`, or `doc/functional/calculation-engine.md` for a rule of calculation | a table source or commit changed; a rule taken from a table changed or was added (new `descfunc`, new hidden item, new paired stat) | the rule with its source (table and column, or "D2R behaviour") |
| `doc/functional/functional-specification.md` | a visible behaviour changed (a new kind of hidden item, [`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01)) | the requirement |
| `doc/technical/architecture.md` | a module or a file added to `d2r-game-data`, `d2r-core` or `d2r-save` | the tree and the table |
| `doc/development/testing.md` | tests added or changed (once the checks are green) | "Current state" |
| `doc/functional/user-guide.md` (and its PDF) | a supported version or a known limitation changed | "Limitations"; regenerate `frontend/public/user-guide.pdf` |
| This file | a source, a commit, a table, a function or a step changed | the section concerned |
| `CLAUDE.md` | a convention or a pitfall changed (supported versions) | the landmark |

## Pitfalls

- **Row position is a key** for `magicprefix.txt`, `magicsuffix.txt`, `rareprefix.txt`, `raresuffix.txt`, `lowqualityitems.txt` and `automagic.txt`: the saved number is the row.
  - Never sort, filter or delete a row.
  - `TxtTable` ignores blank lines. So a blank line would shift the following rows compared with the game.
- **A runeword is found by its string id** (`item-runes.json` `id`).
  - `Runewords::parse` **panics** if a `Name` of `runes.txt` is missing from the strings (`runewords.rs`).
  - Replace `runes.txt` and `item-runes.json` together.
- **The collection follows the tables** (`collection_catalogue.rs`): every new unique, set item, rune or complete runeword joins its catalogue.
  - The collection leaves out a new row with `disableChronicle` set, unless its base is a charm. The user decides which rows the collection counts: ask before changing the rule.
  - The tables do not tell what only exists in one kind of game. So a new row joins the catalogues of both kinds until it is added to a list kept by hand ([collection-kind-only-lists.md](collection-kind-only-lists.md)).
  - If a row of such a list moved or was renamed, `the_embedded_lists_are_valid` (`collection_catalogue/kind_only_list.rs`) fails. The application would then stop at its first use of the catalogue of a kind of game. Never ship with this test red.
  - The tests `the_catalogue_of_…_counts_…` and `the_catalogue_of_the_tables_leaves_out_…` of `collection_catalogue/tests.rs` fail on any such change: report the new counts and rows to the user.
- **A read item or a set item whose base is unknown to the codec panics** in the description.
  - Where: `describe/described_item.rs` (`describe_item` and `set_members`) and `name.rs`, with `expect("base of a read item")` and `expect("base of a set item")`.
  - Update the codec tables before or with `setitems.txt`.
- **Two sets of tables**: the Expansion and Reign of the Warlock have their own tables ([Tables of each kind of game](#tables-of-each-kind-of-game)).
  - A patch may change one kind of game only. Read the patch notes before copying a value into both folders.
  - The rows must stay matched: a row moved in one set only changes the meaning of the identifiers saved in the other.
- **One codec folder serves several versions**: replacing `codec/105/` also changes how the application reads saves of 104 and 105. If a width changed, keep the old files for the old versions ([new-save-format.md](new-save-format.md)).
- **The domain of a new refusal reports it to the API.**
  - Its code is a variant of `ErrorCode` (`backend/crates/d2r-app/src/error_messages.rs`).
  - Its code and its message come from the `ToErrorReport` impl of its error.
  - That impl is in the folder of the domain that defines the error. Its file is named `<topic>_error_reports.rs`. Example: `ItemMoveError` in `item_move/move_error_reports.rs`.
  - The text of the message goes into `en.json` and `fr.json`.
  - The tests of the refusal are next to the impl.
- **`descval` is not read**: the strings carry the value. A new string without `%` shows no value through the default arm.
- **Per-level stats are found by their name** (`perlevel` in `Stat`).
- **A missing string shows its key**, not an error: look for raw keys (`Mod…`, `str…`) in the golden diff and on the screen.
- **Two languages**:
  - the game strings feed the item language (`itemLanguage`), not the interface language;
  - check the card with the item language in English, then in French;
  - a new `translations/*.json` text needs both files, same keys, sorted.
- **Hidden items** ([`RG-OBJ-01`](../functional/functional-specification.md#rg-obj-01)): a new misc or quest base is hidden or listed according to its type and `REAL_QUEST_ITEMS`. Check it with [`showMiscItems`](../technical/configuration.md#showmiscitems) (the setting that lists the hidden items) off and on.
- **Badges** follow the stat identifiers of `itemstatcost.txt`: a renumbered stat changes or removes an icon (`describe/badges.rs`).
- **Golden files**:
  - the stats golden file adds no case by itself;
  - a key added to a golden JSON written by a test goes in its alphabetical place;
  - `testdata/**` and `donnees/**` are `-text`, so their line endings are kept as written.
- **Format of the files**:
  - CRLF for `.txt`;
  - no BOM;
  - compact JSON without final line feed for the strings;
  - `git diff --stat` showing a whole file changed usually means wrong line endings.
- **Windows only**: the backend reads no WSL path. Run the server and `--quit` with Windows paths.

## Checklist

- [ ] Problem spotted (Scans tab, log), save version and game version noted, case chosen in the table
- [ ] Copy of the saves made; nothing run on the real saves
- [ ] New tables fetched, source commits noted
- [ ] Tables compared on the columns read; differences reported to the user before replacing
- [ ] Feature branch created; tests written first (red), then the tables replaced (green)
- [ ] Row order kept for the position-keyed tables; CRLF / JSON format kept
- [ ] Both kinds of game updated from their own source; `game_tables_per_kind.rs` and `codec_tables_per_kind.rs` green
- [ ] Strings added with the rows that need them (names, property texts, runeword `id`)
- [ ] Lists of what only exists in one kind of game kept ([collection-kind-only-lists.md](collection-kind-only-lists.md)), each new line approved by the user
- [ ] Code for the exceptions: `paired_stats`, a new `descfunc` arm, `REAL_QUEST_ITEMS`, a per-level stat not named `perlevel`, the material lists
- [ ] Images added (`assets/bases/`, `assets/uniques/`, `assets/charms/`, `assets/jewelry/`, `assets/items/`) with their `index.json` and README
- [ ] Golden files regenerated (stats cases added by hand when needed), diff reviewed; the two `openapi.yaml` identical
- [ ] Checks green (`xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`)
- [ ] Run on a copy, compared with the game; `--quit` with the same settings file
- [ ] Documents updated (README sources, `LICENSE-*.txt`, `business-rules.md`, this file…); the remaining game checks in a `game-check` Backlog task
