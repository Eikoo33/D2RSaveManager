# Updating the game data after a D2R patch

[← Index](../../llm.md)

Manual procedure (user request, 2026-12-15: manual procedures get their own section of the documentation, `doc/procedures/`). To follow after a patch of Diablo II: Resurrected, when the saves of the new version show read errors, unknown names or missing properties, or to keep the embedded tables up to date.

## Sources of the game tables

The game tables are embedded in the binary (`backend/crates/d2r-save/donnees/`, `backend/crates/d2r-core/donnees/`); their origins are listed in the README ("Sources and licences"). After a D2R patch, update them from these sources (user rule, 2026-12-12: keep this list as the place to look):

- **[blizzhackers/d2data](https://github.com/blizzhackers/d2data)** (MIT, "Diablo 2 Resurrected 3.0 JSON Data", folder `json/`): the source of `gems.txt`, `properties.txt` and `experience.txt` (`backend/crates/d2r-core/donnees/excel/`), converted from `json/gems.json`, `json/properties.json` and `json/experience.json`, keeping only the columns the application reads (every column for `experience.txt`; tab-separated, CRLF, in `lineNumber` order, so the `MaxLvl` row of `experience.txt` comes first); current commit `85b25c06` (2026-11-14). The repository also holds the other tables (`uniqueitems`, `setitems`, `sets`, `hireling`, `itemstatcost`…), useful to check a patch. Read it without cloning: `~/.local/opt/gh/bin/gh api "repos/blizzhackers/d2data/contents/json/<file>.json?ref=<commit>" --jq .content | base64 -d`; its last commits: `gh api "repos/blizzhackers/d2data/commits?path=json/<file>.json&per_page=3"`.
- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT): the Excel tables and strings (`data/d2r/strings/`; `quests.json` and `levels.json` are reduced to the 27 quest titles `qstsa<act>q<n>` and the 39 waypoint areas, matched on their `enUS` value, each copied string table keeping only `id`, `Key`, `enUS` and `frFR`, written as compact UTF-8 JSON without BOM); [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT): decoding tables of older save versions; [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel): reference.
- The game's own archives (`hireling.txt`, `automagic.txt`, extracted with [CascLib](https://github.com/ladislav-zezula/CascLib)): only read, never touch the game installation; running a home-built extractor needs the user's agreement.

## Refreshing the embedded tables

Procedure: (1) compare the new data with the embedded tables, cell by cell on the rows matched by `*ID` (the comparison of 2026-12-12 found d2data identical for `hireling`, and different on `uniqueitems` / `setitems` / `sets` only for the rows of ladder seasons 15 and 16, none touching strength or dexterity: see `business-rules.md`, "Active items"); report any difference to the user before replacing a table; (2) replace the files, keeping their format; (3) run the tests, regenerate the golden files if the output changes (see `backend/testdata/golden/README.md`) and review the diff; (4) update the commit and date in the README, in `donnees/LICENSE-*.txt` when the source's notice names it, in `business-rules.md` and here; (5) update the game version mentioned in the README.

## How an item is stored in a save

Why some game additions break the reading and others do not (user's question, 2026-12-17). An item of a `.d2s` / `.d2i` is a run of bits whose field widths are not written in the file: the reader must already know what it reads to find where a field ends (`backend/crates/d2r-save/src/item.rs`, `read_item`). In order:

1. 32 bits of flags (ethereal, socketed, runeword, personalized, compact…);
2. the format and the position, then the **code of the base** (`cap`, `amu`…), Huffman-coded;
3. for a complete item: the number of socketed items, the game identifier (32 bits), the item level, the **quality**;
4. depending on the quality, a **number**: superior or inferior row (3 bits), magic prefix and suffix (11 bits each), **set item** (12 bits), **unique** (12 bits), rare or crafted affixes; for a runeword, its **runeword** number (16 bits);
5. fields that depend on the **base**, found in `armor.txt` / `weapons.txt` / `misc.txt` of the codec: defense for an armor, durability, quantity for a stackable item, sockets;
6. the **list of stats**: each a 9-bit identifier then its value on the width given by `itemstatcost.txt` of the codec (`Save Bits`, plus its parameter bits), until the end marker.

So:

- **Independent of the format**: a new unique, set item, set or runeword is only a number (12 or 16 bits) in the item; the reading goes on even when the number is unknown, and the tables of `d2r-core` only give its name, set bonuses and requirements. New combinations or values of existing stats are data of the item.
- **Dependent on the codec tables**: a new base code (the reader does not know which fields follow nor their widths) and a new stat or a stat whose width changed (the reader does not know how many bits its value takes). The reading cannot go on, and the following items of the same file are lost; updating `donnees/codec/` is enough, with no code change.
- **The format itself** (version 97 to 105 at offset 4 of the file) changes only when Blizzard changes the layout (sections, header, new per-item fields), with major patches rather than content additions; that needs code (`CodecTables::for_version`, `character.rs` / `stash.rs`).

## When a patch adds an item, a stat or a save format

What the application reads from a save and what it takes from the embedded tables (user's question, 2026-12-15): the **rolled values of each item come from the save** (each property is saved as a stat identifier and its value; so are the rolled defense, the runeword stats, the own set bonuses, the sockets, ethereal…), so two copies of an item from before and after a patch each show their own values. The **tables give what every item of a kind shares**: names, property texts, requirements, base damage of weapons, whole-set bonuses, mercenary statistics; they are those of the embedded game version, the way the game recomputes them from its current tables. A patch only needs work when it adds something the embedded tables do not know. How each case shows today:

| What the patch changes | What the application does | How it shows |
|---|---|---|
| **New save format version** (106 or later) | Not refused: `read_d2s` refuses only a version below 97, and `CodecTables::for_version` reads every version from 104 on with the tables of `donnees/codec/105/` (98 and below: `97/`, 99 to 103: `99/`) | If the layout did not change, the save reads normally. If a section moved, its marker is not found: the save is unreadable (`MissingSection`). If the item format changed, the item list fails (`item_error`). **Limit**: a field of the header that changes width without a marker after it could be read wrongly without an error; check the character's name, class, level and statistics against the game |
| **New item base** (code unknown to `armor.txt` / `weapons.txt` / `misc.txt` of the codec) | The item cannot be read (`UnknownItem`); the bits of the following items cannot be aligned either, so the whole item list of that save or stash tab fails | Error of the file in the Scans tab ("unknown item code 'xyz'"), the other saves are read (`EF-SCAN-03`) |
| **New stat** (identifier unknown to `itemstatcost.txt` of the codec), or a stat whose saved width (`CSvBits`) changed | `UnknownStat`, or a misalignment that fails a little further; the item list fails as above | Error of the file ("unknown stat 512") |
| **New unique, set item, set or runeword** (row unknown to the tables of `d2r-core`) | No error: the item is named by its base (`describe/name.rs`), its properties are shown from the save | Wrong name (the base's), no set bonuses for an unknown set, required level from the base only |
| **New stat description or string** | No error: a stat without description gives no line (`describe/stats.rs`) | A property missing from the item's card |
| **Changed values in a table** (requirement, set bonus, mercenary) | The embedded values are used | The card or the statistics show the values of the old version until the table is updated |
| **New image** (a new base, unique or set item, or a unique or set item given its own image) | The front end chooses the image from its own folders (`frontend/src/itemIcons.ts`, `itemTypeIcons.ts`): a unique or set item without an entry in `assets/uniques/index.json` takes the image of its base; a base code without an image in `assets/bases/` (`index.json`) gets the pictogram of its category | No error: a generic image until the image is added |

What a patch does not change: the **identifier of an item** is the game's own identifier, saved with the item (Backlog task TASK-49), so an item keeps its id across a patch; its favourite lists (`favourites/`) and its place in the move buffer (`move-buffer.json`), which reference it by that id, stay valid. A favourite entry also keeps the snapshot of its name and image taken when it was added or last refreshed (refreshed after each scan), so an item made unreadable by a patch still shows in its lists as "Not found" with its last known place.

Manual procedure, after a patch:

1. **Spot the problem**: the Scans tab lists the unreadable files with their reason (unknown item code, unknown stat, missing section, end of file), so does the log (`logs/d2r-save-manager.log` of the data folder). Note the save version (4 bytes at offset 4 of the `.d2s`, little-endian) and the game version.
2. **Work on a copy**, never on the real saves (see [Running without touching the real saves](../development/development.md#running-without-touching-the-real-saves) and `CLAUDE.md`): copy the saves that fail, and a save made with the new version, to a temporary folder.
3. **Get the new tables** from the sources listed above (D2ItemToolkit, d2data, or the game's archives read with CascLib, read-only), for the game version of the patch.
4. **Codec tables** (`backend/crates/d2r-save/donnees/codec/`): if only items or stats were added, replace `armor.txt`, `weapons.txt`, `misc.txt`, `itemtypes.txt` and `itemstatcost.txt` of `105/`, keeping their format. If the save format changed (new version whose layout differs), add a folder `donnees/codec/<version>/` and an arm of `CodecTables::for_version`, and adapt `character.rs` / `stash.rs` to the new layout: this is code, developed in TDD like any feature (test from the new save, which goes into `backend/testdata/saves/` only with the user's approval).
5. **Description tables** (`backend/crates/d2r-core/donnees/excel/` and `strings/`): replace the tables and strings that changed (`uniqueitems.txt`, `setitems.txt`, `sets.txt`, `runes.txt`, `item-names.json`, `item-modifiers.json`…), keeping only the columns and keys the application reads, in the same format.
6. **Item images** (front end, optional): a new unique or set item whose own image differs from its base (`invfile` filled in `uniqueitems.txt` / `setitems.txt`) gets a PNG in `frontend/src/assets/uniques/` and an entry in its `index.json` (`uniques`: `uniqueId` → image, `sets`: `setItemId` → image; source and rules in `assets/uniques/README.md`); a unique charm, ring, amulet or jewel goes into `assets/charms/` or `assets/jewelry/`; a new base gets its image in `assets/bases/` and `index.json`. The front-end tests (`itemIcons.test.ts`, `itemTypeIcons.test.ts`) go through the runner.
7. **Check**: steps (1) to (4) of the procedure above (compare and report the differences to the user before replacing, tests through the runners, golden files regenerated and reviewed); then a server on the copy (`--d2r.saves-dir` on the copy, another port) to see that the saves that failed are read, and compare a few items with the game.
8. **Documents**: the supported versions ("versions 97 to 105" in the README, the user guide's known limitations, `architecture.md`, `CLAUDE.md`), the game version and the commits of the sources (README, `business-rules.md`, this file), then a release.
