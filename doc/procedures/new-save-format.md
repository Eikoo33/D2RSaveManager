# Supporting a new save format version

[← Index](../../llm.md)

Manual procedure for a **new save format version** of Diablo II: Resurrected.

**What it is**: the 32-bit version number goes above 105. Blizzard changed the **layout** of the file: header fields, sections, their markers, or the fields of an item. The version number lies:

- at offset 4 of a `.d2s` (a character);
- at offset 8 of each tab header of a `.d2i` (a shared stash).

**Symptoms today**:

- a character shown as unreadable in the Characters view and in the Scans tab, with one of these messages:
  - "Quests section not found" (or another section);
  - "Item section expected (JM), found 0x…";
  - "Unexpected end of file (bit …)";
  - "Item '…' unreadable (bit …): …";
- a shared stash whose tab is in error;
- or, worse, a character read without error whose name, level or statistics differ from the game.

**Not here**:

- the general steps of a patch (spot the problem in the Scans tab and the log, work on a copy, get the new game tables): see [game-data-update.md](game-data-update.md);
- a patch that only adds content (items, stats, uniques) without changing the layout: handled in [game-data-update.md](game-data-update.md).

Related procedures:

| Procedure | When |
|---|---|
| [new-item-quality-or-field.md](new-item-quality-or-field.md) | a new per-item field, when it must also be shown |
| [new-item-location.md](new-item-location.md) | a new section, more stash tabs, a new tab type |
| [new-class-or-skills.md](new-class-or-skills.md) | more skill bytes in the skills section |
| [new-item-type.md](new-item-type.md) | a new item type |
| [new-language.md](new-language.md) | a new language |
| [new-game-mode.md](new-game-mode.md) | a new kind of game: a new `game_version` whose characters are kept apart from the others |

## Background: the versions read today

Where the version is read:

| File | Read by | Where |
|---|---|---|
| `.d2s` | `read_d2s` (`backend/crates/d2r-save/src/character.rs`), which reads a `.d2s` with the codec tables of its version | bytes 4 to 7, little-endian |
| `.d2i` | `read_d2i` (`backend/crates/d2r-save/src/stash.rs`), which reads the tabs of a `.d2i` | bytes 8 to 11 of **each** tab header |

Bytes 4 to 7 of a `.d2i` tab hold a "format". It is 2 in the reference stash. The reader never reads it.

To look at a file by hand (on a copy):

```bash
od -An -tu4 -j4 -N4 Copy.d2s                  # .d2s version
od -An -tu4 -j8 -N4 ModernSharedStashSoftCoreV2.d2i  # version of the first tab of a .d2i
```

### Where the code depends on the version

The table below lists every rule that changes with the version, found by reading the code. To find the places, search `version` in these files:

- `character.rs` and `item.rs` of `backend/crates/d2r-save/src/`: the branches on the version, and the choice of the codec tables of a `.d2s`;
- `stash.rs` (same folder): `read_d2i` chooses the codec tables of each tab, from the version of that tab;
- `item_position.rs` (same folder): `read_one_item` reads the item to move alone. It chooses the codec tables of its version;
- `graft.rs` and `stash_graft.rs` (same folder): they refuse an item of another version;
- `save_codec.rs` of `backend/crates/d2r-game-data/src/`: `for_version`.

| Version | What changes | Where in the code |
|---|---|---|
| below 97 | `.d2s` refused: `ReadError::UnsupportedVersion` ("Unsupported save version: 96"). A `.d2i` tab is **not** checked | `character.rs` (`FIRST_VERSION`, `read_d2s`) |
| 97 | character name taken from the 16-byte legacy name of the header. Names of personalized items and ears on 7-bit characters | `character.rs`, `read_character_section`, `item.rs` (`read_name`) |
| up to 98 | codec tables of `donnees/codec/97/` | `d2r-game-data` `save_codec.rs` (`for_version`) |
| 99 to 103 | codec tables of `donnees/codec/99/` | same |
| up to 99 | no item chronicle, no stack size | `item.rs` (`read_chronicle`, `read_stack_size`) |
| 100 and 101 | stack size saved only for the 81 codes of `STACKABLE_V100` | `item.rs`, `read_stack_size` |
| 102 and later | stack size announced by one bit | `item.rs`, `read_stack_size` |
| up to 103 | header with a 16-byte legacy name after the active weapon; expansion taken from flag `0x20`; preview of 16 + … bytes and a 60-byte name | `character.rs`, `read_character_section` |
| 104 and later | no legacy name; preview of 6 × 8 + 6 × 4 bytes and a 96-byte name; expansion = game version > 1; codec tables of `donnees/codec/105/` | `character.rs`, `read_character_section`; `d2r-game-data` `save_codec.rs`, `for_version` |
| 105 and later (`> 104`) | item quantity announced by one bit (before: present for stackable bases only) | `item.rs` (`read_quantity`) |

What these functions do:

| Function or constant | File | What it does |
|---|---|---|
| `FIRST_VERSION` | `character.rs` | the lowest version read (97) |
| `read_character_section` | `character.rs` | reads the character header; returns the number of skill bytes |
| `for_version` | `save_codec.rs` of `d2r-game-data` | picks the codec tables of a save version |
| `read_name` | `item.rs` | name of a personalized item or an ear: 8-bit characters after version 97, 7-bit ones up to it |
| `read_chronicle` | `item.rs` | skips the item chronicle entries |
| `read_stack_size` | `item.rs` | stack size: never up to 99, for the codes of `STACKABLE_V100` in 100 and 101, announced by a bit afterwards |
| `STACKABLE_V100` | `item.rs` | the 81 codes whose stack size is saved in 100 and 101 |
| `read_quantity` | `item.rs` | 9-bit quantity: announced by a bit since 105, limited to stackable items before |

### Positions of the sections

Positions of the sections in the reference saves, found with `grep -obUa '<marker>' <file>`. They are the same in every save of a version, as long as the header does not change.

| Section (marker) | Bytes of the marker | v104+ (`Eikar.d2s`, v105) | v97 to 103 (`MuleItemV.d2s` v97, `MuleItemIII.d2s` v99) | Size read after it |
|---|---|---|---|---|
| Signature | `55 AA 55 AA` | 0 | 0 | version (4), file size (4, at 8), checksum (4, at 12) |
| Character header | — | 16 | 16 | fixed fields, `read_character_section` (`character.rs`) |
| Quests `Woo!` | `57 6F 6F 21` | 403 | 335 | 6 + 3 × 96 bytes (`QUESTS_HEADER_SIZE`, `QUESTS_PER_DIFFICULTY`) |
| Waypoints `WS` | `57 53` | 701 | 633 | 6 + 3 × 24 bytes |
| NPCs | `01 77` | 781 | 713 | 50 bytes skipped |
| Stats `gf` | `67 66` | 833 | 765 | 9-bit ids until `0x1FF`, values on `CSvBits` of `itemstatcost.txt` (the width of a stat in the character's statistics) |
| Skills `if` | `69 66` | 884 | 803 | header skill count (30) |
| Items `JM` | `4A 4D` | 916 | 835 | 16-bit count, then the items |
| Corpses `JM` | `4A 4D` | after the items | after the items | 16-bit count, 12 bytes and an item list per corpse |
| Mercenary `jf` | `6A 66` | expansion only | expansion only | an item list if the character has a mercenary |
| Golem `kf` | `6B 66` | expansion only | expansion only | a flag byte, then one item |

```mermaid
flowchart LR
  S[Signature 0] --> H[Header 16] --> Q["Quests Woo!"] --> W[Waypoints WS] --> N[NPCs] --> G[Stats gf] --> K[Skills if] --> I[Items JM] --> C[Corpses JM] --> M[Mercenary jf] --> L[Golem kf]
```

### Tabs of a `.d2i`

A `.d2i` is a sequence of tabs. Each tab has a 64-byte header (`stash.rs`, `HEADER_SIZE`). The `JM` item list follows it. A chronicle tab has no item list.

| Offset | Field |
|---|---|
| 0 | signature |
| 4 | format |
| 8 | version |
| 12 | gold |
| 16 | tab size on 16 bits, header included (`TAB_SIZE_OFFSET`) |
| 18 | season |
| 20 | type: 0 normal, 1 materials, 2 chronicle |

A `.d2i` has no file size and no checksum.

### Items

An item is a bit stream. The file does not hold the widths of its fields (see [game-data-update.md, "How an item is stored in a save"](game-data-update.md#how-an-item-is-stored-in-a-save)). Its parts, in order:

1. 32 bits of flags.
2. 3 bits of format: the item format version. `read_format_and_position` (`item.rs`) reads them only to move forward, then reads the position.
3. The position, from bit 35 to bit 52 (`item_position.rs`, `POSITION_START`).
4. The Huffman code of the base: 4 characters of 2 to 9 bits each. The table `CODES` (`huffman.rs`) gives each character with its bits and its length.
5. The fields of `read_compact` / `read_complete` (`item.rs`). `read_compact` reads the rest of a compact item, `read_complete` the rest of a complete item.
6. Each item ends on a byte boundary. Its socketed items follow it.

## What happens today with a version above 105

Found by reading the code. Nothing refuses a version above 105:

1. `read_d2s` checks only the lower bound (`character.rs`): version 106 goes on.
2. `CodecTables::for_version` (`d2r-game-data` `save_codec.rs`) sends every version from 104 on to the `_` arm. This arm gives the tables of `donnees/codec/105/`. The test `picks_the_tables_by_version` (same file) pins this down: `for_version(u32::MAX)` is the 105 tables.
3. `read_character_section` (`character.rs`) reads the header with the `version >= 104` layout. Then the reader checks the marker of each section at the position reached. `expect_marker` (`character.rs`) reads this marker. Another value means the section is missing.

   | What changed | What happens |
   |---|---|
   | the header grew or shrank | the `Woo!` marker is not where expected. `ReadError::MissingSection { section: Quests }`: the file is unreadable ("Quests section not found") |
   | a field **moved inside the header without changing its total size** | nothing fails. The name, the class, the level, the flags or the mercenary are read from the wrong bytes |
   | the quests, waypoints or NPC sections changed size | the next marker is missing (`Waypoints`, `Npcs`, `Stats`) |
   | an unknown stat in the `gf` section | `read_stats` (`character.rs`) reads that section and returns `UnknownStat`, before the items. Fatal for the whole file |

   The moved field is the dangerous case: only a comparison with the game finds it.

   Every error up to and including the skills section is fatal:
   - `read_d2s` returns `Err`;
   - the scan builds an "unreadable" character (`d2r-app/src/scan/character_scan.rs`: class `?`, level 0, no item, `error` set);
   - it is shown in the Characters view and the Scans tab ([`EF-SCAN-03`](../functional/functional-specification.md#ef-scan-03));
   - the backup copies none of its files. It ends with an error, and its history names the save ([`EF-COP-01`](../functional/functional-specification.md#ef-cop-01)). The oldest backups are still deleted beyond the number kept ([`RG-COP-08`](../functional/functional-specification.md#rg-cop-08)). The last copies made before the patch can disappear this way.
4. The items are read with the 105 rules (quantity bit, stack-size bit, chronicle). An error there is **not** fatal:
   - it goes into `Character.item_error` (`character.rs`, `read_d2s`);
   - the item lists read before the failing one are kept;
   - the failing list and the lists after it are lost (`read_items`, which reads every item list of a character);
   - the scan reports it as the error of the character (`character_scan.rs`).

   If an item field was added or widened, the first item usually fails. The error is `UnreadableItem`, with its code and bit. On misaligned bits, it can also be `UnknownItem` / `UnknownStat` / `InvalidHuffmanCode` (no Huffman code matches the bits read). A field that changed meaning without changing width is read wrong, silently.
5. In a `.d2i`, `read_d2i` (`stash.rs`) never fails:
   - it stops at the first data that does not start with the signature, or whose size is 0;
   - it reads each tab's item list with `CodecTables::for_version(version)` of that tab (`stash.rs`);
   - it puts an item-list error in the tab's `error`, shown as the stash's error (`d2r-app/src/scan/stash_scan.rs`, `readable`);
   - a header longer than 64 bytes gives `ItemListExpected` ("Item section expected (JM), found 0x…").
6. The item move refuses:
   - any file whose items are not all read (`d2r-app/src/item_move/move_service.rs`, [`SAVE_UNREADABLE`](../technical/api.md#save-unreadable));
   - any move between two files (or tabs) of different versions: [`VERSION_MISMATCH`](../technical/api.md#version-mismatch). `check_target` (`move_service.rs`) returns it: it checks the list that receives the item. `graft.rs` and `stash_graft.rs` check the same rule again.

   Consequences:
   - a version-106 save that reads cleanly with the 105 rules can receive items from other 106 saves only;
   - the game rewrites a save in its current version when it loads it. Saves of 105 and 106 therefore coexist until each character is played once. They cannot exchange items.
7. The graft writes the file size at byte 8 and the checksum at byte 12 of the `.d2s`, whatever the version. `graft.rs` holds `SIZE_OFFSET`, `CHECKSUM_OFFSET`, and `sealed`, which computes them again.
   - If the new version moved them, a move would write a file the game rejects.
   - The move re-reads its result before writing (`move_service.rs`, `execute`). That check uses the same reader, so it would not see the problem.
8. Nothing to invalidate after a format change: a new binary reads everything again.
   - The parse cache (`d2r-app/src/scan/parse_cache.rs`) is in memory only, keyed by path, date and size.
   - The scan fingerprint (`scan/snapshot.rs`, `add_to_fingerprint`) uses paths, dates, sizes, languages and the [`showMiscItems`](../technical/configuration.md#showmiscitems) setting (whether hidden items are listed), not the version.
9. The description always uses the current tables, whatever the version of the save. `GAME_TABLES` (`d2r-game-data/src/codec_tables.rs`) holds one set per kind of game:

   | Kind of game | Constant (`codec_sources.rs`) | Folder |
   |---|---|---|
   | Expansion | `SOURCES_105_EXPANSION` | `donnees/codec/105-expansion/` |
   | Reign of the Warlock | `SOURCES_105` | `donnees/codec/105/` |

   The body slots of an item type use the set of Reign of the Warlock for both kinds (`TYPES` of `d2r-core/src/placement/equipment.rs`).

For a version **below** 97:

- `.d2s` refused with "Unsupported save version: N". `read_error_message` (`d2r-app/src/error_messages.rs`) writes this message from the key `error.read.unsupportedVersion` of `backend/crates/d2r-core/translations/en.json` / `fr.json`;
- a `.d2i` tab is read with the 97 tables, without check.

## Impact by layer

| Layer | Impact of a new format version |
|---|---|
| `d2r-save` | Always (see below) |
| `d2r-game-data` | When the codec tables changed (see below) |
| `d2r-core` | Only for a new `game_version` or a new error (see below) |
| `d2r-app` | A new `ReadError` variant or `Section`, or a decision to let items move between two versions (see below); otherwise none |
| `d2r-infra`, `d2r-http`, `d2r-server` | None. The version is data: no route nor setting depends on it |
| Front/back interface | None for the format itself; golden files change (see below) |
| Front internal | None for the format; only for a new `gameVersion` (see below) |

**`d2r-save`**, always:

| File | What changes |
|---|---|
| `character.rs` | version branches for the header and the sections |
| `item.rs` | version branches for the item fields |
| `stash.rs` | version branches for the tab header |
| `graft.rs` / `stash_graft.rs` / `item_position.rs` | when the size, the checksum, the tab header or the item position moved |
| `error.rs` | a new error or section |
| doc comments that say "97 to 105" | `lib.rs`, `character.rs`, `item.rs`, `item_position.rs` |

**`d2r-game-data`**, when the codec tables changed:

| File | What changes |
|---|---|
| `donnees/codec/<version>/` | a new folder with the five files |
| `codec_sources.rs` | a new constant `SOURCES_<version>`, which embeds this folder |
| `save_codec.rs` | a new static `TABLES_<version>`, and the arms of `for_version` |
| `codec_tables.rs` | the entry of Reign of the Warlock in `GAME_TABLES` takes the new constant, only when the description must use the new tables |
| `donnees/codec/105-expansion/` | its files are replaced, only when the tables of the Expansion changed. This folder describes items and never reads a save |

The body slots follow the entry of Reign of the Warlock only. `TYPES` of `placement/equipment.rs` (`d2r-core`) takes its item types from it.

**`d2r-core`**:

- a new `game_version` value (new expansion) → `scan_labels::game_version_label` and the `gameVersion.*` keys of `translations/en.json` and `fr.json`. `game_version_label` (`scan_labels.rs`) gives the name of the game version of a character. Its last arm is `_ => ""` today;
- a new `ReadError` variant or `Section` → its translation keys.

**`d2r-app`**:

- a new `ReadError` variant or `Section` → `error_messages.rs` and its tests:
  - `read_error_message`: the message of a save that could not be read;
  - `missing_section_key`: the key of the message of a missing section;
- a decision to let items move between two versions → `check_target` (`move_service.rs`);
- otherwise none: `saveVersion` is copied from `Character.version` (`character_scan.rs`).

**Front/back interface**:

- none for the format itself: `CharacterInfo.saveVersion` is an integer (`doc/technical/openapi.yaml`, `saveVersion: { type: integer, format: int32, minimum: 0 }`);
- golden files:
  - `parse/` and `describe/` get files for each new reference save;
  - **every** `api/` golden file that lists characters, counts items or searches changes. The replay copies every save of `backend/testdata/saves/` (`d2r-server/tests/golden_replay.rs`, `d2r-app/tests/golden_api.rs`, `reference_saves`).

**Front internal**:

- none for the format: `saveVersion` (`frontend/src/api.ts`) is not displayed;
- for a new `gameVersion` only: `CharacterDetail.vue` shows `gameVersionLabel` (empty for an unknown value).

## Procedure

A format version is a feature (code, TDD). Before starting:

1. Ask the user.
2. Create a Backlog task with the `backlog` CLI:
   - type `feature`;
   - labels `backend`, `game-data`;
   - milestone of the target release;
   - acceptance criteria such as "a v106 reference save reads with the values the game shows".
3. Work on a branch `feature/save-format-<version>` created from `main` (see `CLAUDE.md`, "One branch per feature").

The commands are in [Running the tests](game-data-update.md#running-the-tests).

```mermaid
flowchart TD
  A[1 Saves of the new version] --> B[2 Layout differences]
  B --> C[3 Codec tables]
  C --> D[4 Header and sections]
  D --> E[5 Item fields]
  E --> F[6 Shared stash tabs]
  F --> G[7 Errors and messages]
  G --> H[8 Moving items]
  H --> I[9 Reference saves, golden files]
  I --> J[10 Front end]
  J --> K[11 Checks]
  K --> L[12 Documents]
```

### 1. Get saves of the new version (with the user's approval)

1. Never open nor modify the real saves (`C:\Users\*\Saved Games\Diablo II Resurrected`). Ask the user for **copies**:
   - ideally a **pair**: the same character saved by the previous game version (version 105), then after one game in the new version. Nothing changes in between (same items, same position);
   - also a mule with many item kinds;
   - a character with a mercenary (expansion);
   - a dead or hardcore one;
   - a `.d2i` shared stash (normal tabs, materials tab).
2. Note in the game, for each character, the expected values of the tests:
   - name, class, level;
   - hardcore / dead / ladder;
   - gold, stash gold;
   - strength, dexterity, life, mana, experience;
   - mercenary type and level;
   - a few items with their exact properties and positions.
3. Only with the user's explicit approval, copy the chosen saves into `backend/testdata/saves/`.
   1. They are binary, `-text` in `backend/.gitattributes`. Check with:

      ```bash
      git check-attr -a backend/testdata/saves/<file>
      ```

   2. They are never modified afterwards. A case that no save reaches is tested with bytes built by the test, or with an in-memory altered copy. The test builds these bytes with `BitWriter` (`backend/crates/d2r-save/src/bit_writer.rs`), which writes bits the way the reader reads them.
   3. Record the addition and its approval date in `doc/development/testing.md` ("Reference saves", section "Test levels").

### 2. Find the layout differences

Work in a temporary folder outside the repository, on copies.

1. **Version and size**:
   - version: `od -An -tu4 -j4 -N4 new.d2s`;
   - file size: `od -An -tu4 -j8 -N4 new.d2s`. It must equal `stat -c%s new.d2s`. If not, the size moved;
   - for a `.d2i`, the header of the first tab: `od -An -tx1 -N64 new.d2i`. The version at 8, the size at 16 and the type at 20 must make sense.
2. **Section markers**: list where each marker lies in the old and the new file, and compare with [the table above](#positions-of-the-sections):

   ```bash
   for f in old.d2s new.d2s; do echo "== $f"; for m in 'Woo!' WS gf if JM jf kf; do printf '%s: ' "$m"; grep -obUa "$m" "$f" | head -3 | cut -d: -f1 | tr '\n' ' '; echo; done; done
   ```

   - `JM` can also appear inside item data: only the first hit is the item list.
   - A shift of the `Woo!` marker means the header changed size.
   - A shift between two markers means the section in between changed.
3. **Header bytes**: compare the first bytes up to `Woo!` side by side:

   ```bash
   cmp -l old.d2s new.d2s | head -50     # offsets are 1-based in cmp
   xxd -l 420 old.d2s > old.hex; xxd -l 420 new.d2s > new.hex; diff old.hex new.hex
   ```

   1. In a pair of the same character, the bytes that differ are the version (4), the size (8), the checksum (12), the save time, and the moved or new fields.
   2. Map each field read by `read_character_section` (`character.rs`) to its offset. From 104 on:

      | Offset | Field |
      |---|---|
      | 16 | weapon set in hand, 4 bytes (`Character.weapon_set_in_hand`): 0 is the tab I of the game, 1 is the tab II |
      | 20 | flags |
      | 24 | class |
      | 25 | stat count |
      | 26 | skill count |
      | 27 | level |
      | 28 | creation |
      | 32 | last save |
      | 36 | play time |
      | 40 | 16 skill hotkeys, 4 bytes each, skipped |
      | 104 | the four skill buttons, 4 bytes each: the pair of the set in hand, then the pair of the other set. `Character.skill_buttons` gives them in the order of the tabs |
      | then | 16 + 16 + 3 + 4 bytes skipped, the mercenary fields, the preview, then 8 bytes |

      Up to 103, the 16-byte legacy name comes after the active weapon. The fields after it lie 16 bytes further: the skill buttons are at 120.

   3. Check each field against the value the game shows.
   4. Check the weapon set in hand with two saves of one character, one with each tab in hand. The number at offset 16 changes. The items of slots 4 and 5 and those of slots 11 and 12 are exchanged, and so are the two pairs of buttons ([rule](../functional/calculation-engine.md#the-two-tabs-of-weapons)).
4. **Items**: from the `JM` of each file, compare the first item of the pair bit by bit.
   1. An item is read least-significant bit first. `BitReader` (`bit_reader.rs`) is the bit reader of the saves.
   2. Write a temporary failing test that reads the new file and prints `item_error` (code and bit of `UnreadableItem`). It tells where the reading stops.
   3. Compare the bits from the start of that item with the same item in the old file.
   4. Look for a new flag bit, a field announced by a new bit, a field that widened.
5. **Codec tables**: get `itemstatcost.txt`, `itemtypes.txt`, `weapons.txt`, `armor.txt`, `misc.txt` of the new game version (sources in [game-data-update.md](game-data-update.md#sources-of-the-game-tables)). Compare them with `backend/crates/d2r-game-data/donnees/codec/105/`. The reader uses the columns below. `parse_stats` and `parse_items` (`save_codec.rs`) and `ItemTypes` (`codec_sources.rs`) read them:

   | Table | Columns | What they are |
   |---|---|---|
   | `itemstatcost.txt` | `Save Bits`, `Save Add`, `Save Param Bits`, `CSvBits`, `*ID` / `ID` | widths of a stat in an item (value, offset, parameter) and in the character's statistics; identifier of the stat |
   | item tables (`weapons.txt`, `armor.txt`, `misc.txt`) | `code`, `type`, `stackable`, `quest`, `questdiffcheck` | base code, its type, non-zero when stackable, a quest item, saved with its quest difficulty |
   | `itemtypes.txt` | `Code`, `Equiv1`, `Equiv2` | type code and its parent types |

6. **Other readers**: the code already cites open-source parsers. They document their layouts by version: check them for the new one.

   | Parser | What it gives |
   |---|---|
   | [dschu012/d2s](https://github.com/dschu012/d2s) | `src/d2/versions/`, cited for the quest and waypoint offsets in `character.rs` |
   | [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) | MIT, source of the tables of the older versions |

   Never take code from a source whose licence is not allowed by `backend/deny.toml`. Take facts, and write them down with their source.
7. Write the differences in the Implementation Notes of the Backlog task: a table with offset or bit, old, new, how found. Ask the user about any field whose meaning is not certain.

### 3. Codec tables of the new version (`d2r-game-data`)

Compare the tables of the new game version with the present ones. What to do depends on what differs:

| What differs | What to do |
|---|---|
| A column that the reader uses | The whole step |
| Only columns of the description, or only the tables of the Expansion | Keep the `_` arm on the 105 tables. Replace the files as in [game-data-update.md](game-data-update.md), then go to step 4 |
| Nothing | Keep the `_` arm on the 105 tables, and go to step 4 |

1. **Test first** (`backend/crates/d2r-game-data/src/save_codec.rs`, module `tests`):
   - extend `picks_the_tables_by_version` so that `for_version(105)` and `for_version(104)` are still the 105 tables, and `for_version(106)` and `for_version(u32::MAX)` are a different object (`ptr::eq`);
   - extend `reads_the_stat_definitions_of_the_game_tables` and `reads_the_item_bases_of_the_game_tables` with 106. Both loop over versions. Add a value that only the new tables have (a stat width that changed, a new base).
2. Add the folder `backend/crates/d2r-game-data/donnees/codec/106/` with the five files, in the same format as `105/`:
   - tab-separated, same columns kept;
   - check the line endings with `file` and `git check-attr`: `crates/*/donnees/**` are `-text`.

   Add the source and commit to the README "Sources and licences". If the source requires it, add them to the `LICENSE-*.txt` of `backend/crates/d2r-game-data/donnees/` too.
3. In `codec_sources.rs`, add the constant that embeds the folder. The macro `sources!` embeds the five files of a `donnees/codec/` folder:

   ```rust
   pub(crate) const SOURCES_106: CodecSources<'static> = sources!("106");
   ```

4. In `save_codec.rs`:
   1. Add a `static TABLES_106: LazyLock<CodecTables>` built from `SOURCES_106`, like `TABLES_105`.
   2. Add the arms:

      ```rust
      match version {
          0..=98 => LazyLock::force(&TABLES_97),
          99..=103 => LazyLock::force(&TABLES_99),
          104..=105 => LazyLock::force(&TABLES_105),
          _ => LazyLock::force(&TABLES_106),
      }
      ```

   3. Update the doc comment of `for_version`.
5. **Current tables of the description**: when the new tables become the current ones, the description must use them too.
   1. **Reign of the Warlock**: its entry is the second one of `GAME_TABLES` (`codec_tables.rs`). In this entry, replace `SOURCES_105` with `SOURCES_106`. The body slots follow it.
   2. **Expansion**: when its tables changed too, replace the files of `donnees/codec/105-expansion/`. The first entry of `GAME_TABLES`, `SOURCES_105_EXPANSION`, stays as it is.
   3. Keep `SOURCES_105`, its folder and `TABLES_105`: they still read the saves of versions 104 and 105. The doc comment of `SOURCES_105` says "the current game tables". Move these words to the doc comment of `SOURCES_106`.
   4. In `d2r-game-data/tests/codec_tables_per_kind.rs`, the macro `table!` compares `105-expansion/` with `105/`. Make it compare `105-expansion/` with `106/`.
   5. Two tests read `codec/105/itemtypes.txt` by its path or by `SOURCES_105`. They would stay green on the old tables. Make them read the new ones:
      - `the_type_of_a_base_never_takes_less_than_the_highest_number_of_sockets_shown` (`d2r-core/src/describe/rolls.rs`);
      - `a_type_of_the_game_descends_from_the_roots_that_list_it` (`d2r-game-data/src/codec_sources.rs`).
   6. Run the tests that show what changed:

      | Tests | Crate | What they check | Golden files |
      |---|---|---|---|
      | module `tests` of `codec_tables.rs`, `tests/codec_tables_per_kind.rs` | `d2r-game-data` | values written in the test | none |
      | `tests/golden_describe_stats.rs` | `d2r-core` | the description of the stats 0 to 519 | `describe/stats/` |
      | `tests/golden_describe.rs` | `d2r-core` | the description of the items of the reference saves | `describe/<language>/` |
      | `tests/golden_reference.rs` | `d2r-core` | the description of some uniques and set items | `describe/reference/` |

   7. In the tests of `d2r-game-data`, correct the values by hand.
   8. For the tests of `d2r-core`, regenerate the golden files and review the diff (see step 9).

### 4. Header and sections of the `.d2s` (`character.rs`)

For each difference of step 2 in the header or the sections:

1. **Test first** in `backend/crates/d2r-save/src/character.rs`, module `tests`.
   1. The fixture `D2s` (`character.rs`) writes a minimal `.d2s` field by field. By default, it is version 105, Reign of the Warlock, with one rune. Its `bytes()` (`character.rs`) already branches on `self.version < 104` / `>= 104`.
   2. Add the new layout behind `self.version >= 106` (new field, other size), with a field in `D2s` for any new value.
   3. Then write tests such as:
      - `reads_the_character_of_a_version_106_file`: `read_d2s` reads `D2s { version: 106, .. }` and gives `expected_for(&d2s)` (the expected character of the fixture) with `version: 106`;
      - one test per changed field, on both sides of the boundary (105 and 106), so that the mutants of `version >= 106` (`>` / `<` / `==`) are caught;
      - `refuses_a_missing_section_before_the_items`, extended to a new section if one was added.
2. Change `read_character_section` (`character.rs`):
   - a `version >= 106` branch for the moved / added fields, as the existing `version < 104` / `version >= 104` branches do;
   - keep the old branches untouched;
   - a new constant for each new marker or size (`const …_MARKER: u32`, `…_SIZE: usize`), never a bare number.
3. A **new section** (with a marker):
   1. a function `read_…` / `skip_…`, called at its place in `read_d2s` (`character.rs`), after `expect_marker(reader, bits, MARKER, Section::…)`;
   2. add the variant to `Section` (`error.rs`, with its `Display` English name);
   3. see step 7 for its message;
   4. if the section holds items, what it holds and how it is shown belong to [new-item-location.md](new-item-location.md).
4. Bit widths: read with the existing helpers of the bit reader:

   | Helper | What it reads |
   |---|---|
   | `read_u8`, `read_u16`, `read_u32` | 8, 16, 32 bits |
   | `read_bits_u8::<N>`, `read_bits_u16::<N>` | N bits, into a `u8` / `u16` |
   | `skip_bytes` | moves forward a number of bytes, unchecked |

   The lint `clippy::cast_possible_truncation` refuses a truncating `as`.
5. Update the doc comment of the module (`character.rs`, "versions 97 to 105") and of `Character.version` if needed.

### 5. Item fields (`item.rs`)

1. **Test first** in `backend/crates/d2r-save/src/item.rs`, module `tests` (`pub(crate) mod tests`, `item.rs`).
   1. The helpers build items bit by bit:

      | Helper | What it builds |
      |---|---|
      | `stored(...)` | the start of a stored item: flags, format version, mode, body location, column, row, page + 1 |
      | `complete_item(...)` | the start of a complete item: flags, format, position, code, identifier, level, quality |
      | `rune(version, x)` | the compact Ral rune (`r08`) in column x, "in the version's format". Its arms already follow the stack-size rule |
      | `RUNE_SIZE` | size of a compact rune, in bytes, in every version but 100 and 101 |
      | `rune_list_span` | where a list of runes lies |

   2. If compact items changed, extend `rune` with the new version's encoding. If their size changes, extend `RUNE_SIZE` / `rune_list_span` as well. The tests of `character.rs` and `stash.rs` use them too.
   3. Then write one test per new or changed field, on both sides of the boundary, after the model of:
      - `quantity_has_a_presence_bit_since_version_105` (`item.rs`);
      - `stack_size_depends_on_the_version` (`item.rs`);
      - `no_chronicle_up_to_version_99` (`item.rs`).
2. Change the reader where the field lies in the stream:
   - `read_complete` (`item.rs`) or `read_compact` (`item.rs`);
   - or one of the version-aware helpers: `read_quantity`, `read_chronicle`, `read_stack_size`, `read_name`.

   Where a new value goes:
   - a new value the application needs goes into `Item` (`item.rs`) and `Item::new`;
   - and into `item_value` of `d2r-save/tests/golden_parse.rs`, which serialises every field (the `parse/` golden files then change);
   - exposing it in the interface is [new-item-quality-or-field.md](new-item-quality-or-field.md);
   - a field only skipped needs no new `Item` field.
3. **Position**: in every version, the move rewrites bits 35 to 52 of an item. `place_item` (`item_position.rs`) does it: it changes only the position bits of an item.
   - If the new version puts anything between the flags and the position (a wider format field, a new flag word), `POSITION_START` must depend on the version.
   - Pass `version` to `position_fields` (the values and widths of the position fields). `place_item` already receives it.
   - Test with `moves_a_compact_item_of_every_version` (in the `item_position.rs` tests), extended to the new version.
   - The integration test `every_reference_item_moves_by_its_position_bits_alone` (`d2r-save/tests/reference_saves.rs`) checks it on every item of the reference saves. Add the new saves to its list.
4. Update the doc comment of `read_item` (`item.rs`, "version 97 to 105") and of the module `item_position.rs`.

### 6. Shared stash tabs (`stash.rs`)

1. **Test first** in `backend/crates/d2r-save/src/stash.rs`, module `tests`.
   1. Its tab builders (`tab`, `tab_of_size`, `stash.rs`) write the 64-byte header, then the list. The header holds: signature, format 2, version 105 written as a constant, gold, size, season, type.
   2. Give `tab_of_size` a version parameter (or add a second builder for the new header).
   3. Add a test for a tab of the new version, plus one showing that a 105 tab still reads.
2. If the header changed size or a field moved:
   - `HEADER_SIZE` and the offsets read in `read_d2i` (`stash.rs`) become version-dependent;
   - so does `TAB_SIZE_OFFSET` (public, used by `stash_graft.rs` and by `tests/reference_saves.rs`);
   - keep `read_d2i` infallible: it returns tabs with their `error`;
   - the guard `rest.len() > HEADER_SIZE` makes the direct indexing safe: keep that property for a longer header.
3. A new tab type (byte 20) is in [new-item-location.md](new-item-location.md).

### 7. Errors and messages

Only if step 4 or 5 adds a `ReadError` variant or a `Section`:

1. `backend/crates/d2r-save/src/error.rs`: the variant, with its English `#[error]` text (for the logs). Its tests list every variant. Add it to each of these four tests:
   - `every_error_has_an_english_text_for_the_logs`;
   - `the_other_errors_have_no_source`;
   - `every_error_is_written_in_json_with_its_data_and_read_back`;
   - `every_section_has_an_english_name`, for a section.
2. `backend/crates/d2r-app/src/error_messages.rs`: an arm of `read_error_message` or of `missing_section_key`, with its test. The tests `the_errors_of_the_bits_and_codes_are_translated` and `the_missing_sections_are_translated` list the variants and their texts in both languages.
3. `backend/crates/d2r-core/translations/en.json` **and** `fr.json`:
   - the key: `error.read.<name>` or `error.read.missingSection.<name>`;
   - same `{parameters}`, keys sorted;
   - the translation tests check the parity, and that each key is used as a literal in `crates/*/src`.

### 8. Moving items (`graft.rs`, `stash_graft.rs`, `d2r-app`)

1. **Size and checksum**.
   1. If the new version moved them, `SIZE_OFFSET` / `CHECKSUM_OFFSET` (`graft.rs`) and `d2s_checksum` (the checksum of a `.d2s`) / `sealed` must take the version.
   2. The integration test `the_checksum_of_every_reference_character_is_recomputed` (`d2r-save/tests/graft.rs`) recomputes the checksum of every reference save. With the new saves added, it fails if the rule changed.
   3. Check also by hand that a file written by the graft opens in the game (step 11).
2. **Grafts**: the other tests of `d2r-save/tests/graft.rs` and `tests/stash_graft.rs` take a list of saves. They remove, insert, and check that a move and back gives the same file.
   - Add the new ones.
   - An insertion needs two files of the **same** version.
3. **Same-version rule**: unchanged by default ([`VERSION_MISMATCH`](../technical/api.md#version-mismatch), [`RG-DEP-09`](../functional/functional-specification.md#rg-dep-09)).
   - If the item encoding is identical in two versions, allowing the move between them is a **user decision**. Ask; do not decide alone.
   - It would change:

     | What | Where |
     |---|---|
     | `check_target` | `move_service.rs` |
     | `insert_item` (adds an item to a list) | `graft.rs` and `stash_graft.rs` |
     | their tests, which assert `VersionMismatch` | `move_service/tests.rs`, `tests/stash.rs`, `tests/series.rs` |
     | the rule | `business-rules.md` and `functional-specification.md` |

### 9. Reference saves, golden files and tests on the real files

1. `backend/crates/d2r-save/tests/reference_saves.rs`:
   1. add a test after the model of `reads_a_recent_character` for each new save, with the values noted in the game (step 1.2);
   2. add the new files to the lists of these tests, and of the others that loop over the saves:
      - `keeps_the_type_of_the_mercenary_of_the_reference_characters`;
      - `reads_the_quests_and_waypoints_of_the_reference_characters`;
      - `every_item_of_the_reference_characters_occupies_whole_bytes`;
      - `the_complete_items_of_the_reference_saves_have_an_identifier_and_the_compact_ones_none`;
      - `the_item_lists_of_the_reference_characters_are_located`;
      - `every_reference_item_moves_by_its_position_bits_alone`.
2. Golden tests:
   - `backend/crates/d2r-save/tests/golden_parse.rs`: one `#[test]` per new save, with `#[tag(golden)]` above it (`check_character("<file>")`, or the stash function);
   - `backend/crates/d2r-core/tests/golden_describe.rs`: one `check(<file>, Language::En)` and one `Fr` per new save;
   - the other tests that name the reference saves may need the new saves only when they test a version-dependent behaviour. Find them with:

     ```bash
     grep -rln '"Eikar.d2s"' backend/crates
     ```

3. Regenerate the golden files on the feature branch: [Golden files](game-data-update.md#golden-files). Review the diff line by line:
   - the new `parse/<file>.json` and `describe/en|fr/<file>.json` must hold the values of the game;
   - in `api/en|fr/`, expect changes in the character lists, the folders, the counts, the searches and the scans (a new character is listed);
   - expect **no** change in the values of the existing characters;
   - any other difference is a bug.

   Golden JSON written by a test keeps its keys sorted (see `backend/testdata/golden/README.md`). That README counts the reference saves in two places. Update these counts:

   | Place in the README | Text | What it counts |
   |---|---|---|
   | introduction | "19 `.d2s` and 3 `.d2i`" | all the reference saves |
   | introduction | "the 14 characters" | the characters of Reign of the Warlock softcore only. The folders `parse/` and `describe/` hold no other character |
   | section "Server conditions" | "the 22 reference saves" | all the reference saves |

   The README also says "240 names per language" for the requests of the API. This count is the length of the list `API_REQUESTS` of `d2r-replay`. It changes when you add a request. Each character of Reign of the Warlock softcore has its own request, `character-<name>`. To add one for a new character:

   1. Add its name to `API_REQUESTS`, and to `requests()` of `backend/crates/d2r-app/tests/golden_api.rs`.
   2. Write `character-<name>.json` in `api/en/` and `api/fr/`, with its `request` only. The update mode writes the `response`.
   3. Update the counts of requests in `backend/crates/d2r-http/tests/contract_golden.rs` and in the tests of `backend/xtask/src/compare.rs`.

   A new character of this mode also changes the counts of two other tests: `backend/crates/d2r-server/tests/restore.rs` and `collection/collection_service/tests.rs` of `d2r-app` (with its `view_tests.rs`).
4. The contract does not change for a format version alone: `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` stay identical. Check with:

   ```bash
   cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml
   ```

   If a field was exposed (another procedure), both copies change in the same increment as the golden files.

### 10. Front end

Nothing for the format itself. Only if the new version comes with a new `gameVersion` value (a new expansion):

1. Backend:
   - `backend/crates/d2r-core/src/scan_labels.rs`: `game_version_label`, with a test in the same file;
   - the `gameVersion.*` keys of `translations/en.json` / `fr.json`.
2. Front end: nothing. `CharacterDetail.vue` shows the `gameVersionLabel` that the backend sends. A character card does not show the version.
3. The expansion itself is still derived from `game_version > 1` (`character.rs`): check that it stays true.
4. A new `gameVersion` is also a new kind of game, with its two game modes: follow [new-game-mode.md](new-game-mode.md).

### 11. Checks

1. The tests: [Running the tests](game-data-update.md#running-the-tests).
2. The mutations of the diff: `cargo.exe mutants --in-diff` (see `CLAUDE.md`, "Rust from WSL"):
   - patch relative to `backend/`;
   - output to a Windows temporary folder;
   - count checked with `--list`;
   - every `version >= N` boundary must have its mutants caught.
3. The application on a **copy** of the saves, with the new-version saves in it: [Running on a copy of the saves](game-data-update.md#running-on-a-copy-of-the-saves). Check that:
   - the Scans tab lists no error for the new saves;
   - each character shows the name, class, level, gold, statistics, mercenary, quests and waypoints the game shows;
   - a few items per save have the properties and positions of the game;
   - the shared stash shows every tab.
4. A move on the copy:
   1. move an item inside a new-version save, and between two new-version saves;
   2. then, with the user's agreement, open the copy in the game. This checks that the game accepts the files (size, checksum, item position). Copy it back into a **test** profile chosen by the user, never over the real saves.

### 12. Documents to update

| Document | What to write |
|---|---|
| `README.md` | "Limitations": "`.d2s` saves of versions 97 to <new>"; the game version and the commits of the table sources in "Sources and licences" |
| `doc/functional/user-guide.md` | "Known limitations": versions 97 to <new> and the game version name; regenerate the PDF (`npm run user-guide:pdf`, `frontend/public/user-guide.pdf`) |
| `doc/functional/functional-specification.md` | [`EF-SCAN-02`](../functional/functional-specification.md#ef-scan-02) (supported formats) |
| `doc/functional/business-rules.md` | see below |
| `doc/technical/architecture.md` | see below |
| `doc/development/testing.md` | "Current state" row (tests added, golden files), "Reference saves" (new file, version, approval date) |
| `backend/testdata/golden/README.md` | the number of reference saves |
| `CLAUDE.md` | "Architecture (landmarks)": `read_d2s` v97–v<new> |
| [game-data-update.md](game-data-update.md) | the "New save format version" row and the version range quoted in "How an item is stored in a save" |
| this file | the "versions read today" tables |
| `.groma/` | the save reader component says "versions 97 to 105". Do not edit it by hand. Run `groma agent-instructions` and the curation guide it names, with the user |
| Code doc comments | `d2r-save/src/lib.rs`, `character.rs`, `item.rs`, `item_position.rs`; `d2r-game-data/src/codec_sources.rs`, `save_codec.rs`, `codec_tables.rs`, `tests/codec_tables_per_kind.rs` |

In `doc/functional/business-rules.md`:

- "Versions": the line "`.d2s` of versions 97 to 105";
- "Where an item lies": the position bits "in every version 97 to 105", the size and checksum offsets;
- the quest layout ("same layout in versions 97 to 105");
- any new rule found, with its source ("deduced from the game", or the parser cited).

In `doc/technical/architecture.md`:

- the `d2r-save` row of the crate table ("v97 to v105");
- the row `save_codec` of the modules of `d2r-game-data` ("item families per version 97 / 99 / 105");
- the new codec folder, in the tree and in the modules.

### 13. Optional: refuse versions above the last known one

Today the reader reads a newer version with the latest rules. That is right when Blizzard only bumps the number. It is dangerous when a header field moved silently (see [What happens today](#what-happens-today-with-a-version-above-105), 3).

Adding an upper bound is a **user decision**:

- it would be `UnsupportedVersion` for `version > LAST_VERSION`, with the message "Unsupported save version: N", already translated;
- it would turn every save of a new patch unreadable until a release, even when nothing changed.

If chosen:

1. `LAST_VERSION` next to `FIRST_VERSION` (`character.rs`);
2. the check in `read_d2s`, and in `read_d2i` as a tab error (`read_d2i` has no version check today);
3. tests on both sides;
4. [`EF-SCAN-02`](../functional/functional-specification.md#ef-scan-02), `business-rules.md`, user guide.

## Pitfalls

- **Silent misreads**: a field that moved without changing the total size of its section is never detected by the markers. Always compare the values read with the game, field by field, on a pair of saves of the same character.
- **Only the first error is visible**:
  - once an item misaligns, its whole item list (the items before it included) and the lists after it are lost;
  - the error points to wherever the bits stopped making sense, often after the real cause;
  - read the bits from the start of the first failing item.
- **Reference saves are never modified**, and are added only with the user's approval. The cases they do not reach are built with `BitWriter` in the tests.
- **Every new save changes the API golden files** (the replay copies every save of `backend/testdata/saves/`). Expect a large but explainable diff, and review it.
- **Golden key order**: a key added to a golden JSON written by a test goes in its alphabetical place (`cargo test --workspace` turns serde_json's `preserve_order` on, cargo-mutants does not).
- **Mutations of version boundaries**:
  - `version >= 106` gives `>`, `<`, `==` mutants. A test on 105 and one on 106 kill them;
  - `xtask verify` requires 100% line **and** branch coverage: every new branch needs its own test.
- **cargo-mutants** tests a copy of `backend/` alone: reference saves and tables must stay under `backend/`.
- **Line endings**: `crates/*/donnees/**` and `testdata/**` are `-text`. The code is `\n` (`rustfmt.toml`).
- **Lints**:
  - `unreachable_pub`: a helper used only inside `d2r-save` is `pub(crate)`;
  - `clippy::cast_possible_truncation`: use `read_bits_u8::<N>` / `read_bits_u16::<N>`, `u16::try_from`.
- **Two version fields**: they are different things, and a format change does not imply a new `game_version`.

  | Field | What it is |
  |---|---|
  | `Character.version` | save format, 97… |
  | `Character.game_version` | 1 classic, 2 Lord of Destruction, 3 Reign of the Warlock, from the header |

- **The `.d2i` has one version per tab**: a file can in theory mix tab versions. The move compares the tab's version, not the file's.
- **Mixed versions after a patch**:
  - saves of the old version stay until the game rewrites them;
  - the move refuses an item between two versions ([`VERSION_MISMATCH`](../technical/api.md#version-mismatch)), which users will meet;
  - say it in the release note.
- **Windows only**: no WSL path conversion, no `cfg(not(windows))`. From WSL, use `cargo.exe`, and `curl.exe` from `System32` to reach the test server.
- **Never test on the real saves, never on port 8080**, and stop only the server you started (`--quit` with its own `--d2r.settings-file`).

## Checklist

- [ ] Backlog task, feature branch, user's approval for the reference saves
- [ ] Pair of saves (old / new version) and values noted in the game
- [ ] Layout differences found (markers, header bytes, items, codec tables) and written in the task's notes
- [ ] If the codec tables changed: `donnees/codec/<version>/`, `SOURCES_<version>`, `TABLES_<version>` and `for_version` arm in `d2r-game-data`
- [ ] If the new tables become current: entry of Reign of the Warlock in `GAME_TABLES` switched
- [ ] If the tables of the Expansion changed: files of `donnees/codec/105-expansion/` replaced
- [ ] `character.rs` header / sections, `item.rs` fields, `stash.rs` tab header: tests first, both sides of each boundary
- [ ] Position bits, size and checksum checked (`item_position.rs`, `graft.rs`, `stash_graft.rs`)
- [ ] New errors / sections translated (`en.json`, `fr.json`, `error_messages.rs`)
- [ ] Reference saves added to `reference_saves.rs`, `golden_parse.rs`, `golden_describe.rs`, `graft.rs`, `stash_graft.rs`
- [ ] Golden files regenerated, diff reviewed; `openapi.yaml` copies identical
- [ ] Checks green (`xtask verify --without-mutants`, mutations of the diff; front end if touched)
- [ ] Copy of the saves checked against the game, a move opened in the game
- [ ] Documents updated (README, user guide + PDF, [`EF-SCAN-02`](../functional/functional-specification.md#ef-scan-02), `business-rules.md`, `architecture.md`, `testing.md`, golden README, `CLAUDE.md`, `game-data-update.md`, this file)
