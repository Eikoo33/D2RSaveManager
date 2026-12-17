# Supporting a new save format version

[← Index](../../llm.md)

Manual procedure for a **new save format version** of Diablo II: Resurrected: the 32-bit version number of a `.d2s` (offset 4) or of a `.d2i` tab (offset 8 of each tab header) goes above 105, and Blizzard changed the **layout** of the file: header fields, sections, their markers, or the fields of an item. Symptoms today: a character shown as unreadable in the Characters view and in the Scans tab, with "Quests section not found" (or another section), "Item section expected (JM), found 0x…", "Unexpected end of file (bit …)", "Item '…' unreadable (bit …): …"; a shared stash whose tab is in error; or, worse, a character read without error whose name, level or statistics differ from the game. For the general steps of a patch (spot the problem in the Scans tab and the log, work on a copy, get the new game tables), see [game-data-update.md](game-data-update.md); a patch that only adds content (items, stats, uniques) without changing the layout is handled there, not here.

Related procedures: [new-item-quality-or-field.md](new-item-quality-or-field.md) (a new per-item field, when it must also be shown), [new-item-location.md](new-item-location.md) (a new section, more stash tabs, a new tab type), [new-class-or-skills.md](new-class-or-skills.md) (more skill bytes in the skills section), [new-item-type.md](new-item-type.md), [new-language.md](new-language.md).

## Background: the versions read today

The version is read by `read_d2s` (`backend/crates/d2r-save/src/character.rs:237`) at bytes 4 to 7 of a `.d2s`, little-endian, and by `read_d2i` (`backend/crates/d2r-save/src/stash.rs:77`) at bytes 8 to 11 of **each** tab header of a `.d2i` (bytes 4 to 7 of a tab hold a "format", 2 in the reference stash, never read). To look at a file by hand (on a copy):

```bash
od -An -tu4 -j4 -N4 Copy.d2s                  # .d2s version
od -An -tu4 -j8 -N4 ModernSharedStashSoftCoreV2.d2i  # version of the first tab of a .d2i
```

Every place where the code depends on the version, found by reading `backend/crates/d2r-save/src/` (search `version` in `character.rs`, `item.rs`, `codec_tables.rs`):

| Version | What changes | Where in the code |
|---|---|---|
| below 97 | `.d2s` refused: `ReadError::UnsupportedVersion` ("Unsupported save version: 96"); a `.d2i` tab is **not** checked | `character.rs:12` (`FIRST_VERSION`), `character.rs:244` |
| 97 | character name taken from the 16-byte legacy name of the header; names of personalized items and ears on 7-bit characters | `character.rs:372`, `item.rs:843` (`read_name`) |
| up to 98 | codec tables of `donnees/codec/97/` | `codec_tables.rs:104` (`for_version`) |
| 99 to 103 | codec tables of `donnees/codec/99/` | same |
| up to 99 | no item chronicle, no stack size | `item.rs:619` (`read_chronicle`), `item.rs:870` (`read_stack_size`) |
| 100 and 101 | stack size saved only for the 81 codes of `STACKABLE_V100` | `item.rs:310`, `item.rs:870` |
| 102 and later | stack size announced by one bit | `item.rs:878` |
| up to 103 | header with a 16-byte legacy name after the active weapon; expansion taken from flag `0x20`; preview of 16 + … bytes and a 60-byte name | `character.rs:324`, `character.rs:363`, `character.rs:380` |
| 104 and later | no legacy name; preview of 6 × 8 + 6 × 4 bytes and a 96-byte name; expansion = game version > 1; codec tables of `donnees/codec/105/` | `character.rs:356`, `character.rs:380`, `codec_tables.rs:108` |
| 105 and later (`> 104`) | item quantity announced by one bit (before: present for stackable bases only) | `item.rs:764` (`read_quantity`) |

Positions of the sections in the reference saves (found with `grep -obUa '<marker>' <file>`; they are the same in every save of a version as long as the header does not change):

| Section (marker) | Bytes of the marker | v104+ (`Eikar.d2s`, v105) | v97 to 103 (`MuleItemV.d2s` v97, `MuleItemIII.d2s` v99) | Size read after it |
|---|---|---|---|---|
| Signature | `55 AA 55 AA` | 0 | 0 | version (4), file size (4, at 8), checksum (4, at 12) |
| Character header | — | 16 | 16 | fixed fields, `read_character_section` (`character.rs:317`) |
| Quests `Woo!` | `57 6F 6F 21` | 403 | 335 | 6 + 3 × 96 bytes (`QUESTS_HEADER_SIZE`, `QUESTS_PER_DIFFICULTY`) |
| Waypoints `WS` | `57 53` | 701 | 633 | 6 + 3 × 24 bytes |
| NPCs | `01 77` | 781 | 713 | 50 bytes skipped |
| Stats `gf` | `67 66` | 833 | 765 | 9-bit ids until `0x1FF`, values on `CSvBits` of `itemstatcost.txt` |
| Skills `if` | `69 66` | 884 | 803 | header skill count (30) |
| Items `JM` | `4A 4D` | 916 | 835 | 16-bit count, then the items |
| Corpses `JM` | `4A 4D` | after the items | after the items | 16-bit count, 12 bytes and an item list per corpse |
| Mercenary `jf` | `6A 66` | expansion only | expansion only | an item list if the character has a mercenary |
| Golem `kf` | `6B 66` | expansion only | expansion only | a flag byte, then one item |

A `.d2i` is a sequence of tabs, each with a 64-byte header (`stash.rs:12`, `HEADER_SIZE`): signature (0), format (4), version (8), gold (12), tab size on 16 bits header included (16, `TAB_SIZE_OFFSET`), season (18), type (20: 0 normal, 1 materials, 2 chronicle), then the `JM` item list (none in a chronicle tab). A `.d2i` has no file size and no checksum.

An item is a bit stream whose field widths are not in the file (see [game-data-update.md, "How an item is stored in a save"](game-data-update.md#how-an-item-is-stored-in-a-save)): 32 bits of flags, 3 bits of format (`read_format_and_position`, `item.rs:635`), the position from bit 35 to bit 52 (`item_position.rs:18`, `POSITION_START`), the Huffman code of the base (`huffman.rs`, table `CODES`), then the fields of `read_compact` / `read_complete` (`item.rs:520`, `item.rs:547`), each item ending on a byte boundary and followed by its socketed items.

## What happens today with a version above 105

Found by reading the code; nothing refuses a version above 105:

1. `read_d2s` checks only the lower bound (`character.rs:244`); version 106 goes on.
2. `CodecTables::for_version` (`codec_tables.rs:104-110`) sends every version from 104 on to the `_` arm: the tables of `donnees/codec/105/`. The test `picks_the_tables_by_version` (`codec_tables.rs:276`) pins this down (`for_version(u32::MAX)` is the 105 tables).
3. The header is read with the `version >= 104` layout (`character.rs:324`, `356`, `380`). Then each section is found by checking its marker at the position reached (`expect_marker`, `character.rs:303`):
   - if the header grew or shrank, the `Woo!` marker is not where expected: `ReadError::MissingSection { section: Quests }`, the file is unreadable ("Quests section not found");
   - if a field **moved inside the header without changing its total size**, nothing fails: the name, the class, the level, the flags or the mercenary are read from the wrong bytes. This is the dangerous case; only a comparison with the game finds it;
   - if the quests, waypoints or NPC sections changed size, the next marker is missing (`Waypoints`, `Npcs`, `Stats`);
   - an unknown stat in the `gf` section is fatal for the whole file (`UnknownStat` returned by `read_stats`, `character.rs:449`, before the items);
   - every error up to and including the skills section is fatal: `read_d2s` returns `Err`, the scan builds an "unreadable" character (`d2r-app/src/scan/character_scan.rs:95`: class `?`, level 0, no item, `error` set) shown in the Characters view and the Scans tab (`EF-SCAN-03`).
4. The items are read with the 105 rules (quantity bit, stack-size bit, chronicle). An error there is **not** fatal: it goes into `Character.item_error` (`character.rs:261`), the item lists read before the failing one are kept (the failing list and the lists after it are lost, `read_items`), and the scan reports it as the error of the character (`character_scan.rs:228`). If an item field was added or widened, the first item usually fails (`UnreadableItem` with its code and bit, or `UnknownItem` / `UnknownStat` / `InvalidHuffmanCode` on misaligned bits); a field that changed meaning without changing width is read silently wrong.
5. In a `.d2i`, `read_d2i` (`stash.rs:77`) never fails: it stops at the first data that does not start with the signature or whose size is 0, reads each tab's item list with `CodecTables::for_version(version)` of that tab (`stash.rs:107`), and puts an item-list error in the tab's `error` (shown as the stash's error, `d2r-app/src/scan/stash_scan.rs:122`). A header longer than 64 bytes gives `ItemListExpected` ("Item section expected (JM), found 0x…").
6. The item move refuses any file whose items are not all read (`d2r-app/src/item_move/move_service.rs:371-390`, `SAVE_UNREADABLE`) and any move between two files (or tabs) of different versions (`check_target`, `move_service.rs:816`, `VERSION_MISMATCH`; the same rule again in `graft.rs:99` and `stash_graft.rs:107`). So a version-106 save that reads cleanly with the 105 rules can receive items from other 106 saves only; and since the game rewrites a save in its current version when it loads it, saves of 105 and 106 coexist (until each character is played once) and cannot exchange items.
7. The graft writes the file size at byte 8 and the checksum at byte 12 of the `.d2s` (`graft.rs:20-22`, `sealed` at `graft.rs:187`) whatever the version. If the new version moved them, a move would write a file the game rejects; the move re-reads its result before writing (`move_service.rs:395`), but that check uses the same reader and would not see it.
8. The parse cache (`d2r-app/src/scan/parse_cache.rs`) is in memory only and keyed by path, date and size; the scan fingerprint (`scan/snapshot.rs:537`) uses paths, dates, sizes, languages and the `showMiscItems` setting, not the version: nothing to invalidate after a format change, a new binary reads everything again.
9. The description (`d2r-core`) always uses the tables of version 105 (`SOURCES_105`, `d2r-core/src/codec_tables.rs:10` and `:18`, `d2r-core/src/placement/equipment.rs:14` and `:536`), whatever the version of the save.

For a version **below** 97: `.d2s` refused with "Unsupported save version: N" (`d2r-app/src/error_messages.rs:281`, key `error.read.unsupportedVersion` of `backend/crates/d2r-core/translations/en.json` / `fr.json`); a `.d2i` tab is read with the 97 tables, without check.

## Impact by layer

| Layer | Impact of a new format version |
|---|---|
| `d2r-save` | Always: version branches in `character.rs` (header, sections), `item.rs` (item fields), `stash.rs` (tab header), `codec_tables.rs` (`for_version`, new `donnees/codec/<version>/` folder when the tables changed); `graft.rs` / `stash_graft.rs` / `item_position.rs` when the size, the checksum, the tab header or the item position moved; `error.rs` for a new error or section; doc comments that say "97 to 105" (`lib.rs:2`, `character.rs:1`, `item.rs:482`, `item_position.rs:4`, `codec_tables.rs:80`). |
| `d2r-core` | Only when the description must use the new tables: `SOURCES_105` → the new constant in `src/codec_tables.rs` and `src/placement/equipment.rs`; a new `game_version` value (new expansion) → `scan_labels::game_version_label` (`scan_labels.rs:153`, `_ => ""` today) and `gameVersion.*` keys of `translations/en.json` and `fr.json`; a new `ReadError` variant or `Section` → its translation keys. |
| `d2r-app` | A new `ReadError` variant or `Section` → `error_messages.rs` (`read_error_message`, `missing_section_key`, `error_messages.rs:257` and `:298`) and its tests; a decision to let items move between two versions → `check_target` (`move_service.rs:816`). Otherwise none: `saveVersion` is copied from `Character.version` (`character_scan.rs:221`). |
| `d2r-infra`, `d2r-http`, `d2r-server` | None (the version is data; no route nor setting depends on it). |
| Front/back interface | None for the format itself: `CharacterInfo.saveVersion` is an integer (`doc/technical/openapi.yaml`, `saveVersion: { type: integer, format: int32, minimum: 0 }`). Golden files: `parse/` and `describe/` get files for each new reference save; **every** `api/` golden file that lists characters, counts items or searches changes, because the replay copies every save of `backend/testdata/saves/` (`d2r-server/tests/golden_replay.rs:55`, `d2r-app/tests/golden_api.rs:47`). |
| Front internal | None for the format: `saveVersion` (`frontend/src/api.ts:175`) is not displayed. For a new `gameVersion` only: `CharacterCard.vue:65` shows the "RotW" badge for `gameVersion === 3` only, `CharacterDetail.vue:361` shows `gameVersionLabel` (empty for an unknown value). |

## Procedure

Before starting: a format version is a feature (code, TDD). Ask the user, create a Backlog task (`backlog` CLI, type `feature`, labels `backend`, `game-data`, milestone of the target release, acceptance criteria such as "a v106 reference save reads with the values the game shows"), and work on a branch `feature/save-format-<version>` created from `main` (see `CLAUDE.md`, "One branch per feature"). Every test run goes through the runners (`rust-test-runner`, `frontend-test-runner`).

### 1. Get saves of the new version (with the user's approval)

1. Never open nor modify the real saves (`C:\Users\*\Saved Games\Diablo II Resurrected`). Ask the user for **copies**, ideally a **pair**: the same character saved by the previous game version (version 105) and the same character after one game in the new version, without changing anything in between (same items, same position); also a mule with many item kinds, a character with a mercenary (expansion), a dead or hardcore one, and a `.d2i` shared stash (normal tabs, materials tab).
2. Note in the game, for each character: name, class, level, hardcore / dead / ladder, gold, stash gold, strength, dexterity, life, mana, experience, mercenary type and level, a few items with their exact properties and positions. These are the expected values of the tests.
3. Only with the user's explicit approval, copy the chosen saves into `backend/testdata/saves/` (binary, `-text` in `backend/.gitattributes`: check `git check-attr -a backend/testdata/saves/<file>`). They are never modified afterwards: a case that no save reaches is tested with bytes built by the test (`BitWriter`, `backend/crates/d2r-save/src/bit_writer.rs`) or an in-memory altered copy. Record the addition and its approval date in `doc/development/testing.md` ("Reference saves", section "Test levels").

### 2. Find the layout differences

Work in a temporary folder outside the repository, on copies.

1. **Version and size**: `od -An -tu4 -j4 -N4 new.d2s` (version), `od -An -tu4 -j8 -N4 new.d2s` (file size: it must equal `stat -c%s new.d2s`; if not, the size moved), and for a `.d2i` `od -An -tx1 -N64 new.d2i` (header of the first tab: the version at 8, the size at 16 and the type at 20 must make sense).
2. **Section markers**: list where each marker lies in the old and the new file, and compare with the table above:

   ```bash
   for f in old.d2s new.d2s; do echo "== $f"; for m in 'Woo!' WS gf if JM jf kf; do printf '%s: ' "$m"; grep -obUa "$m" "$f" | head -3 | cut -d: -f1 | tr '\n' ' '; echo; done; done
   ```

   `JM` can also appear inside item data: only the first hit is the item list. A shift of the `Woo!` marker means the header changed size; a shift between two markers means the section in between changed.
3. **Header bytes**: compare the first bytes up to `Woo!` side by side: `cmp -l old.d2s new.d2s | head -50` (offsets are 1-based in `cmp`), or `xxd -l 420 old.d2s > old.hex; xxd -l 420 new.d2s > new.hex; diff old.hex new.hex`. The bytes that differ in a pair of the same character are the version (4), the size (8), the checksum (12), the save time and the moved or new fields. Map each field read by `read_character_section` (`character.rs:317`) to its offset (active weapon at 16; from 104 on: flags at 20, class at 24, stat count 25, skill count 26, level 27, creation 28, last save 32, play time 36, then 64 + 16 + 16 + 16 + 3 + 4 bytes skipped, the mercenary fields, the preview, then 8 bytes) and check each against the value the game shows.
4. **Items**: from the `JM` of each file, compare the first item of the pair bit by bit. An item is read least-significant bit first (`BitReader`, `bit_reader.rs`). A temporary failing test that reads the new file and prints `item_error` (code and bit of `UnreadableItem`) tells where the reading stops; compare the bits from the start of that item with the same item in the old file. Look for a new flag bit, a field announced by a new bit, a field that widened.
5. **Codec tables**: get `itemstatcost.txt`, `itemtypes.txt`, `weapons.txt`, `armor.txt`, `misc.txt` of the new game version (sources in [game-data-update.md](game-data-update.md#sources-of-the-game-tables)) and compare them with `backend/crates/d2r-save/donnees/codec/105/`: the columns the reader uses are `Save Bits`, `Save Add`, `Save Param Bits`, `CSvBits`, `*ID` / `ID` of `itemstatcost.txt`, `code`, `type`, `stackable`, `quest`, `questdiffcheck` of the item tables and `Code`, `Equiv1`, `Equiv2` of `itemtypes.txt` (`codec_tables.rs:139`, `codec_tables.rs:155`).
6. **Other readers**: the open-source parsers the code already cites document their layouts by version and are worth checking for the new one: [dschu012/d2s](https://github.com/dschu012/d2s) (`src/d2/versions/`, cited for the quest and waypoint offsets in `character.rs:37` and `:52`) and [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT, source of the tables of the older versions). Never take code from a source whose licence is not allowed by `backend/deny.toml`; take facts, and write them down with their source.
7. Write the differences in the Implementation Notes of the Backlog task (table: offset or bit, old, new, how found), and ask the user about any field whose meaning is not certain.

### 3. Codec tables of the new version (`d2r-save`)

Only if the tables of the new game version differ from `donnees/codec/105/` in a column the reader uses. If they are the same, keep the `_` arm on the 105 tables and skip to step 4.

1. **Test first** (`backend/crates/d2r-save/src/codec_tables.rs`, module `tests`): extend `picks_the_tables_by_version` so that `for_version(105)` and `for_version(104)` are still the 105 tables and `for_version(106)` and `for_version(u32::MAX)` are a different object (`ptr::eq`); extend `reads_the_stat_definitions_of_the_game_tables` and `reads_the_item_bases_of_the_game_tables` (they loop over versions) with 106 and a value that only the new tables have (a stat width that changed, a new base).
2. Add the folder `backend/crates/d2r-save/donnees/codec/106/` with the five files, in the same format as `105/` (tab-separated, same columns kept; check the line endings with `file` and `git check-attr`: `crates/*/donnees/**` are `-text`). Add the source and commit to the README "Sources and licences" and to the `LICENSE-*.txt` of `donnees/` if the source requires it.
3. In `codec_tables.rs`: a `static TABLES_106: LazyLock<CodecTables>` built from `sources!("106")`, and the arms:

   ```rust
   match version {
       0..=98 => LazyLock::force(&TABLES_97),
       99..=103 => LazyLock::force(&TABLES_99),
       104..=105 => LazyLock::force(&TABLES_105),
       _ => LazyLock::force(&TABLES_106),
   }
   ```

   Update the doc comment of `for_version`.
4. **Current tables of the description**: `pub const SOURCES_105` (`codec_tables.rs:82`) is "the current game tables", read by `d2r-core`. When the new tables become current, add `pub const SOURCES_106` (or rename to a version-neutral name such as `SOURCES_CURRENT`, a choice to record in `architecture.md`) and switch `d2r-core/src/codec_tables.rs:10`, `:18` and `d2r-core/src/placement/equipment.rs:14`, `:536`; keep `TABLES_105` built from its own folder. The tests of `d2r-core` that read the game tables (`codec_tables.rs` tests, `golden_describe_stats.rs`, which covers stats 0 to 519) then show what changed: regenerate their golden files and review the diff (see step 9).

### 4. Header and sections of the `.d2s` (`character.rs`)

For each difference of step 2 in the header or the sections:

1. **Test first** in `backend/crates/d2r-save/src/character.rs`, module `tests`. The fixture `D2s` (`character.rs:511`) writes a minimal `.d2s` field by field, and its `bytes()` (`character.rs:578`) already branches on `self.version < 104` / `>= 104`: add the new layout behind `self.version >= 106` (new field, other size), with a field in `D2s` for any new value. Then write tests such as:
   - `reads_the_character_of_a_version_106_file`: `D2s { version: 106, .. }` read by `read_d2s` gives `expected_for(&d2s)` with `version: 106`;
   - one test per changed field, on both sides of the boundary (105 and 106), so that the mutants of `version >= 106` (`>` / `<` / `==`) are caught;
   - `refuses_a_missing_section_before_the_items` extended to a new section if one was added.
2. Change `read_character_section` (`character.rs:317`): a `version >= 106` branch for the moved / added fields, as the existing `version < 104` / `version >= 104` branches do; keep the old branches untouched. A new constant for each new marker or size (`const …_MARKER: u32`, `…_SIZE: usize`), never a bare number.
3. A **new section** (with a marker): a function `read_…` / `skip_…` called at its place in `read_d2s` (`character.rs:255-261`), after `expect_marker(reader, bits, MARKER, Section::…)`; add the variant to `Section` (`error.rs`, with its `Display` English name) and see step 7 for its message. What the section holds and how it is shown belong to [new-item-location.md](new-item-location.md) if it holds items.
4. Bit widths: read with the existing helpers (`read_u8`, `read_u16`, `read_u32`, `read_bits_u8::<N>`, `read_bits_u16::<N>`, `skip_bytes`); the lint `clippy::cast_possible_truncation` refuses a truncating `as`.
5. Update the doc comment of the module (`character.rs:1`, "versions 97 to 105") and of `Character.version` if needed.

### 5. Item fields (`item.rs`)

1. **Test first** in `backend/crates/d2r-save/src/item.rs`, module `tests` (`pub(crate) mod tests`, `item.rs:887`). The helpers build items bit by bit: `stored(...)`, `complete_item(...)`, `rune(version, x)` (`item.rs:940`, the compact Ral rune "in the version's format", whose arms already follow the stack-size rule). Extend `rune` with the new version's encoding if compact items changed, and `RUNE_SIZE` / `rune_list_span` if their size changes (they are used by the tests of `character.rs` and `stash.rs` too). Then one test per new or changed field, on both sides of the boundary, after the model of `quantity_has_a_presence_bit_since_version_105` (`item.rs:1789`), `stack_size_depends_on_the_version` (`item.rs:1198`) and `no_chronicle_up_to_version_99` (`item.rs:2269`).
2. Change the reader where the field lies in the stream: `read_complete` (`item.rs:547`) or `read_compact` (`item.rs:520`), or one of the version-aware helpers (`read_quantity`, `read_chronicle`, `read_stack_size`, `read_name`). A new value the application needs goes into `Item` (`item.rs:334`) and `Item::new`, and into `item_value` of `d2r-save/tests/golden_parse.rs:89`, which serialises every field (the `parse/` golden files then change); exposing it in the interface is [new-item-quality-or-field.md](new-item-quality-or-field.md). A field only skipped needs no new `Item` field.
3. **Position**: the move rewrites bits 35 to 52 of an item (`item_position.rs:18`, `place_item`), in every version. If the new version puts anything between the flags and the position (a wider format field, a new flag word), `POSITION_START` must depend on the version: pass `version` to `position_fields` / `place_item` (it already receives it) and test with `moves_a_compact_item_of_every_version` (in `item_position.rs` tests) extended to the new version. The integration test `every_reference_item_moves_by_its_position_bits_alone` (`d2r-save/tests/reference_saves.rs:497`) checks it on every item of the reference saves: add the new saves to its list.
4. Update the doc comment of `read_item` (`item.rs:482`, "version 97 to 105") and of the module `item_position.rs`.

### 6. Shared stash tabs (`stash.rs`)

1. **Test first** in `backend/crates/d2r-save/src/stash.rs`, module `tests`: its tab builders (`tab`, `tab_of_size`, `stash.rs:142`) write the 64-byte header (signature, format 2, version 105 written as a constant, gold, size, season, type) then the list. Give `tab_of_size` a version parameter (or a second builder for the new header) and add a test for a tab of the new version, plus one showing a 105 tab still reads.
2. If the header changed size or a field moved: `HEADER_SIZE` and the offsets read in `read_d2i` (`stash.rs:91-96`) become version-dependent, and `TAB_SIZE_OFFSET` (public, used by `stash_graft.rs` and by `tests/reference_saves.rs`) too. Keep `read_d2i` infallible (it returns tabs with their `error`). The guard `rest.len() > HEADER_SIZE` makes the direct indexing safe: keep that property for a longer header.
3. A new tab type (byte 20) is in [new-item-location.md](new-item-location.md).

### 7. Errors and messages

Only if step 4 or 5 adds a `ReadError` variant or a `Section`:

1. `backend/crates/d2r-save/src/error.rs`: the variant with its English `#[error]` text (logs). Its tests list every variant four times: `every_error_has_an_english_text_for_the_logs`, `the_other_errors_have_no_source`, `every_error_is_written_in_json_with_its_data_and_read_back`, and `every_section_has_an_english_name` for a section: add it to each.
2. `backend/crates/d2r-app/src/error_messages.rs`: an arm of `read_error_message` (`:257`) or of `missing_section_key` (`:298`), with its test (the tests at `:794` to `:893` list the variants and their texts in both languages).
3. `backend/crates/d2r-core/translations/en.json` **and** `fr.json`: the key (`error.read.<name>` or `error.read.missingSection.<name>`), same `{parameters}`, keys sorted; the translation tests check the parity and that each key is used as a literal in `crates/*/src`.

### 8. Moving items (`graft.rs`, `stash_graft.rs`, `d2r-app`)

1. **Size and checksum**: if the new version moved them, `SIZE_OFFSET` / `CHECKSUM_OFFSET` (`graft.rs:20-22`) and `d2s_checksum` / `sealed` must take the version. The integration test `the_checksum_of_every_reference_character_is_recomputed` (`d2r-save/tests/graft.rs:111`) recomputes the checksum of every reference save: with the new saves added, it fails if the rule changed. Check also by hand that a file written by the graft opens in the game (step 11).
2. **Grafts**: the other tests of `d2r-save/tests/graft.rs` and `tests/stash_graft.rs` (remove, insert, move and back gives the same file) take a list of saves: add the new ones (an insertion needs two files of the **same** version).
3. **Same-version rule**: unchanged by default (`VERSION_MISMATCH`, `RG-DEP-09`, user decision 2026-12-11). If the item encoding is identical in two versions, allowing the move between them is a **user decision**: it would change `check_target` (`move_service.rs:816`), `insert_item` of `graft.rs:91` and `stash_graft.rs:99`, their tests (`move_service/tests.rs`, `tests/stash.rs`, `tests/series.rs` assert `VersionMismatch`), `business-rules.md` and `functional-specification.md`. Ask; do not decide alone.

### 9. Reference saves, golden files and tests on the real files

1. `backend/crates/d2r-save/tests/reference_saves.rs`: a test after the model of `reads_a_recent_character` (`:27`) for each new save, with the values noted in the game (step 1.2); add the new files to the lists of `keeps_the_type_of_the_mercenary_of_the_reference_characters`, `reads_the_quests_and_waypoints_of_the_reference_characters`, `every_item_of_the_reference_characters_occupies_whole_bytes`, `the_complete_items_of_the_reference_saves_have_an_identifier_and_the_compact_ones_none`, `the_item_lists_of_the_reference_characters_are_located`, `every_reference_item_moves_by_its_position_bits_alone` and the others that loop over the saves.
2. `backend/crates/d2r-save/tests/golden_parse.rs`: one `#[test]` per new save (`check_character("<file>")`, or the stash function); `backend/crates/d2r-core/tests/golden_describe.rs`: one `check(<file>, Language::En)` and one `Fr` per new save. The other tests that name the reference saves (`grep -rln '"Eikar.d2s"' backend/crates`) may need the new saves only when they test a version-dependent behaviour.
3. Regenerate the golden files on the feature branch (through the runner):

   ```bash
   export PATH="/mnt/c/Users/Alexandre/.cargo/bin:$PATH"
   cd backend
   D2R_GOLDEN_UPDATE=1 WSLENV="D2R_GOLDEN_UPDATE/w:$WSLENV" cargo.exe test --workspace --no-fail-fast
   ```

   Run it twice if a read-only test failed before its writer. Then review `git diff backend/testdata/golden` line by line: the new `parse/<file>.json` and `describe/en|fr/<file>.json` must hold the values of the game; in `api/en|fr/`, expect changes in the character lists, the folders, the counts, the searches and the scans (a new character is listed), and **no** change in the values of the existing characters. Any other difference is a bug. Golden JSON written by a test keeps its keys sorted (see `backend/testdata/golden/README.md`); its "Content" and "Server conditions" sections count the reference saves ("9 `.d2s` and 1 `.d2i`", "the 10 reference saves"): update these counts.
4. The contract does not change for a format version alone: `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` stay identical (`cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml`). If a field was exposed (another procedure), both copies change in the same increment as the golden files.

### 10. Front end

Nothing for the format itself. Only if the new version comes with a new `gameVersion` value (a new expansion): `backend/crates/d2r-core/src/scan_labels.rs:153` (`game_version_label`, test in the same file) and the `gameVersion.*` keys of `translations/en.json` / `fr.json`; on the front end, `frontend/src/components/CharacterCard.vue:65` (badge shown for `gameVersion === 3` only, with the i18n keys `rotw` / `rotwTitle` of `frontend/src/locales/en.ts` and every other `locales/<code>.ts`) and its test `CharacterCard.test.ts`. The expansion itself is still derived from `game_version > 1` (`character.rs:380`): check that it stays true.

### 11. Checks

1. Through the runners: `cd backend && cargo.exe xtask verify --without-mutants` (fmt, clippy, tests, 100% line and branch coverage, ledgers, cargo deny), and the mutations of the diff (`cargo.exe mutants --in-diff`, see `CLAUDE.md`, "Rust from WSL": patch relative to `backend/`, output to a Windows temporary folder, count checked with `--list`); every `version >= N` boundary must have its mutants caught. Then `cd frontend && npm run test:coverage && npm run build` only if the front end changed.
2. A server on a **copy** of the saves (never 8080, never the real saves), with the new-version saves in the copy:

   ```bash
   cargo.exe run --release -p d2r-server -- --d2r.saves-dir='C:\path\to\copy' \
     --d2r.settings-file='C:\path\to\tmp\settings.json' --d2r.port=18192 --d2r.tray=false \
     --d2r.web-dir='C:/path/to/copy-of-dist/'
   ```

   Stop it with `--quit` and **the same** `--d2r.settings-file` (otherwise `--quit` stops the user's own instance). Check: the Scans tab lists no error for the new saves; each character shows the name, class, level, gold, statistics, mercenary, quests and waypoints the game shows; a few items per save have the properties and positions of the game; the shared stash shows every tab.
3. A move on the copy: move an item inside a new-version save and between two new-version saves; then, with the user's agreement, open the copy in the game (copy it back into a **test** profile chosen by the user, never over the real saves) to check that the game accepts the files (size, checksum, item position).

### 12. Documents to update

| Document | What to write |
|---|---|
| `README.md` | "Limitations": "`.d2s` saves of versions 97 to <new>"; the game version and the commits of the table sources in "Sources and licences" |
| `doc/functional/user-guide.md` | "Known limitations": versions 97 to <new> and the game version name; regenerate the PDF (`npm run user-guide:pdf`, `frontend/public/user-guide.pdf`) |
| `doc/functional/functional-specification.md` | `EF-SCAN-02` (supported formats) |
| `doc/functional/business-rules.md` | "Versions" (line "`.d2s` of versions 97 to 105"), "Where an item lies" (position bits "in every version 97 to 105", size and checksum offsets), the quest layout ("same layout in versions 97 to 105"), and any new rule found (with its source: "deduced from the game" or the parser cited) |
| `doc/technical/architecture.md` | the `d2r-save` row of the crate table and the module tree ("v97 to v105", "item families per version 97 / 99 / 105"), the new codec folder, a renamed `SOURCES_*` constant |
| `doc/development/testing.md` | "Current state" row (tests added, golden files), "Reference saves" (new file, version, approval date) |
| `backend/testdata/golden/README.md` | the number of reference saves |
| `CLAUDE.md` | "Architecture (landmarks)": `read_d2s` v97–v<new> |
| [game-data-update.md](game-data-update.md) | the "New save format version" row and the version range quoted in "How an item is stored in a save"; this file: the "versions read today" tables |
| `.groma/` | the save reader component says "versions 97 to 105": do not edit it by hand; run `groma agent-instructions` and the curation guide it names, with the user |
| Code doc comments | `d2r-save/src/lib.rs:2`, `character.rs:1`, `item.rs:482`, `item_position.rs:4`, `codec_tables.rs:80`, `d2r-core/src/codec_tables.rs:1` and `:17` |

### 13. Optional: refuse versions above the last known one

Today a newer version is read with the latest rules, which is right when Blizzard only bumps the number and dangerous when a header field moved silently (see "What happens today", 3). Adding an upper bound (`UnsupportedVersion` for `version > LAST_VERSION`, message "Unsupported save version: N" already translated) is a **user decision**: it would turn every save of a new patch unreadable until a release, even when nothing changed. If chosen: `LAST_VERSION` next to `FIRST_VERSION` (`character.rs:12`), the check in `read_d2s` and in `read_d2i` (which has no version check today: a tab error), tests on both sides, `EF-SCAN-02`, `business-rules.md`, user guide.

## Pitfalls

- **Silent misreads**: a field that moved without changing the total size of its section is never detected by the markers. Always compare the values read with the game, field by field, on a pair of saves of the same character.
- **Only the first error is visible**: once an item misaligns, its whole item list (the items before it included) and the lists after it are lost and the error points to wherever the bits stopped making sense, often after the real cause. Read the bits from the start of the first failing item.
- **Reference saves are never modified**, and are added only with the user's approval; the cases they do not reach are built with `BitWriter` in the tests.
- **Every new save changes the API golden files** (the replay copies every save of `backend/testdata/saves/`). Expect a large but explainable diff; review it.
- **Golden key order**: a key added to a golden JSON written by a test goes in its alphabetical place (`cargo test --workspace` turns serde_json's `preserve_order` on, cargo-mutants does not).
- **Mutations of version boundaries**: `version >= 106` gives `>`, `<`, `==` mutants; a test on 105 and one on 106 kill them. `xtask verify` requires 100% line **and** branch coverage: every new branch needs its own test.
- **cargo-mutants** tests a copy of `backend/` alone: reference saves and tables must stay under `backend/`.
- **Line endings**: `crates/*/donnees/**` and `testdata/**` are `-text`; the code is `\n` (`rustfmt.toml`).
- **Lints**: `unreachable_pub` (a helper used only inside `d2r-save` is `pub(crate)`), `clippy::cast_possible_truncation` (use `read_bits_u8::<N>` / `read_bits_u16::<N>`, `u16::try_from`).
- **Two version fields**: `Character.version` (save format, 97…) and `Character.game_version` (1 classic, 2 Lord of Destruction, 3 Reign of the Warlock, from the header). They are different things; a format change does not imply a new `game_version`.
- **The `.d2i` has one version per tab**: a file can in theory mix tab versions; the move compares the tab's version, not the file's.
- **Mixed versions after a patch**: saves of the old version stay until the game rewrites them; the move refuses an item between two versions (`VERSION_MISMATCH`), which users will meet. Say it in the release note.
- **Windows only**: no WSL path conversion, no `cfg(not(windows))`; from WSL, `cargo.exe`, and `curl.exe` from `System32` to reach the test server.
- **Never test on the real saves, never on port 8080**, and stop only the server you started (`--quit` with its own `--d2r.settings-file`).

## Checklist

- [ ] Backlog task, feature branch, user's approval for the reference saves
- [ ] Pair of saves (old / new version) and values noted in the game
- [ ] Layout differences found (markers, header bytes, items, codec tables) and written in the task's notes
- [ ] `donnees/codec/<version>/` and `for_version` arm, if the tables changed; `SOURCES_*` of `d2r-core` switched if they become current
- [ ] `character.rs` header / sections, `item.rs` fields, `stash.rs` tab header: tests first, both sides of each boundary
- [ ] Position bits, size and checksum checked (`item_position.rs`, `graft.rs`, `stash_graft.rs`)
- [ ] New errors / sections translated (`en.json`, `fr.json`, `error_messages.rs`)
- [ ] Reference saves added to `reference_saves.rs`, `golden_parse.rs`, `golden_describe.rs`, `graft.rs`, `stash_graft.rs`
- [ ] Golden files regenerated, diff reviewed; `openapi.yaml` copies identical
- [ ] Runners green (`xtask verify --without-mutants`, mutations of the diff; front end if touched)
- [ ] Copy of the saves checked against the game, a move opened in the game
- [ ] Documents updated (README, user guide + PDF, `EF-SCAN-02`, `business-rules.md`, `architecture.md`, `testing.md`, golden README, `CLAUDE.md`, `game-data-update.md`, this file)
