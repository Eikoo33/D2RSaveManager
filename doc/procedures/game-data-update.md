# Updating the game data after a D2R patch

[← Index](../../llm.md)

Manual procedure (user request, 2026-12-15: manual procedures get their own section of the documentation, `doc/procedures/`; deepened on 2026-12-17 so that a developer who does not know the code can follow it). Follow it after a patch or an expansion of Diablo II: Resurrected, when the saves of the new version show read errors ("Unknown item: 'xyz'", "Unknown stat: 512", a missing section; inside an item they come wrapped as "Item 'xyz' unreadable (bit …): …"), items named by their base instead of their own name, a property missing or shown as a raw key (`ModStr9z`), or simply to keep the embedded tables up to date. This file is the entry point of every game change: it says which layer each kind of change touches, gives the general steps (spot the problem, work on a copy, get the tables, compare, replace, check), and details the two cases that need only data or little code: **content in existing categories** and **a new base or a new stat of a known kind**. The other cases have their own procedure, linked from the table below.

## Impact of a game change by layer

What the game adds, what it breaks today, and what each layer needs. "Backend internal" is the Rust inside `backend/` (crate by crate), "front / back interface" is what crosses the REST API (DTOs of `d2r-app` `models/`, `doc/technical/openapi.yaml` and its copy `backend/testdata/openapi.yaml`, golden files of `backend/testdata/golden/`), "front internal" is `frontend/src/` (types of `api.ts`, components, lists, CSS, i18n of `locales/`, assets).

| # | The game adds | Backend internal | Front / back interface | Front internal | Procedure |
|---|---|---|---|---|---|
| 1 | **Content in existing categories**: a unique, a set item, a set, a runeword, a magic / rare affix, changed values (requirements, set bonuses, gem bonuses, mercenaries), changed strings | Data only: the tables of `backend/crates/d2r-core/donnees/excel/` and `strings/`; the tests that pin game values (`*_of_the_game` tests) extended | No DTO change. Golden files change only where the reference saves or the tables show the new data (`describe/`, `describe/stats/`, `api/*/set-*.json`, `api/*/items-*.json`) | Optional: own image of a new unique / set item (`assets/uniques/`, `assets/charms/`, `assets/jewelry/` and their `index.json`); no change of `itemBadges.ts` for a changed property text | This file, [Case 1](#case-1-content-in-existing-categories) |
| 2 | **New base or new stat of a known kind**: a weapon, armour, misc item, rune, gem or material whose type descends from a known type; a stat read and described like the existing ones; a stat whose display function (`descfunc`) is new | Codec tables `backend/crates/d2r-save/donnees/codec/105/` (data); for a new `descfunc`, an arm in `d2r-core` `describe/stat.rs`; for a stat saved with followers, `d2r-save` `item.rs` `paired_stats` (and `d2r-core` `describe/stats.rs` to pair them); a new real quest item in `REAL_QUEST_ITEMS` | No DTO change. The `describe/stats/<lang>.json` golden files (every stat 0 to 519) change; their cases may need adding by hand | Base image in `assets/bases/` + `index.json` (or `assets/items/` for a rune, gem, material); a new material: `MATERIALS` of `components/StashDetail.vue` and its `stash.sub.*` i18n key | This file, [Case 2](#case-2-new-base-or-new-stat-of-a-known-kind) |
| 3 | **New item type or category** (a new family of weapons, armour or misc items) | `d2r-core` `codec_tables.rs` `Category` and `Category::PRIORITY`, equipment slots, hands and class rules of `placement`, `MISC_ITEM_TYPES`; `d2r-save` families if the type changes the bits read | `category` values of `ItemRecord` / `DescribedItem` (enum in `openapi.yaml`), category filter of `/api/items`, golden files | Category pictogram (`CATEGORY_PATHS` of `itemTypeIcons.ts`), filter lists, i18n of the category | [new-item-type.md](new-item-type.md) |
| 4 | **New item quality, or a new per-item field** of the save | `d2r-save` `item.rs` (`Quality`, `QualityData`, `read_quality_data`, the field read), `d2r-core` `describe/` (name, required level), search | New field or value in `DescribedItem` / `ItemRecord`, `openapi.yaml` ×2, `data-model.md`, golden files | Type in `api.ts`, quality colour (CSS), badges, filters, i18n | [new-item-quality-or-field.md](new-item-quality-or-field.md) |
| 5 | **New location**: more stash tabs, a bigger stash, a new equipment slot, a new save section | `d2r-save` `character.rs` / `stash.rs` (sections, tabs), `d2r-core` `placement` grids and slots, `scan_labels`, the item move (`graft`, `stash_graft`) | `location` values, `x` / `y` of equipped items, `hiddenCells`, golden files | Layout components (grids, paper doll), `StashDetail.vue` tabs, i18n of the location | [new-item-location.md](new-item-location.md) |
| 6 | **New class or new skills / skill trees** | `d2r-core` `skills_and_classes.rs` (`charstats.txt`, `skills.txt`, `skilldesc.txt`), description functions 13, 14, 27 (class names), `d2r-save` class field | `class` values, Skills tab DTOs, golden files | Class portrait (`assets/classes/`), skill icons (`assets/skills/`), class colours of `classIcons.ts`, i18n | [new-class-or-skills.md](new-class-or-skills.md) |
| 7 | **New save format version** (layout change of `.d2s` / `.d2i`) | `d2r-save` `CodecTables::for_version`, a new `donnees/codec/<version>/` folder, `character.rs` / `stash.rs`, the item move (byte grafting) | Supported versions in the docs; golden files if a reference save of the new version is added | Nothing, unless a field reaches the screen | [new-save-format.md](new-save-format.md) |
| 8 | **New language** (interface or game) | `d2r-core` `language.rs`, `translations/<code>.json`, a column of every string table (`strings/*.json` hold only `enUS` / `frFR`) | `language` / `itemLanguage` values of the settings, `openapi.yaml` ×2 | `locales/<code>.ts`, `LANGUAGES` of `i18n.ts` | [new-language.md](new-language.md) |

How to tell which case you are in, from what the user sees:

| Symptom (Scans tab, or the log `logs/d2r-save-manager.log` of the data folder) | Probable case |
|---|---|
| "Unknown item: 'xyz'" (usually after "Item 'xyz' unreadable (bit …):") | 2 (new base), or 3 if its type is new too |
| "Unknown stat: N" | 2 (new stat), or 7 if many saves fail at once (format change) |
| A section marker not found, end of file, a save of version 106 or later that fails | 7 |
| An item named by its base, no set bonuses, a wrong required level | 1 |
| A property missing from a card, shown as a raw key (`ModStr9z`), or without its value | 1 (strings) or 2 (new `descfunc`) |
| A class or a skill tree unknown | 6 |
| An item that reads but lands in no grid or in the wrong slot | 5 |

## Sources of the game tables

The game tables are embedded in the binary (`backend/crates/d2r-save/donnees/`, `backend/crates/d2r-core/donnees/`); their origins are listed in the README ("Sources and licences"). After a D2R patch, update them from these sources (user rule, 2026-12-12: keep this list as the place to look):

- **[blizzhackers/d2data](https://github.com/blizzhackers/d2data)** (MIT, "Diablo 2 Resurrected 3.0 JSON Data", folder `json/`): the source of `gems.txt`, `properties.txt` and `experience.txt` (`backend/crates/d2r-core/donnees/excel/`), converted from `json/gems.json`, `json/properties.json` and `json/experience.json`, keeping a subset of the columns (the embedded header: `name`, `code` and the 36 mod columns for `gems.txt`, 29 columns for `properties.txt`, `set1…7` included though not read; every column for `experience.txt`; tab-separated, CRLF, in `lineNumber` order, so the `MaxLvl` row of `experience.txt` comes first); current commit `85b25c06` (2026-11-14). The repository also holds the other tables (`uniqueitems`, `setitems`, `sets`, `hireling`, `itemstatcost`…), useful to check a patch. Read it without cloning: `~/.local/opt/gh/bin/gh api "repos/blizzhackers/d2data/contents/json/<file>.json?ref=<commit>" --jq .content | base64 -d`; its last commits: `gh api "repos/blizzhackers/d2data/commits?path=json/<file>.json&per_page=3"`.
- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT): the Excel tables, copied whole except `lowqualityitems.txt` (its `Name` column only), and strings (`data/d2r/strings/`; `quests.json` and `levels.json` are reduced to the 27 quest titles `qstsa<act>q<n>` and the 39 waypoint areas, matched on their `enUS` value, each copied string table keeping only `id`, `Key`, `enUS` and `frFR`, written as compact UTF-8 JSON without BOM); [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT): decoding tables of older save versions; [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel): reference.
- The game's own archives (`hireling.txt`, `automagic.txt`, extracted with [CascLib](https://github.com/ladislav-zezula/CascLib)): only read, never touch the game installation; running a home-built extractor needs the user's agreement.

## Where each table is read

Every embedded file, the code that reads it, the columns it reads and how rows are matched. A column that is not listed is not read: a patch that only changes such a column changes nothing in the application. "Key" is what an item of a save points to; when the key is a **row position**, the order of the rows matters and a row must never be removed or moved.

### Codec tables (`backend/crates/d2r-save/donnees/codec/<version>/`)

Folders `97/` (versions up to 98), `99/` (99 to 103) and `105/` (104 and later), chosen by `CodecTables::for_version` (`backend/crates/d2r-save/src/codec_tables.rs`). The five files are **whole game files** (every column, tab-separated, CRLF), embedded by the `sources!` macro. The files of `105/` are also the **description tables** of `d2r-core` (`SOURCES_105`, read again by `backend/crates/d2r-core/src/codec_tables.rs`): one copy serves both the reading and the description.

| File | Read by | Columns read | Key |
|---|---|---|---|
| `itemstatcost.txt` | `d2r-save` `parse_stats` (reading) | `*ID` (else `ID`, else the row number: `stat_id`), `Save Bits`, `Save Add`, `Save Param Bits`, `CSvBits` | stat identifier (9 bits in the save, 0 to 511; 511 ends a list) |
| `itemstatcost.txt` | `d2r-core` `parse_stats` (description) | `Stat` (name), `descpriority`, `descfunc`, `descstrpos`, `descstrneg`, `descstr2`, `dgrp`, `dgrpfunc`, `dgrpstrpos`, `dgrpstr2`, `op`, `op param`, `op stat1`. **Not read**: `descval`, `dgrpval`, `dgrpstrneg` (see [Description functions](#description-functions-descfunc)) | same identifier; the last row of an identifier wins |
| `itemtypes.txt` | `ItemTypes::parse` (both crates) | `Code`, `Equiv1`, `Equiv2` (the type tree); `d2r-core` `placement/equipment.rs` also reads `BodyLoc1`, `BodyLoc2`, `Class` | type code |
| `weapons.txt`, `armor.txt`, `misc.txt` | `d2r-save` `parse_items` | `code`, `type`, `stackable`, `quest`, `questdiffcheck`; the families armour / weapon / gold / charm / body part / ear / scroll or book come from the descendants of `armo`, `weap`, `gold`, `char`, `body`, `play`, `scro`, `book` in `itemtypes.txt` | base code; read in the order weapons, armour, misc, the first row of a code wins |
| same | `d2r-core` `parse_items` | `code`, `namestr`, `type`, `normcode`, `ubercode`, `ultracode` (tier), `levelreq`, `reqstr`, `reqdex`, `2handed`, `1or2handed`, `mindam`, `maxdam`, `2handmindam`, `2handmaxdam`, `StrBonus`, `DexBonus`, `invwidth`, `invheight` | same |

### Description tables (`backend/crates/d2r-core/donnees/excel/` and `strings/`)

| File | Read by (`backend/crates/d2r-core/src/`) | Columns read | Key | Format kept |
|---|---|---|---|---|
| `uniqueitems.txt` | `uniques_and_sets.rs` | `*ID`, `index` (name key), `code`, `lvl req`, `carry1` | `*ID` (rows without `*ID`, such as `Expansion`, ignored) | whole game file |
| `setitems.txt` | same | `*ID`, `index`, `set`, `item` (base code), `lvl req`, `add func` | `*ID` | whole game file |
| `sets.txt` | same | `index`, `name`, `PCode2a` … `PCode5b` and `FCode1` … `FCode8` with their `Param`, `Min`, `Max` | `index` (= `set` of `setitems.txt`) | whole game file |
| `runes.txt` | `runewords.rs` | `Name` (key of the name in the strings) | the `id` of that key in `strings/item-runes.json` (D2R saves the string id), else the row position | whole game file |
| `magicprefix.txt`, `magicsuffix.txt` | `affixes.rs` | `name`, `levelreq` | **row position** (saved id; 0 = none) | whole game file |
| `rareprefix.txt`, `raresuffix.txt` | `affixes.rs` | `name` | **row position** (from 1: suffixes then prefixes) | whole game file |
| `lowqualityitems.txt` | `affixes.rs` | `Name` | **row position** (from 0) | the `Name` column only |
| `automagic.txt` | `affixes.rs` | `levelreq` | **row position** (from 1) | whole file, from the game's archives |
| `gems.txt` | `gems.rs` | `code`, `weaponMod1…3Code/Param/Min/Max`, `helmMod…`, `shieldMod…` | `code` | converted from d2data: `name`, `code` and the 36 mod columns |
| `properties.txt` | `properties.rs` | `code`, `func1…7`, `stat1…7`, `val1…7` (`set1…7` kept, not used) | `code` | converted from d2data, 29 columns |
| `experience.txt` | `experience.rs` | `Level` / `MaxLvl` rows, `Amazon` | row | converted from d2data, every column |
| `hireling.txt` | `mercenaries.rs` | see [new-class-or-skills.md](new-class-or-skills.md) | `Id` | whole file, from the game's archives |
| `skills.txt`, `skilldesc.txt`, `charstats.txt` | `skills_and_classes.rs` | see [new-class-or-skills.md](new-class-or-skills.md) | | whole game files |
| `strings/item-names.json`, `item-modifiers.json`, `item-nameaffixes.json`, `item-runes.json`, `skills.json`, `ui.json`, `mercenaries.json` | `string_table.rs` (in this order: the first file that has a key wins) | `id`, `Key`, `enUS`, `frFR` | `Key` (exact, or in lower case) | array of `{"id","Key","enUS","frFR"}` objects, compact UTF-8 without BOM, no final line feed |
| `strings/quests.json`, `levels.json` | `quest_names.rs` | same | reduced to the quest titles and waypoint areas | same |

All `.txt` files are tab-separated with CRLF line endings, read by `TxtTable` (`backend/crates/d2r-save/src/txt_table.rs`: BOM and `\r` removed, header case-insensitive, **blank lines ignored**, cells trimmed). The `donnees/` folders are `-text` in `backend/.gitattributes`: git keeps their bytes as they are, so the line endings of a file you write are what gets committed.

## How an item is stored in a save

Why some game additions break the reading and others do not (user's question, 2026-12-17). An item of a `.d2s` / `.d2i` is a run of bits whose field widths are not written in the file: the reader must already know what it reads to find where a field ends (`backend/crates/d2r-save/src/item.rs`, `read_item`). In order:

1. 32 bits of flags (ethereal, socketed, runeword, personalized, compact…);
2. the format and the position, then the **code of the base** (`cap`, `amu`…), Huffman-coded;
3. for a complete item: the number of socketed items, the game identifier (32 bits), the item level, the **quality**;
4. depending on the quality, a **number**: superior or inferior row (3 bits), magic prefix and suffix (11 bits each), **set item** (12 bits), **unique** (12 bits), rare or crafted affixes; for a runeword, its **runeword** number (16 bits);
5. fields that depend on the **base**, found in `armor.txt` / `weapons.txt` / `misc.txt` of the codec: defense for an armor, durability, quantity for a stackable item, sockets (their widths are those of the matching stats of `itemstatcost.txt`);
6. the **list of stats**: each a 9-bit identifier, its parameter (layer) on `Save Param Bits`, then its value on `Save Bits` (minus `Save Add`), followed for a few stats by the values of their **paired stats**, saved without identifier (17 → 18, 48 → 49, 50 → 51, 52 → 53, 54 → 55 and 56, 57 → 58 and 59: `paired_stats`, `item.rs`), until the identifier 511.

So:

- **Independent of the format**: a new unique, set item, set or runeword is only a number (12 or 16 bits) in the item; the reading goes on even when the number is unknown, and the tables of `d2r-core` only give its name, set bonuses and requirements. New combinations or values of existing stats are data of the item.
- **Dependent on the codec tables**: a new base code (the reader does not know which fields follow nor their widths) and a new stat or a stat whose width changed (the reader does not know how many bits its value takes). The reading cannot go on: the item list that holds the item and the lists after it are lost, the lists read before it are kept (in a shared stash, only that tab's list: `read_d2i` reads each tab on its own); updating `donnees/codec/` is enough, with no code change, unless the new stat is saved with paired stats (see [Case 2](#case-2-new-base-or-new-stat-of-a-known-kind)).
- **The format itself** (version 97 to 105 at offset 4 of the file) changes only when Blizzard changes the layout (sections, header, new per-item fields), with major patches rather than content additions; that needs code (`CodecTables::for_version`, `character.rs` / `stash.rs`): [new-save-format.md](new-save-format.md).

The width of a stat in an **item** is `Save Bits` (with `Save Add` and `Save Param Bits`); `CSvBits` is its width in the **character's statistics** section of a `.d2s` (`character.rs`, `read_stats`), a different place.

## What a patch changes and how it shows today

What the application reads from a save and what it takes from the embedded tables (user's question, 2026-12-15): the **rolled values of each item come from the save** (each property is saved as a stat identifier and its value; so are the rolled defense, the runeword stats, the own set bonuses, the sockets, ethereal…), so two copies of an item from before and after a patch each show their own values. The **tables give what every item of a kind shares**: names, property texts, requirements, base damage of weapons, whole-set bonuses, mercenary statistics; they are those of the embedded game version, the way the game recomputes them from its current tables. A patch only needs work when it adds something the embedded tables do not know. How each case shows today (read from the code):

| What the patch changes | What the application does | How it shows |
|---|---|---|
| **New save format version** (106 or later) | Not refused: `read_d2s` refuses only a version below 97, and `CodecTables::for_version` reads every version from 104 on with the tables of `donnees/codec/105/` (98 and below: `97/`, 99 to 103: `99/`) | If the layout did not change, the save reads normally. If a section moved, its marker is not found: the save is unreadable (`MissingSection`). If the item format changed, the item list fails (`item_error`). **Limit**: every header field is read before the `Woo!` marker is checked, so a field that changes width shifts the marker and is caught (`MissingSection`); only a field that moves without changing the total size is read wrongly without an error ([new-save-format.md](new-save-format.md)); check the character's name, class, level and statistics against the game |
| **New item base** (code unknown to `armor.txt` / `weapons.txt` / `misc.txt` of the codec) | `CodecTables::item` returns `UnknownItem` (`d2r-save/src/codec_tables.rs`, called from `item.rs`, `read_compact`); the bits of the following items cannot be aligned either, so the item list that holds it fails, with the lists after it (`read_item_list` and `read_items` of `character.rs`: inventory, then corpses, mercenary, golem); the lists read before are kept, and in a shared stash only that tab's list is lost | Error of the file in the Scans tab ("Item 'xyz' unreadable (bit …): Unknown item: 'xyz'", `error.read.unknownItem` wrapped in `error.read.unreadableItem`), the other saves are read (`EF-SCAN-03`) |
| **New stat** (identifier unknown to `itemstatcost.txt` of the codec), or a stat whose item width (`Save Bits`, `Save Add`, `Save Param Bits`) changed | `UnknownStat` (`codec_tables.rs`, called from `item.rs`, `read_stats`), or a misalignment that fails a little further; the item list fails as above | Error of the file ("Item '…' unreadable (bit …): Unknown stat: 512") |
| **New unique, set item, set or runeword** (row unknown to the tables of `d2r-core`) | No error: `own_name` finds no row and the item is named by its base (`describe/name.rs`); its properties are shown from the save; `uniqueId` / `setItemId` of its `DescribedItem` are `null` | Wrong name (the base's), no set bonuses for an unknown set, required level from the base only, image of the base |
| **New stat with a known description function, but its string key missing** from `strings/` | `ItemDescriber::text` returns the key itself when the string table does not have it (`describe/item_describer.rs`, `string_table.rs`, `StringTable::get`) | A property line showing the raw key (`ModStr9z`) |
| **New stat without description** (`descfunc` empty or 0) | No line (`describe/stat.rs`, `stat_text`) | Nothing on the card (like the game) |
| **New description function** (a `descfunc` the describer does not know) | Falls into the default arm of `describe` (`describe/stat.rs`): the text formatted with the value, followed by `descstr2` | A line that may be wrong: the value where the text has a `%d`, no value if the text has no `%`, no skill, class or monster name |
| **Changed values in a table** (requirement, set bonus, mercenary) | The embedded values are used | The card or the statistics show the values of the old version until the table is updated |
| **New image** (a new base, unique or set item, or a unique or set item given its own image) | The front end chooses the image from its own folders (`frontend/src/itemIcons.ts`, `itemTypeIcons.ts`): a unique or set item without an entry in `assets/uniques/index.json` takes the image of its base; a base code without an image in `assets/bases/` (`index.json`) gets the pictogram of its category (`itemTypeIcons.ts`) | No error: a generic image until the image is added |

What a patch does not change: the **identifier of an item** is the game's own identifier, saved with the item (Backlog task TASK-49), so an item keeps its id across a patch; its favourite lists (`favourites/`) and its place in the move buffer (`move-buffer.json`), which reference it by that id, stay valid. A favourite entry also keeps the snapshot of its name and image taken when it was added or last refreshed (refreshed after each scan), so an item made unreadable by a patch still shows in its lists as "Not found" with its last known place.

## General procedure after a patch

These steps apply to every case of the [table](#impact-of-a-game-change-by-layer); the case procedures add their own steps between 5 and 7.

1. **Spot the problem**: the Scans tab lists the unreadable files with their reason (unknown item code, unknown stat, missing section, end of file), so does the log (`logs/d2r-save-manager.log` of the data folder). Note the save version (4 bytes at offset 4 of the `.d2s`, little-endian: `od -An -tu4 -j4 -N4 <file>.d2s`) and the game version. Pick the case with the [symptom table](#impact-of-a-game-change-by-layer).
2. **Work on a copy**, never on the real saves (see [Running without touching the real saves](../development/development.md#running-without-touching-the-real-saves) and `CLAUDE.md`): copy the saves that fail, and a save made with the new version, to a temporary folder. A save that should become a reference save (`backend/testdata/saves/`) is committed only with the user's approval.
3. **Get the new tables** from the [sources](#sources-of-the-game-tables) (D2ItemToolkit, d2data, or the game's archives read with CascLib, read-only), for the game version of the patch, into a temporary folder outside the repository. Note the commit of each source.
4. **Compare** the new tables with the embedded ones ([how](#comparing-a-new-table-with-the-embedded-one)), on the columns the application reads ([Where each table is read](#where-each-table-is-read)). Report every difference to the user before replacing anything (rows added, changed, removed or moved, widths changed).
5. **Branch and test first**: the work goes on a feature branch `feature/<short-name>` created from `main` (CLAUDE.md, "One branch per feature") and follows strict TDD: for data, first the test that asserts the new value (red with the old table), then the new table (green).
6. **Replace the files**, keeping their format exactly ([conversion](#converting-the-source-data)): same columns, same order of rows, tab-separated, CRLF for `.txt`, compact JSON for the strings.
7. **Tests and golden files**: run the [full checks](#running-the-tests); regenerate the golden files when the output changes on purpose and review the diff line by line ([Golden files](#golden-files)).
8. **Run on the copy** and compare with the game ([Checks](#checks)).
9. **Documents**: [Documents to update](#documents-to-update), then the merge into `main` and, on request, a release.

### Converting the source data

- **Whole game files** (codec tables, `uniqueitems.txt`, `setitems.txt`, `sets.txt`, `runes.txt`, the affix tables, `skills.txt`…): copy the new file as it is. If the source gives it with LF endings, convert it to CRLF (`sed 's/$/\r/'` on a file that has no `\r`, or `unix2dos`), and check with `file <name>.txt` ("with CRLF line terminators"). Do not sort, filter or reformat rows: several tables are keyed by row position.
- **d2data JSON** (`gems.json`, `properties.json`, `experience.json`): each file is an object whose values are the rows, each row an object column → value with a `lineNumber`. Write the header with the columns the embedded file has (its first line), then one line per row in `lineNumber` order, each cell the value of that column (`0` stays `0`, an absent key gives an empty cell), joined by tabs, ended by CRLF. A sketch (Python, on files in a temporary folder):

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

  Diff the result with the embedded file: the rows the patch did not touch must come out identical before you trust it.
- **D2ItemToolkit strings** (`data/d2r/strings/<file>.json`): keep, for each entry, only `id`, `Key`, `enUS`, `frFR`, in this order, written as compact UTF-8 JSON without BOM and without a final line feed: `json.dump([{k: e.get(k) for k in ('id', 'Key', 'enUS', 'frFR')} for e in entries], out, ensure_ascii=False, separators=(',', ':'))`. `quests.json` and `levels.json` keep only the quest titles and waypoint areas (see the sources above).

### Comparing a new table with the embedded one

Save this script as `compare_table.py` in a temporary folder outside the repository:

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

```bash
E=backend/crates/d2r-core/donnees/excel
python3 compare_table.py $E/uniqueitems.txt new/uniqueitems.txt '*ID'                # every column
python3 compare_table.py $E/uniqueitems.txt new/uniqueitems.txt '*ID' 'index,code,lvl req'
python3 compare_table.py $E/magicprefix.txt new/magicprefix.txt '#'                  # by row position
```

The last line it prints gives the number of rows of both files. A row without a key (the `Expansion` separators of `uniqueitems.txt` and `setitems.txt`) is compared too, under `(no *ID)` and its first cell. A column the file does not have stops the script with the list of those it has.

For a table keyed by row position, every old row must still be at the same position: a row inserted in the middle shows as a `changed` line for every row after it, and shifts every saved id. The comparison of 2026-12-12 found d2data identical for `hireling`, and different on `uniqueitems` / `setitems` / `sets` only for the rows of ladder seasons 15 and 16, none touching strength or dexterity (see `business-rules.md`, "Active items").

## Case 1: content in existing categories

A new unique, set item, set, runeword, magic or rare affix, or changed values or strings, for bases, stats and types the application already knows. **Data only**: no Rust or TypeScript code, no API change.

### Backend

1. **Tests first** (red): in the `#[cfg(test)] mod tests` of the reader, extend the test that checks the game tables with the new row, as the reader returns it:
   - a unique: `uniques_of_the_game` in `backend/crates/d2r-core/src/uniques_and_sets.rs` (`UniquesAndSets::game().unique(<*ID>)` has the new `name_key`, `code`, `level_req`, `carry_group`);
   - a set item or a set: `sets_of_the_game` and `bonuses_of_the_sets_of_the_game` (same file: `set_item(<*ID>)`, `set_members("<set index>")`, `set_bonuses("<set index>")`);
   - a runeword: `runewords_of_the_game` in `runewords.rs` (`Runewords::game().runeword(<string id>)` gives the new `name_key`);
   - an affix: the tests of `affixes.rs` (`magic_prefix_key(<row>)`, `rare_affix_key(<n>)`…);
   - a gem or rune bonus: `gems.rs`; a property code: `properties.rs`;
   - a string: `string_table.rs` (`StringTable::game().get("<Key>", Language::Fr)`);
   - a name as the describer gives it: `describe/name.rs` (`a_unique_is_named_by_its_row`, `a_set_item_is_named_by_its_row`) when the new row makes a better example.
2. **Replace the tables** of `backend/crates/d2r-core/donnees/excel/` that changed, and the strings of `donnees/strings/`, together:
   - a new unique or set item needs its **name string** (`index` → `item-names.json`), a new set its `name` string, a new runeword its `Name` key in `item-runes.json` **with the game's `id`** (D2R saves the runeword as that string id);
   - a new set item or unique on a **new base** needs that base in the codec tables first (Case 2);
   - a new property code used by `sets.txt` or `gems.txt` needs its row in `properties.txt` (converted from d2data);
   - a changed or new **property text** (`descstrpos` key) goes into `item-modifiers.json`.
3. Run the `d2r-core` tests (`cargo.exe test -p d2r-core`): the test of step 1 turns green; tests that pin old game values (`reads_the_item_bases_of_the_game_tables`, requirements, set bonuses) may fail when the patch changed those values: check each failure against the patch notes, and change the expected value only when the patch explains it.
4. **Golden files** ([below](#golden-files)): `describe/en|fr/*.json` change if a reference save holds an item whose row or text changed; `api/en|fr/set-*.json` if a set of the index gained a member or bonuses; `describe/stats/*.json` if a stat text changed.

### Front end

5. **Own image** of a new unique or set item, only when its `invfile` (in `uniqueitems.txt` / `setitems.txt`) differs from its base's ([Item images](#item-images-front-end)).
6. **Badges**: the status icons of charms, jewels, rings and amulets come from the statistics (`d2r-core` `describe/badges.rs`, `BadgeStat::of_stat`, by stat identifier), not from the texts: a changed text has no effect on them. A new statistic that deserves an icon: a `BadgeStat`, its stat identifier, `openapi.yaml`, then its drawing in `STAT_BADGES` of `frontend/src/itemBadges.ts` (`vue-tsc` asks for it once the type of `api.ts` has it).

## Case 2: new base or new stat of a known kind

### A new base (weapon, armour, misc item) of a known type

A base whose `type` is an existing code of `itemtypes.txt`, or a new type code whose `Equiv1` / `Equiv2` lead to an existing one (otherwise: [new-item-type.md](new-item-type.md)).

1. **Test first**: in `backend/crates/d2r-save/src/codec_tables.rs`, extend `reads_the_item_bases_of_the_game_tables` (or `picks_the_tables_by_version`, which already checks that `wa1` exists only in 105) with the new code and its expected `ItemBase` families; in `backend/crates/d2r-core/src/codec_tables.rs`, a test on `CodecTables::game().item("<code>")` (category, tier, `inv_width` / `inv_height`, `misc_item`).
2. **Replace** `weapons.txt`, `armor.txt`, `misc.txt` and `itemtypes.txt` of `backend/crates/d2r-save/donnees/codec/105/` (whole files). The `105/` folder serves every version from 104 on: if the patch changed a width an older save of the same version relies on, it needs a new folder and a version split ([new-save-format.md](new-save-format.md)).
3. **Name**: the `namestr` key of the base goes into `strings/item-names.json` (otherwise the card shows the key).
4. **Hidden items** (`RG-OBJ-01`): a base whose type descends from `poti`, `book`, `scro`, `key`, `bowq`, `xboq`, `tpot` or `play` is hidden automatically (`MISC_ITEM_TYPES`, `d2r-core/src/codec_tables.rs`). A new **real quest item** (type `ques`) is hidden only if its code is added to `REAL_QUEST_ITEMS` (`codec_tables.rs`, with the array length), with a test in the same file and `business-rules.md` ("Miscellaneous items") updated.
5. **A rune, gem or material** (shared stash Runes / Gems / Materials tabs): the order and the sub-groups of the stacks are in `frontend/src/components/StashDetail.vue` (`stackOrder`, `subgroupOf`, `MATERIALS`): a rune `r34` fits `/^r\d\d$/`, a gem follows `g[cfslp][vybgrw]`; a new material code falls into the `other` sub-group, sorted last, until it is added to a list of `MATERIALS` (or a new list, with its `stash.sub.<key>` key in every `locales/<code>.ts`), with a test in `StashDetail.test.ts`. Its icon goes into `frontend/src/assets/items/<code>.png` (named by the code, see `assets/items/README.md`).
6. **Image** of the base ([Item images](#item-images-front-end)).
7. Golden files: unchanged unless a reference save holds the base.

### A new stat of a known kind

A stat read like the existing ones (an identifier, a layer, a value) and described by a description function the describer already handles: 5, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 22, 23, 24, 27, 28, 29 (`describe/stat.rs`, `describe`).

1. **Test first**:
   - reading: in `backend/crates/d2r-save/src/codec_tables.rs`, `reads_the_stat_definitions_of_the_game_tables` (which already checks that 367 `heraldtier` exists in 105) with the new identifier and its `StatDefinition` (`Save Bits`, `Save Add`, `Save Param Bits`, `CSvBits`);
   - description: in `backend/crates/d2r-core/src/describe/stat.rs` `mod tests`, the identifier as a constant (in the `// itemstatcost.txt` block) and a test `texts(<ID>, <value>) == pair("<English text>", "<French text>")`, with the texts read in the game.
2. **Replace** `itemstatcost.txt` of `codec/105/`. Its strings (`descstrpos`, `descstrneg`, `descstr2`) go into `strings/item-modifiers.json` (or the file the source has them in).
3. **What needs code even for a "known kind"**:
   - a stat **saved with followers** (values without identifier after it, like the elemental damages): add its arm to `paired_stats` (`backend/crates/d2r-save/src/item.rs`), with a test in the `item.rs` tests built with the bit writer (see `subtracts_save_add_from_the_paired_stat`); without it, the reading misaligns;
   - a pair **described on one line** (minimum and maximum): add it to `ELEMENTAL_DAMAGES` (or a new `Pair`) in `describe/stats.rs`, with a test in that file's `mod tests`;
   - a stat **per character level** is recognised by its **name**: `stat_text` applies `per_level` only if `Stat` contains `perlevel` (`describe/stat.rs`), with `op param` as the shift; a per-level stat named otherwise needs that condition changed (on `op`, for example), with a test;
   - a stat in a **description group** (`dgrp`): `groups` (`describe/stats.rs`) assumes the group's function always gives a text (`.expect("text of a group")`): a group whose function can return `None` (13, 14) would panic;
   - a stat that changes the **character's statistics** (strength, dexterity, defense, resistances…): `d2r-core` `placement::attributes` and `statistics` read stats by identifier: see `business-rules.md` ("Active items", "Statistics of a wearer").
4. **Golden files**: `describe/stats/en.json` and `fr.json` hold every identifier from 0 to 519 (`STAT_COUNT`, `backend/crates/d2r-core/tests/golden_describe_stats.rs`); identifiers 368 to 519 are unknown to the current tables and give `lines: []`. The update mode rewrites the `lines` of the existing cases but **never adds cases**: for a new stat that is per level, or that has a layer (class, skill tab, skill, monster), add its cases by hand in both files before regenerating (copy the cases of a stat of the same function: levels 1, 50 and 99 for a per-level stat; the representative layers at value 7 for a stat with a parameter).

### Description functions (`descfunc`)

How a property line is built (`backend/crates/d2r-core/src/describe/`):

1. `describe_stats` (`stats.rs`) merges the stats of identical identifier and layer, builds the special lines first (enhanced damage when minimum and maximum are equal, primary / secondary damage ranges, the four elemental pairs, poison spread over its length, description groups such as "all resistances"), then calls `stat_text` for every stat not yet consumed, and sorts the lines by decreasing `descpriority` (stable sort).
2. `stat_text` (`stat.rs`) drops a stat without row or with `descfunc` 0, applies the per-level value, chooses `descstrneg` for a negative value and `descstrpos` otherwise, and calls `describe(func, key, str2, layer, value, language)`.
3. `describe` looks up the text of the key in the item language (`self.text`) and formats it with `text_format::format`, which handles the game's printf-like formats (`%d`, `%+d`, `%0`, `%1`, `%%`) and the French gender variants. **`descval` is not read**: in D2R the strings carry the place of the value themselves (`%+d to Strength`); function 12 is the only one that appends the value itself.

Functions handled (`stat.rs`, `describe`): 5 and 10 (value × 100 / 128), 11 (repair time), 12 (text, then `+value` over 1), 13 (all skills of the class of the layer), 14 (skill tab, `skill_tab_text`), 15 (chance to cast: value, level and skill from the layer), 16 and 28 (skill of the layer), 17 and 18 (value by time: bits 12 to 21 minus 256), 22 and 23 (monster of the layer, `monster_name`), 24 (charges), 27 (skill and its class, `class_skill_text`), 29 (absolute value, then `descstr2`), and every other value (19, and today any unknown function) through the default arm: the value formatted, then `descstr2`. The functions used by the 105 tables are 5, 11, 12, 13, 14, 15, 16, 17, 18, 19, 22, 23, 24, 27, 28, 29; list those of a new table with `tr -d '\r' < itemstatcost.txt | awk -F'\t' 'NR>1 && $39!="" {print $39}' | sort -n | uniq -c`, after checking that `descfunc` is still column 39 of the header (`head -1 itemstatcost.txt | tr '\t' '\n' | cat -n`).

**Adding a new function** (strict TDD, one increment):

1. Find what the game shows: the item card in the game, in English and French, for a few values (and layers, if the function uses the parameter); the community descriptions of the function (the data guides of `itemstatcost.txt`) for the rule.
2. **Red**: in `backend/crates/d2r-core/src/describe/stat.rs` `mod tests`, a test per behaviour of the function, either through a real stat that uses it (`texts(<ID>, <value>)`, the stat constant added to the `// itemstatcost.txt` block) or, like `function_10_takes_the_value_in_128ths_like_function_5`, by calling `describe` directly with an existing string key:

   ```rust
   #[test]
   fn function_30_shows_the_value_in_tenths() {
       let describer = ItemDescriber::game();
       assert_eq!(
           describer.describe(30, "<a key of item-modifiers.json>", "", 0, 25, En),
           Some("<the text the game shows>".to_owned())
       );
   }
   ```

   Cover every branch (negative value, zero, unknown layer): the gate requires 100% lines and branches, and `cargo-mutants` checks that each condition is tested.
3. **Green**: add the arm to the `match func` of `describe`, before the default arm; a function that needs a helper gets a private method next to `skill_tab_text` / `class_skill_text` (plain `fn`, not `pub`: the workspace denies `unreachable_pub`), and a function that has nothing to show returns `None` (`return None`, like 13 with a value of 0). No truncating `as` (`clippy::cast_possible_truncation`): use `i64::from` and `try_from`. A text the application writes itself (not a game string) goes into `backend/crates/d2r-core/translations/en.json` **and** `fr.json` (like `monster.returned`), never as an English / French pair in the code.
4. **Refactor**, then update the comment of the default arm ("function 19, the only other one of the tables") if it stops being true.
5. **Golden files**: regenerate `describe/stats/*.json` (after adding the cases of the stats that use the function, see above) and check that only these stats' lines changed.
6. **Documents**: `business-rules.md`, "Game rules about items", a rule for the function with its source (`itemstatcost.txt` `descfunc`, and "D2R behaviour" with what was checked in the game); `architecture.md` if a module was added.

## Item images (front end)

The back end sends, for each item, its `code`, its `category`, its `uniqueId` (`*ID` of `uniqueitems.txt`), its `setItemId` (`*ID` of `setitems.txt`) and its `graphic` (the image variant saved with the item) in `DescribedItem`; the front end picks the image. `itemImage` (`frontend/src/itemIcons.ts`) tries, in order:

1. `assets/items/<code>.png`: runes, gems and materials, named by their code;
2. for a charm, ring, amulet or jewel (codes of `VARIANTS`: `cm1`, `cm2`, `cm3`, `cs2`, `rin`, `amu`, `jew`), the own image of the unique in `assets/charms/index.json` or `assets/jewelry/index.json` (`uniques`: `uniqueId` → image name), else the variant `graphic % <number of variants>`;
3. the own image of a unique or set item: `assets/uniques/index.json` (`uniques`: `uniqueId` → name, `sets`: `setItemId` → name) → `assets/uniques/<name>.png`;
4. the base image: `assets/bases/index.json` (`code` → name, several codes sharing one image) → `assets/bases/<name>.png`.

Without an image, `itemTypeIcon` (`frontend/src/itemTypeIcons.ts`) draws the pictogram of the code (`CODE_PATHS`), else of the category (`CATEGORY_PATHS`), else of `misc`.

To add an image:

| What | File | Entry |
|---|---|---|
| New base (weapon, armour, misc) | `frontend/src/assets/bases/<name>.png` | `"<code>": "<name>",` in `assets/bases/index.json` (one entry per line, codes in alphabetical order; an exceptional or elite version usually points to the normal image) |
| Unique or set item with its own image (`invfile` filled in `uniqueitems.txt` / `setitems.txt`, different from the base's) | `frontend/src/assets/uniques/<name>.png` | `"<*ID>": "<name>"` in `uniques` or `sets` of `assets/uniques/index.json` |
| Unique charm | `frontend/src/assets/charms/<name>.png` (or an existing variant) | `"<*ID>": "<name>"` in `uniques` of `assets/charms/index.json` |
| Unique ring, amulet or jewel with an imposed image | `frontend/src/assets/jewelry/<name>.png` | same, in `assets/jewelry/index.json` |
| Rune, gem, material | `frontend/src/assets/items/<code>.png` | none: the file name is the code |
| New variant of a charm, ring, amulet or jewel | the image in `assets/charms/` or `assets/jewelry/` | its place in the lists of `VARIANTS` (`itemIcons.ts`), in the game's order (checked on a screenshot of the game) |

Rules: PNG; the source and its rules recorded in the `README.md` of the folder (the images come from diablo2.io, `<name>_graphic.png`, renamed without the suffix; the READMEs of `frontend/src/assets/` stay in French, like the rest of the front end); the README "Sources and licences" lists the image sources. Tests: `frontend/src/itemIcons.test.ts` and `itemTypeIcons.test.ts` (an entry added to an `index.json` is data, covered by the existing tests; add an assertion when a rule changes, for example a new code in `VARIANTS`).

## Golden files

`backend/testdata/golden/` (see `backend/testdata/golden/README.md`) holds the reading, the description and the API answers of the reference saves. After an intended change of the output:

```bash
export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
cd backend
D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast
# a second time if a test that only reads golden files ran before its writer and failed
git diff testdata/golden
```

Review the diff line by line: every changed line must be explained by the patch (a new name, a new text, a new value). Which files a data change touches:

| Change | Golden files |
|---|---|
| A stat text, a new stat, a new `descfunc` | `describe/stats/en.json`, `fr.json` |
| A name, a requirement, a property text of an item of a reference save | `describe/en|fr/<save>.json`, `api/en|fr/character-*.json`, `stash-*.json`, `items-*.json`, `item-*.json` |
| Members or bonuses of a set of the index (Aldur, Immortal King, Mavina) | `api/en|fr/set-*.json` |
| A new codec field read | `parse/<save>.json` (and the contract if it reaches the API: [new-item-quality-or-field.md](new-item-quality-or-field.md)) |

A data case (1 or 2) changes no DTO: `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` stay as they are (check that they are still identical with `cmp`).

## Checks

These steps are common to every procedure of this folder; the others link to them.

### Running the tests

```bash
export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
export PATH="$(ls -d ~/.local/opt/node-v*/bin | tail -1):$PATH"   # Node.js is not on the default WSL PATH
(cd backend && cargo.exe xtask verify --without-mutants)         # fmt, clippy, tests, coverage, ledgers, cargo deny: ends with GATES OK
(cd frontend && npm run test:coverage && npm run build)          # for a front-end change; the build checks the types
cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml     # the two copies of the contract are identical
```

While working, one crate or one test is enough: `cargo.exe test -p d2r-core <part of the test name>` (from `backend/`), `npx vitest run src/<module>.test.ts` (from `frontend/`).

### Running on a copy of the saves

Copy the saves that failed and a save of the new version to a temporary folder, never run on the real saves. Use a temporary settings file (its folder becomes the data folder), a port other than 8080, no tray icon and a copy of `frontend/dist/`:

```bash
cd backend
cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
  --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192 --d2r.tray=false \
  --d2r.web-dir='C:/path/to/copy-of-dist/'
# stop it, with the SAME settings file: without it, --quit stops the instance you use every day
cargo.exe run --release -p d2r-server -- --quit --d2r.settings-file='C:\path\to\tmp\settings.json'
```

Open `http://127.0.0.1:18192` in a Windows browser; from WSL, use `/mnt/c/Windows/System32/curl.exe http://127.0.0.1:18192/api/…`. More: [Running without touching the real saves](../development/development.md#running-without-touching-the-real-saves).

### Comparing with the game

The Scans tab shows no error for the files that failed; the new items show their own name, their image, every property of their in-game card (in English and in French, through the item language), their required level, strength and dexterity; a set shows its new members and bonuses (set view); a new material lands in its sub-group. A check that needs the game and cannot be done now goes into a Backlog task of type `game-check`.

## Documents to update

| Document | When | What to write |
|---|---|---|
| `README.md` | always | "Sources and licences": the source commits and dates; the game version the tables come from |
| `backend/crates/*/donnees/LICENSE-*.txt` | the source's notice names a commit | the commit |
| `doc/functional/business-rules.md` | a table source or commit changed; a rule taken from a table changed or was added (new `descfunc`, new hidden item, new paired stat) | the rule with its source (table and column, or "D2R behaviour") |
| `doc/functional/functional-specification.md` | a visible behaviour changed (a new kind of hidden item, `RG-OBJ-01`) | the requirement |
| `doc/technical/architecture.md` | a module or a file added to `d2r-core` / `d2r-save` | the tree and the table |
| `doc/development/testing.md` | tests added or changed (once the checks are green) | "Current state" |
| `doc/functional/user-guide.md` (and its PDF) | a supported version or a known limitation changed | "Limitations"; regenerate `frontend/public/user-guide.pdf` |
| This file | a source, a commit, a table, a function or a step changed | the section concerned |
| `CLAUDE.md` | a convention or a pitfall changed (supported versions) | the landmark |

## Pitfalls

- **Row position is a key** for `magicprefix.txt`, `magicsuffix.txt`, `rareprefix.txt`, `raresuffix.txt`, `lowqualityitems.txt` and `automagic.txt`: the saved number is the row. Never sort, filter or delete a row; a blank line is ignored by `TxtTable`, so it would shift the following rows compared with the game.
- **A runeword is found by its string id** (`item-runes.json` `id`), and `Runewords::parse` **panics** if a `Name` of `runes.txt` is missing from the strings (`runewords.rs`): replace `runes.txt` and `item-runes.json` together.
- **A read item or a set item whose base is unknown to the codec panics** in the description (`describe/described_item.rs`, `describe_item` and `set_members`, `name.rs`: `expect("base of a read item")`, `expect("base of a set item")`): update the codec tables before or with `setitems.txt`.
- **One codec folder serves several versions**: replacing `codec/105/` also changes how saves of 104 and 105 are read. If a width changed, keep the old files for the old versions ([new-save-format.md](new-save-format.md)).
- **`descval` is not read**: the strings carry the value. A new string without `%` shows no value through the default arm.
- **Per-level stats are found by their name** (`perlevel` in `Stat`).
- **A missing string shows its key**, not an error: look for raw keys (`Mod…`, `str…`) in the golden diff and on the screen.
- **Two languages**: the game strings feed the item language (`itemLanguage`), not the interface language; check the card with the item language in English, then in French. A new `translations/*.json` text needs both files, same keys, sorted.
- **Hidden items** (`RG-OBJ-01`): a new misc or quest base is hidden or listed according to its type and `REAL_QUEST_ITEMS`; check it with `showMiscItems` off and on.
- **Badges** follow the stat identifiers of `itemstatcost.txt`: a renumbered stat changes or removes an icon (`describe/badges.rs`).
- **Golden files**: the stats golden file adds no case by itself; a key added to a golden JSON written by a test goes in its alphabetical place; `testdata/**` and `donnees/**` are `-text`, so their line endings are kept as written.
- **Format of the files**: CRLF for `.txt`, no BOM, compact JSON without final line feed for the strings; `git diff --stat` showing a whole file changed usually means wrong line endings.
- **Windows only**: the backend reads no WSL path; run the server and `--quit` with Windows paths.

## Checklist

- [ ] Problem spotted (Scans tab, log), save version and game version noted, case chosen in the table
- [ ] Copy of the saves made; nothing run on the real saves
- [ ] New tables fetched, source commits noted
- [ ] Tables compared on the columns read; differences reported to the user before replacing
- [ ] Feature branch created; tests written first (red), then the tables replaced (green)
- [ ] Row order kept for the position-keyed tables; CRLF / JSON format kept
- [ ] Strings added with the rows that need them (names, property texts, runeword `id`)
- [ ] Code for the exceptions: `paired_stats`, a new `descfunc` arm, `REAL_QUEST_ITEMS`, a per-level stat not named `perlevel`, the material lists
- [ ] Images added (`assets/bases/`, `assets/uniques/`, `assets/charms/`, `assets/jewelry/`, `assets/items/`) with their `index.json` and README
- [ ] Golden files regenerated (stats cases added by hand when needed), diff reviewed; the two `openapi.yaml` identical
- [ ] Checks green (`xtask verify --without-mutants`, `npm run test:coverage`, `npm run build`)
- [ ] Run on a copy, compared with the game; `--quit` with the same settings file
- [ ] Documents updated (README sources, `LICENSE-*.txt`, `business-rules.md`, this file…); the remaining game checks in a `game-check` Backlog task
