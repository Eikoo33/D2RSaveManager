# New game mode (a kind of game after Reign of the Warlock)

[← Index](../../llm.md)

Manual procedure for an expansion of Diablo II: Resurrected that adds a **kind of game**. A kind of game is a group of characters that never meets the others. Reign of the Warlock added one after the Expansion.

A game mode is a kind of game (Expansion, Reign of the Warlock) and softcore or hardcore. Classic, the game without its expansions, is not supported. Its characters are ignored (`is_classic` of `d2r-core` `game_mode`). A new kind of game therefore adds two modes: its softcore and its hardcore. The rules of the modes are in [business-rules.md](../functional/business-rules.md#game-modes). Their code is in [rules-implementation.md](../technical/rules-implementation.md#game-modes).

In this procedure, the new kind has two names:

- `<kind>`: its API key, in lower case, e.g. `rotw` for Reign of the Warlock;
- `<Kind>`: its Rust variant, e.g. `Warlock`.

### Symptoms today

| What the game brings | Symptom |
|---|---|
| characters whose game version is 4 or more | listed in **every** mode, without a kind of game. No item moves between them and a save of a known mode ("unknown mode") |
| a shared stash file with a new name | read as a stash of the Expansion, or of Reign of the Warlock if its name starts with `modern`. It shows in the wrong mode, and items could move between two kinds of game |
| a personal stash of another size | items drawn outside the grid, or a move placed on a wrong size |
| backups | the files of the new characters are not copied. A backup only copies the files of a supported mode |

### Related procedures

[game-data-update.md](game-data-update.md) holds the general steps of a patch:

- spot the problem in the Scans tab and the log;
- work on a copy;
- get the new tables;
- the tables of each kind of game: the Expansion and Reign of the Warlock each have their own folder, with the same rows ([Tables of each kind of game](game-data-update.md#tables-of-each-kind-of-game));
- golden files;
- running the tests.

A new kind of game usually comes with other changes:

- [new-save-format.md](new-save-format.md): a new version of the save files, and the label of the new game version;
- [new-item-location.md](new-item-location.md): a new stash tab or a grid of another size;
- [new-class-or-skills.md](new-class-or-skills.md), [new-item-type.md](new-item-type.md), [new-item-quality-or-field.md](new-item-quality-or-field.md).

## Before starting: facts to collect and decisions to ask

Create, in the game, a softcore and a hardcore character of the new kind, then quit the game. Compare the saves folder before and after.

| Fact | Where to read it |
|---|---|
| the game version of the new characters | the byte read as `Character.game_version` (`d2r-save` `character.rs`). Today: 1 Classic (ignored), 2 Expansion, 3 Reign of the Warlock |
| the name of the shared stash files the game created, softcore and hardcore | the saves folder |
| the size of the personal stash | the row of the stash in `inventory.txt` of the game data: column `gridX` (the number of columns) and column `gridY` (the number of rows). Check it in the game itself too |

If the game created no shared stash file at all, the kind has no shared stash, like Classic. Ask the user whether the kind is worth supporting: the application exists to pass items between characters.

Decisions to ask the user:

| Decision | Today |
|---|---|
| the name of the kind in the interface, in each language | "Reign of the Warlock" in both |
| its place in the order of the modes (`gameModes` of the status) | the newest kind first |
| whether it becomes the mode chosen by default | Reign of the Warlock softcore. A change moves nobody's saves. See the pitfall on the files without a suffix |
| the reference saves to version | one softcore and one hardcore character per kind, and the hardcore stash |

## How a kind of game is represented today, end to end

| Layer | File | Name | What it does |
|---|---|---|---|
| `d2r-game-data` | `src/game_kind.rs` | `GameKind` | the kinds, with `ALL`, `key` (the API key), `from_key`, `accepted_keys` (the keys named in a refusal) |
| | | `GameKind::of_game_version` | the kind of a character from its game version |
| | | `GameKind::describing` | the kind whose tables describe a character: its kind, or Reign of the Warlock for an unknown game version |
| | `src/per_kind.rs` | `PerKind`, `excel!` | the game tables of each kind: one loader per kind, and the path of a table in `donnees/excel/<kind>/` |
| `d2r-core` | `src/game_mode.rs` | `GameMode::ALL` | the four modes, in the order of the lists of modes |
| | | `GameMode::of_shared_stash` | the mode of a shared stash from its file name |
| | | `GameMode::default` | the mode chosen when the settings name none |
| | | `Display` of `GameMode` | the mode in English, for the logs |
| | | `GameMode::backup_suffix` | the suffix of the dated backup folder of a mode (`ROTW`, `ROTW-HC`, `EXPANSION`, `EXPANSION-HC`) |
| | `src/placement.rs` | `Grid::PERSONAL_STASH` | the size of the personal stash, the same for every kind |
| | `src/scan_labels.rs` | `game_version_label`, `stash_name` | the label of a game version, the name of a shared stash |
| | `src/collection_catalogue.rs` | `Catalogue::game` | the catalogue of the collection of each kind: everything the tables count, minus the list kept by hand for the other kind (`expansion-only.txt` for Reign of the Warlock, `reign-of-the-warlock-only.txt` for the Expansion) |
| | `translations/en.json`, `fr.json` | `gameMode.kind.<kind>`, `gameVersion.*` | the texts. `<kind>` is the API key of the kind (`gameMode.kind.rotw`), as in the front end |
| `d2r-app` | `src/item_move/move_error_reports.rs` | `mode_label` | the name of a mode in a refusal |
| | `src/settings.rs` | `game_kind_update` | checks the kind of a change of settings |
| `d2r-infra` | `src/json_move_buffer_store.rs` | `JsonMoveBufferStore::file` | the buffer file of a mode, named from `GameKind::key` |
| | `src/json_favourites_store.rs` | `JsonFavouritesStore::folder_of` | the folder of the favourite lists of a mode, named from `GameKind::key` |
| contract | `doc/technical/openapi.yaml` and its copy `backend/testdata/openapi.yaml` | schema `GameKind`, `gameKind` of the settings change and of `CharacterInfo` | the enum of the kinds |
| front end | `src/api.ts` | `GAME_KINDS` | the kinds offered by the selector of the header |
| | `src/locales/<code>.ts` | `gameMode.kind.<kind>` | the name of the kind |

Nothing else names a kind. The scan, the move, the buffer, the favourite lists, the folders and the header work on any `GameMode`. They describe a save with `ItemDescriber::game(kind)`, or a table with `<Table>::game(kind)`, for the kind of that save.

## Procedure

Each step is a feature increment: test first, then the code, as in [testing.md](../development/testing.md).

### 1. Reference saves

1. Copy the new characters, and the new hardcore stash if there is one, into `backend/testdata/saves/`, with the user's approval.
2. Follow [backend/testdata/golden/README.md](../../backend/testdata/golden/README.md). Each new save gets its golden files in `parse/` and `describe/`. Every `api/` golden file that lists characters changes.

### 2. `d2r-game-data` and `d2r-core`: the kind and its tables

The changes of `GameKind` go into `backend/crates/d2r-game-data/src/game_kind.rs`. The other changes go into `backend/crates/d2r-core/src/game_mode.rs`. Write the tests first, in the file of each change. One test on `GameKind` is in `game_mode.rs`: `the_mode_of_a_character_is_its_kind_and_its_hardcore_flag`.

| Change | Test to extend |
|---|---|
| a variant `<Kind>` of `GameKind`, added to `ALL`, with its key in `key` | `the_key_of_a_kind_is_its_short_lower_case_name_and_reads_back` |
| its game version in `of_game_version` | `the_kind_of_a_character_is_its_game_version_and_classic_is_none`, `the_mode_of_a_character_is_its_kind_and_its_hardcore_flag` |
| its two modes in `GameMode::ALL`, at the place decided | `the_modes_are_listed_warlock_first_and_softcore_before_hardcore`, `the_modes_found_are_listed_once_in_the_order_of_all_the_modes` |
| the name of its shared stash files in `of_shared_stash` | `the_mode_of_a_shared_stash_is_read_from_its_file_name` |
| its English name in `Display` | `a_mode_is_written_in_english_for_the_logs` |
| its suffix in `backup_suffix`, in capitals, never renamed afterwards | `the_suffix_of_the_dated_backups_of_a_mode_is_fixed_and_upper_case` |

- `ALL` of `GameKind` and of `GameMode` are arrays of a fixed length. Change the length with the content.
- `of_shared_stash` reads a prefix of the file name. Test the new name against the existing ones in both directions. A new name that also starts with `modern` must not be read as Reign of the Warlock.
- A kind without a shared stash needs nothing in `of_shared_stash`.

**The tables of the new kind**, in `d2r-game-data`. Once the variant exists, the crate does not compile without these tables. The compiler points at the `match` of `PerKind::get`.

1. Add the folder `d2r-game-data/donnees/excel/<kind>/` with every description table, and its codec copy `d2r-game-data/donnees/codec/105-<kind>/` ([Tables of each kind of game](game-data-update.md#tables-of-each-kind-of-game)).
2. In `codec_sources.rs`, add a constant that embeds the codec copy, like `SOURCES_105_EXPANSION`.
3. In `per_kind.rs`, add to `PerKind` a third field and its loader for the new kind.
4. Each table module passes its loader to `PerKind::new`. They are `codec_tables.rs`, `affixes.rs`, `experience.rs`, `states.rs`, `missiles.rs`, `skills_and_classes.rs`, `uniques_and_sets.rs`, `runewords.rs`, `properties.rs`, `gems.rs` and `mercenaries.rs`.
5. Extend the test of the kinds of game with the new kind:

   | Module | Test |
   |---|---|
   | `per_kind.rs` | `each_kind_of_game_has_its_own_table` |
   | `states.rs` | `the_states_of_a_group_are_these`: the states of each group, by kind |
   | `missiles.rs` | `every_missile_of_the_description_of_a_skill_is_a_missile_of_the_same_kind_of_game`: the number of missiles, by kind |
   | the nine other modules of point 4 | `each_kind_of_game_has_its_own_…` |

6. `GameKind::describing` (`game_kind.rs`) finds the new kind from the new game version, through `of_game_version`. Change its fallback only if the new kind becomes the latest.

The tables of the new kind may lack a base. The scan then ignores the items of this base in the saves of the new kind (`scan::is_ignored`). There is no code to add. The cells of such an item take its size in the tables of Reign of the Warlock (`occupancy` of `placement/occupancy.rs`). If the reading knows bases that Reign of the Warlock lacks, read their size in the tables of the latest kind instead ([Item of a base unknown to its kind of game](../technical/rules-implementation.md#item-of-a-base-unknown-to-its-kind-of-game)).

### 3. `d2r-core`: texts and sizes

1. `translations/en.json` and `fr.json`: the key `gameMode.kind.<kind>`, in its alphabetical place. `mode_label` uses this key.
2. `scan_labels.rs` `game_version_label`: the label of the new game version, with its key `gameVersion.*` (detailed in [new-save-format.md](new-save-format.md)).
3. `scan_labels.rs` `stash_name`: only if the stashes of the new kind need other names than "hardcore" / "softcore".
4. `collection_catalogue.rs` `Catalogue::game`: the catalogue of the collection of the new kind. The compiler points at this `match` as soon as the variant exists. The user decides which entries the new kind holds, because the tables do not tell it (see [Keeping the lists of what only exists in one kind of game](collection-kind-only-lists.md)). Ask, then pin its counts in `collection_catalogue/tests.rs`.
5. `placement.rs`: only if the personal stash of the new kind is not 10 × 10. Today the size is one constant, `Grid::PERSONAL_STASH`, written again in the front end. It must become a function of the kind of game, served by the API. Follow case C of [new-item-location.md](new-item-location.md).

### 4. `d2r-app`

1. `item_move/move_error_reports.rs` `mode_label`: the key of the new kind. The compiler points at this `match` as soon as the variant exists.
2. Nothing else changes:
   - `game_kind_update` accepts every key of `GameKind::ALL`;
   - the scan, the move, the buffer and the favourite lists take the mode as a value;
   - for the collection, the scan gathers a `ModeEntries` for each mode of `GameMode::ALL` it does not show (`scan_saves_and_characters` of `scan/snapshot.rs`). The new modes get theirs by themselves.
3. Add a test of a move between the new kind and another one in `item_move/move_service/tests/game_modes.rs`, on the new reference saves. The move must be refused with [`DIFFERENT_GAME_MODE`](../technical/api.md#different-game-mode) (the API code of a move between two modes).

### 5. `d2r-infra`: nothing to write

The buffer file and the folder of the favourite lists are named from `GameKind::key`: `move-buffer-<kind>.json`, `move-buffer-<kind>-hardcore.json`, `favourites/<kind>/`, `favourites/<kind>-hardcore/`. Their tests loop on `GameMode::ALL` and cover the new modes by themselves.

### 6. Contract and golden files

1. `doc/technical/openapi.yaml`: add the new key to the schema `GameKind`. Add it to the two inline enums of `gameKind` too: the change of settings and `CharacterInfo`. Copy it to `backend/testdata/openapi.yaml` and check both with `cmp`.
2. Regenerate the golden files and review their difference line by line, as in [game-data-update.md](game-data-update.md).

### 7. Front end

| File | Change | Test |
|---|---|---|
| `src/api.ts` | the key in `GAME_KINDS` | `GameModePicker.test.ts`: the options of the selector |
| `src/locales/en.ts`, then every other `locales/<code>.ts` | `gameMode.kind.<kind>` | the parity test of `i18n.test.ts` |

### 8. Installer (`installer/windows/D2RSaveManager.iss`)

The page "Game mode" of the setup offers the kinds of game (see [windows-installer.md](../installation/windows-installer.md#game-mode-page)). The script has no automated test.

1. **Value**: a constant beside `KindRotw` and `KindExpansion`, holding the key of the new kind (`GameKind::key`).
2. **Label**: a `CustomMessages` entry beside `GameKindRotw` and `GameKindExpansion`, in every language of the setup, with the text of `gameMode.kind.<kind>` of the front end.
3. **List**: one more item of `Kinds` in `CreateModePage`, which builds the page. The order of the list is the order of the positions below.
4. **Position**: the position of the new kind in `InitialKindIndex` and in `ChosenKind`. `InitialKindIndex` reads `/GAMEKIND`. `ChosenKind` gives the value written to `settings.json`.
5. **Default**: the first item of the list is the kind proposed. *Decision*: ask the user whether the new kind becomes the default.
6. **Header comment**: the values named for `/GAMEKIND=`.
7. **Documents**:
   - `windows-installer.md`: the table of the page and the parameter `/GAMEKIND`;
   - [`EF-INS-05`](../functional/functional-specification.md#ef-ins-05) of the functional specification;
   - the cases of part 6 of [installer-manual-test.md](installer-manual-test.md). Then follow that procedure on a test account.

### 9. Checks

1. The runs of [game-data-update.md](game-data-update.md): Rust gates, front-end gates.
2. On a copy of the saves holding characters of every kind:
   - the selector of the header offers the new kind. "Switch" lists its characters and its shared stash only;
   - the Transfer tab refuses a move between the new kind and another one, and names both modes;
   - the buffer and the favourite lists of the other modes are unchanged after a switch;
   - the log holds `Game mode: <Kind in English>, softcore`.

## Documents to update

| Document | What |
|---|---|
| `doc/functional/business-rules.md` ("Game modes") | the table of the kinds, the mode of a save, the order of the modes, the personal stash |
| `doc/technical/rules-implementation.md` ("Game modes") | the keys of `GameKind` |
| `doc/functional/functional-specification.md` ([`EF-MOD-01`](../functional/functional-specification.md#ef-mod-01), [`RG-MOD-01`](../functional/functional-specification.md#rg-mod-01), [`RG-MOD-03`](../functional/functional-specification.md#rg-mod-03), [`RG-MOD-10`](../functional/functional-specification.md#rg-mod-10)) | the kinds offered, the order |
| `doc/technical/api.md`, `data-model.md`, `openapi.yaml` | the values of `gameKind` |
| `doc/technical/storage.md` | the files of the buffer and the folders of the favourite lists |
| `doc/technical/configuration.md` | the values of the setting [`gameKind`](../technical/configuration.md#gamekind) |
| `doc/functional/user-guide.md` | the section "Game modes", and its screenshots if the header changes |
| `backend/testdata/golden/README.md`, `doc/development/testing.md` | the reference saves and the figures |
| this procedure | the tables "today" |

## Pitfalls

| Pitfall | Why |
|---|---|
| **Do not rename the key of an existing kind without taking over the old one** | it is written in `settings.json` ([`gameKind`](../technical/configuration.md#gamekind)). It names the buffer files and the folders of the favourite lists. A renamed key loses them. See the take-overs below the table |
| **Never rename a backup suffix** | the dated folders already written carry it. A renamed suffix hides them from the Restore window of the Backups tab |
| **Do not move the files without a suffix** | `move-buffer.json` of an older version and the lists at the root of `favourites/` belong to Reign of the Warlock softcore, whatever the mode chosen by default becomes. See the code below the table |
| **A character without a known kind is listed in every mode** | until `of_game_version` knows its game version. No item moves from it to a save of a known mode |
| **The shared stash is recognised by its file name only** | nothing in a `.d2i` names its kind of game. An unknown name falls into the Expansion |

The key of Reign of the Warlock is `rotw`. The code still reads its old key, `warlock`, in three places:

| Take-over | Old data read | What the code does |
|---|---|---|
| `OLD_WARLOCK_KEY`, read by `apply` of `d2r-app` `settings.rs` | the value `warlock` of [`gameKind`](../technical/configuration.md#gamekind) in `settings.json` | reads it as Reign of the Warlock and logs it at `INFO` (see [What the logs record](../technical/configuration.md#what-the-logs-record)). The next save of the settings writes `rotw` |
| `JsonMoveBufferStore::old_files`, and `remove_replaced` of `d2r-infra` `json_move_buffer_store.rs` | `move-buffer-warlock.json`, `move-buffer-warlock-hardcore.json` | reads the old file while the mode has no file of its own. Deletes it after the first write of the new file |
| `moved` of `d2r-infra` `json_favourites_store.rs`, called by `JsonFavouritesStore::folder_of` | the folder `favourites/warlock-hardcore/` | renames it to `favourites/rotw-hardcore/` at its first use, when that folder does not exist yet |

What this means for a new kind:

- Its key is never `warlock`. A `settings.json`, a buffer file or a folder of lists that still holds this old key would then belong to the new kind instead of Reign of the Warlock.
- To rename the key of a kind, write the same three take-overs for its old key.

The folder `favourites/rotw/` is named from the key too.

The files without a suffix are handled by:

- `JsonMoveBufferStore::old_files`;
- `JsonFavouritesStore::root_lists_moved`, called by `folder_of`. It moves those lists to `favourites/rotw/`.

## Checklist

- [ ] Game version, stash file names and personal stash size collected; decisions asked.
- [ ] Reference saves versioned with the user's approval.
- [ ] `GameKind` (variant, `ALL`, `key`, `of_game_version`), `GameMode::ALL`, `of_shared_stash`, `Display`.
- [ ] Tables of the kind in `d2r-game-data`: `donnees/excel/<kind>/`, `donnees/codec/105-<kind>/`, `PerKind` and its loaders.
- [ ] Texts: `gameMode.kind.<kind>` and `gameVersion.*` in `en.json` and `fr.json`; `mode_label`.
- [ ] Personal stash, if the size differs.
- [ ] Contract: the three enums of `openapi.yaml`, its copy identical; golden files reviewed.
- [ ] Front end: `GAME_KINDS`, locales.
- [ ] Installer: value, label, list, positions, header comment; manual test of part 6.
- [ ] Gates green, check on a copy, documents updated.
