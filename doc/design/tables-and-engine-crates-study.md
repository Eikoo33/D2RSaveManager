# Study of the crates of the tables and of the engine

[← Index](../../llm.md)

This document says how to take two crates out of the backend: `d2r-game-data`, the tables of the game (Backlog task TASK-259), and `d2r-calculation-engine`, the calculation of the character sheet (Backlog task TASK-258). It treats both as one path, from the present code to the final state. It is the reference of the work. The decisions and the progress are in the two tasks.

The facts were read in the code at the commit `9461847e4`. A module that changed since must be read again. The section [What was not checked](#what-was-not-checked) lists the rest.

## Summary

1. **Order: confirmed, with one change.** Tables first, engine second. But the links are cut first, in place, inside today's crates. Both moves then become almost pure file moves.
2. **Why not engine first.** Only one link blocks it (`statistics::Elements` in `mercenaries.rs`). But the 158 import lines of the engine that name table modules would be rewritten twice.
3. **`d2r-game-data`**: 26 files of `d2r-core` (about 11,200 lines, about 300 tests), `txt_table` and the raw sources of `d2r-save`, and all 3.9 MB of game files. Eight changes are needed first (see 1.3): the five links that the task lists, the split of `game_mode`, and two groups of tests. Four more points were found.
4. **`d2r-calculation-engine`**: the 24 files of `statistics` (23,765 lines, 481 tests) and 9 integration test files. `placement/attributes` stays whole in `d2r-core`.
5. **Main risk, not in the tasks: the mutation gate.** cargo-mutants runs only the tests of the crate it mutates. A mutant killed today by a test of another module may survive after a move. Coverage will not show it. Not measured.
6. **Frank view.** The tables crate is worth doing. The engine crate has a weaker gain: `statistics` is already a closed module tree, and about 33 internal items of `d2r-core` must become public for it. Measure the build times first (increment 0), then decide.
7. **TASK-250 (runeword workshop) does not need the engine.** Its criteria name no statistic. It needs the tables and the scan.
8. **Taken into account:** the work stops after the crate of the tables, and the crate of the engine starts only on a new request; one address for each type at the end; the raw texts are closed; the mutants run on each new or changed crate, with tests added for the survivors; the entry of the engine is the last step. The three lines of `tools/groma-accepted.txt` that name moved tables are approved. The four lines that name `statistics` need the same approval in C2.
9. **Nothing was compiled, tested or mutated.** Every link below was read in the code. The section [What was not checked](#what-was-not-checked) gives the rest.

## Target and global path

```
d2r-game-data   (serde, serde_json; no crate of the application)
   ^   ^   ^
d2r-save   |   |          d2r-save -> d2r-game-data
   ^       |   |
d2r-core --+   |          d2r-core -> d2r-save, d2r-game-data
   ^           |
d2r-calculation-engine ----+          d2r-calculation-engine -> d2r-core, d2r-save, d2r-game-data
   ^
d2r-app                   -> d2r-calculation-engine, d2r-core, d2r-save, d2r-game-data
d2r-http                  -> d2r-app, d2r-core, d2r-calculation-engine, d2r-game-data
d2r-infra                 -> d2r-game-data; d2r-server and d2r-replay: for their tests only
```

Path: phase 0 baseline, phase A cuts in place, phase B tables, stop point 1, phase C engine, stop point 2, phase D entry of the engine.

### The order, compared

| Order | Links that block it | Edited twice | Stop points |
|---|---|---|---|
| Tables first, no preparation | 5 production links and 3 groups of tests (see 1.3) must be cut inside the big move | nothing | coherent, but one very large increment |
| Engine first | 1 link: `mercenaries.rs` uses `statistics::Elements` | 158 import lines of `statistics` (`crate::x`, then `d2r_core::x`, then `d2r_game_data::x`); 6 raw-file paths in its tests | coherent, but the engine sits on a `d2r-core` that still holds the tables |
| **Cuts in place, then tables, then engine (advised)** | none left at move time | the same files twice, on different lines (158 table lines in phase B, 48 `placement` / `describe` lines in phase C) | each cut is a small, harmless refactor; coherent after every increment |

Parallel work: the cuts of phase A, mostly. The moves are sequential, because they all edit `lib.rs` and the same import lines.

## 1. Boundary of `d2r-game-data`

### 1.1 Every module of `d2r-core`

| Module | Goes to | Why, and what blocks |
|---|---|---|
| `language` | tables | used by `string_table`. Whole file. No re-export at the end: see [One address](#one-address-for-language-gamekind-itemstat-and-elements) |
| `game_mode` | **split** | `GameKind` and its methods go down (new `game_kind.rs`). `GameMode` and `is_classic` stay: softcore, hardcore and stash file names are not game tables |
| `per_kind` | tables | `PerKind` and the macro `excel!` stay `pub(crate)`. No use outside the table modules (checked by grep) |
| `string_table`, `affixes`, `gems`, `runewords`, `uniques_and_sets`, `experience`, `states`, `quest_names`, `chronicle_sources` | tables | they read game files. No upward link |
| `codec_tables` | tables, after 2 cuts | `Category::label` uses `translations`. `CodecTables::knows` takes `d2r_save::item::Item` |
| `properties` (+ `columns`, `effects`, `ranges`) | tables, after 2 cuts | uses `d2r_save::item::ItemStat`. 7 tests use `ItemDescriber` |
| `skills_and_classes`, `skill_buttons`, `skill_description`, `skill_effects`, `skill_formulas`, `skill_screen`, `skill_use`, `missiles` | tables | see point 4. No cut needed |
| `mercenaries` | tables, after 2 cuts | `identity` takes `Character` and uses `translations`. `Elements` comes from `statistics` |
| `rune_upgrades` | **stays** (differs from the task) | it embeds no file. Its own header says "deduced from the game: `cubemain.txt` is not embedded" |
| `translations` | stays | texts of the application, not of the game. Its tests scan `crates/*/src`, so new crates are covered without change |
| `describe/*` (with `reference`, `reference_base`, `rolls`, `table_rows`) | stays | every file is an `impl ItemDescriber`. Rust forbids such methods outside the crate of the type |
| `placement/*`, `spare_copies`, `collection_catalogue`, `move_buffer`, `scan_labels`, `search`, `save_files`, `quest_status`, `text` | stays | they use `describe`, `Item` or `Character` |
| `statistics/*` | engine | point 3 |

### 1.2 Every module of `d2r-save`

| Module | Goes to | Why |
|---|---|---|
| `txt_table` (190 lines, 10 tests) | tables | `TxtTable` and `trim`. Used by about 25 files of `d2r-core` |
| `codec_tables` | tables, except the errors | The file becomes `d2r_game_data::save_codec`. Its sources go to `codec_sources`. `d2r-save` keeps `stat_of` and `base_of`, which turn an absent row into a `ReadError`: see [The raw texts closed](#the-raw-texts-closed) |
| `item` | stays, except the struct `ItemStat` | `ItemStat` (3 public integers) is defined in tables. A temporary re-export goes away at the increment O4 |
| all the others | stay | |

Both modules have a `CodecTables` and an `ItemBase`. Their module tells them apart: `save_codec` for the reader, `codec_tables` for the description. `d2r-app` only uses those of the description (24 imports checked).

### 1.3 The cuts, exact

| # | Cut | New form | Callers to change |
|---|---|---|---|
| 1 | `Elements<T>` out of `statistics.rs` (struct, `map`, `zip`) | new `elements.rs`. `statistics.rs` keeps `pub use …::Elements;` | `mercenaries.rs` (2 import lines). Nobody else |
| 2 | `Category::label(self, language)` | `pub fn category_label(category: Category, language: Language) -> &'static str` in `scan_labels` | `describe/described_item.rs` (2), `describe/reference_base.rs` (1), `d2r-app` `collection/collection_view.rs` (2) and `scan/item_search.rs` (1), `d2r-http` `router/tests.rs` (1). Test `labels_of_the_categories_in_french_and_in_english` moves with it |
| 3 | `CodecTables::knows(&self, &Item)` | `pub fn knows(tables: &CodecTables, item: &Item) -> bool`, new module `known_items` of `d2r-core` | `d2r-app` `scan.rs`, `placement/limited_charms.rs`, `placement/attributes.rs` (fn `known`). Test `a_base_of_reign_of_the_warlock_only_is_unknown_to_the_expansion` moves |
| 4 | `Mercenaries::identity(&self, &Character, …)`, `MercenaryIdentity`, `kind_name` | new module `mercenary_identity` of `d2r-core`: `pub fn identity(mercenaries: &Mercenaries, character: &Character, strings: &StringTable, skills: &SkillsAndClasses, language: Language) -> Option<MercenaryIdentity>` | `d2r-app` `scan/character_scan.rs` (1 call, plus the imports of `MercenaryIdentity`), `d2r-core/tests/mercenary_level_reference_saves.rs`. The 6 identity tests and their helpers (`identities`, `identity_strings`, `identity_skills`, `hiring`) move. It only needs what is already public: `mercenary`, `level`, `level_experience`, `name_key`, the fields of `MercenaryDef` |
| 5 | `ItemStat` | defined in `d2r_game_data::item_stat`, with a temporary re-export in `d2r_save::item` | 45 import lines, at the increments O1 to O4 |
| 6 | `GameKind` | `d2r_game_data::game_kind`. `d2r_core::game_mode` keeps `pub use` | none outside. The moved files change `crate::game_mode::GameKind` to `crate::game_kind::GameKind` |
| 7 | Tests of `properties/effects.rs` | 8 of its tests, and 1 of `properties.rs`, read described lines (`describe_stats`): they move to `d2r-core/tests/described_properties.rs`. The other tests stay and take their tables from `CodecTables::game`, `Properties::game`, `SkillsAndClasses::game`, `UniquesAndSets::game` in place of `ItemDescriber::game(kind).codec` (the same static objects) | test code only |
| 8 | One test of `properties.rs` calls `ItemDescriber::summed_stat_text` | that test moves to `d2r-core` | test code only |

**Links the task does not list:**

- `ReadError` in the reader view: see [The raw texts closed](#the-raw-texts-closed).
- `placement/equipment.rs` parses `SOURCES_105.itemtypes` itself in production (`EquipmentTypes::parse`: columns `BodyLoc1`, `BodyLoc2`, `Class`). It always reads the 105 tables, whatever the kind of game. A rewrite on the kind of the save would change behaviour for the Expansion. The increment B3 reads the tables of `GameKind::Warlock`, written in the code.
- The tests of `properties` above.
- Tests that embed raw files and do not move: `describe/rolls.rs` (4 files, plus `SOURCES_105.itemtypes`), `statistics/auras.rs` (4), `statistics/lasting_damage.rs` (2). Their paths become `../../../d2r-game-data/donnees/…`. Criterion 2 of TASK-259 allows this in tests.

**Cycles checked:** `d2r-game-data` needs nothing from `d2r-save` or `d2r-core` once cuts 1 to 8 are done. Every upward `use` of the 26 files was listed, production and tests: only those of the table above remain. No test helper is shared across the future borders. The only `::tests::` imports are inside `statistics`.

## 2. Public surface, raw files, licences

**What other crates use today.** `d2r-app` names table modules in 27 files (48 lines): mostly `codec_tables` (`Category`, `CodecTables`, `ItemBase`, `Tier`), `skills_and_classes`, `string_table`, `mercenaries`. `d2r-http` names `codec_tables::Category` in 2 test files only.

**Becomes public only because of the move** (each checked by grep on its real uses):

| Crate | Items |
|---|---|
| tables (17) | `chronicle_sources::source_entry`, `StatDef::acts_by_itself`, `mercenaries::SKILLS`, `properties::{PER_LEVEL, CHANCE_TO_CAST, STAT_FUNCTIONS}`, `Properties::functions`, `DamageByLevel::{at, in_256ths}`, `skill_formulas::{Named, evaluate_with_params, evaluate_with_percent}`, `SkillUse::accepts_bare_hands`, `skills_and_classes::CLASS_CODES`, `uniques_and_sets::OwnBonusCondition`, `UniquesAndSets::own_bonus_condition`, `SetItemDef::permanent_bonuses` |
| core, for the engine (about 33) | in `placement/attributes.rs`: 18 functions (`character_detailed_totals`, `character_counted_items`, `mercenary_level`, the `*_hit_totals`, `*_sheet_totals`, `*_source_stats`, `mercenary_skill_bonuses`…), `ItemSource`, `SourceTotals`, `DetailedTotals` and their fields, `EIGHTHS`, 6 methods of `StatTotals`. In `describe`: `stat::shown_fraction`, `ItemDescriber::shown_sign`, `stats::mean_length` |
| engine | nothing. Its internals are already `pub(super)` or in private modules |

**Kept private:** `PerKind`, `excel!`, `properties::columns`, the `read` functions of the skill modules, `skill_description::description_lines`, `skill_effects::{damage, by_level, formula, texts_with_formulas}`.

**Privacy of the raw files.** The five codec texts of version 105 are public (`SOURCES_105`). The `excel/` and `strings/` texts are private. The work closes the codec texts too: see [The raw texts closed](#the-raw-texts-closed).

**Embedded files.**

- All of `d2r-save/donnees/codec/` and `d2r-core/donnees/excel/` and `strings/` go to `d2r-game-data/donnees/`, same sub-folders.
- The moved sources stay at the same depth (`crates/<crate>/src/x.rs`). So every `include_str!("../donnees/…")` of a moved file, and every `../../../testdata/…` path, stays valid without an edit.
- `d2r-core/donnees/collection/` (2 lists kept by hand) stays, with `collection_catalogue`.
- `translations/en.json` and `fr.json` stay in `d2r-core`.

**Line endings.** `backend/.gitattributes` already says `crates/*/donnees/** -text`. It covers the new folder. Only its comment changes.

**Licences.** `LICENSE-D2ItemToolkit.txt` and `LICENSE-d2s-rs.txt` are identical in both folders (`cmp` done). One copy of each, plus `LICENSE-d2data.txt`, goes to `d2r-game-data/donnees/`.

## One address for `Language`, `GameKind`, `ItemStat` and `Elements`

### The rule

Each of these types has one address at the end, in `d2r-game-data`. No crate re-exports it.

| Type | Final address | Leaves |
|---|---|---|
| `Language` | `d2r_game_data::language::Language` | `d2r_core::language` (the module disappears) |
| `GameKind` | `d2r_game_data::game_kind::GameKind` | `d2r_core::game_mode`, which keeps `GameMode` and `is_classic` |
| `ItemStat` | `d2r_game_data::item_stat::ItemStat` | `d2r_save::item` |
| `Elements` | `d2r_game_data::elements::Elements` | `d2r_core::statistics` |
| `TxtTable`, `trim` | `d2r_game_data::txt_table` | `d2r_save::txt_table` |
| `CodecSources` | `d2r_game_data::codec_sources::CodecSources` | `d2r_save::codec_tables` |

`ItemStat` follows the same rule, for coherence with the decision. The cost is 45 import lines in 41 files, and the compiler catches every miss.

`Elements` costs 3 import lines outside the engine: two in `d2r-app/src/scan/statistics_dto.rs`, one in `auras_on_the_sheet.rs`. Inside the engine nothing changes: `statistics.rs` imports it with a private `use`, and its sub-modules still reach it through `super::Elements`.

### Temporary re-exports

They exist only so that each increment stays small and green. Each one has a removal increment.

| Temporary re-export | Lives in | Created by | Removed by |
|---|---|---|---|
| `pub use crate::game_kind::GameKind;` | `d2r-core/src/game_mode.rs` | A5 | O4 |
| `pub use crate::elements::Elements;` | `d2r-core/src/statistics.rs` | A1 | O4 |
| module `d2r_save::txt_table` re-exporting `d2r_game_data::txt_table::*` | `d2r-save/src/lib.rs` | B1 | B3 |
| `CodecSources`, `ItemTypes`, `SOURCES_105`, `SOURCES_105_EXPANSION`, `STAT_COUNT`, `stat_id` | `d2r-save/src/codec_tables.rs` | B1 | B3 |
| `pub use d2r_game_data::item_stat::ItemStat;` | `d2r-save/src/item.rs` | B1 | O4 |
| module `d2r_core::language` re-exporting `Language` | `d2r-core/src/language.rs` (one line) | B2a | O4 |

After A5 becomes B2a, the re-export of `game_mode.rs` reads `pub use d2r_game_data::game_kind::GameKind;`.

### The increments

Four increments, after the raw texts are closed (B3) and before the engine moves. The engine files are then already at the final address when they move.

| # | Crate | Lines | Parallel |
|---|---|---|---|
| O1 | `d2r-core` | 74 `language`, about 105 `GameKind`, 41 `ItemStat` | yes |
| O2 | `d2r-app` | 92 `language`, about 100 `GameKind`, 3 `ItemStat`, 2 `Elements` | yes |
| O3 | `d2r-http`, `d2r-infra`, `d2r-server`, `d2r-replay`, `d2r-save` | 36 `language`, about 30 `GameKind`, 1 `ItemStat` | yes |
| O4 | remove the four re-exports that are left | 4 lines | after O1 to O3 |

The green of O4 proves that no user of an old address is left.

O1 to O3 can run in parallel: each touches one crate, and the old address still works. Each adds its own line to its `Cargo.toml`, so `Cargo.lock` is regenerated at each merge.

### Crates that gain the dependency on `d2r-game-data`

| Crate | Kind | Evidence |
|---|---|---|
| `d2r-save` | dependency | the reader tables, `ItemStat` |
| `d2r-core` | dependency | every table |
| `d2r-calculation-engine` | dependency | every table |
| `d2r-app` | dependency | 38 production lines name `Language` |
| `d2r-http` | dependency | 7 production lines name `Language`; `GameKind` in `views/saves.rs` and `views/state.rs` |
| `d2r-infra` | dependency | `GameKind` in `json_favourites_store.rs` and `json_move_buffer_store.rs` |
| `d2r-server` | dev-dependency | 4 lines, in `services.rs` (test module), `tests/` and `tray/fakes.rs`. To confirm at compile time: `tray/fakes.rs` is test-only |
| `d2r-replay` | dev-dependency | one line, in the tests of `index.rs` |
| `d2r-overlay`, `xtask`, `d2r-test-tag` | none | no use found |

### What a script can do, what needs an eye

Almost every reference to these modules is a one-line `use`. Four paths `item::ItemStat` in the tests of `statistics/auras.rs` are not, and the message of a test of `translations.rs` names the file `language.rs`. Only the build without the re-exports finds the four paths.

| Edit | Lines | How |
|---|---|---|
| `use (d2r_core\|crate)::language::Language…;` to `d2r_game_data::language::…` | 202, in 5 forms | script |
| `use (d2r_core\|crate)::game_mode::GameKind;` and the forms `GameKind::{Expansion, Warlock}`, `GameKind::{self, Expansion, Warlock}`, `GameKind::Warlock`, `GameKind::Expansion` | 182 | script |
| `use …::game_mode::GameMode;` and `{GameMode, is_classic}` | 73 | untouched |
| `use …::game_mode::{GameKind, GameMode};` | 37 | split in two lines: script, then read |
| `use …::game_mode::{GameKind, GameMode, is_classic};` | 2 (`item_move/buffer.rs`, `item_move/move_service.rs`) | by hand |
| `ItemStat` alone on its line | 8 | script |
| `ItemStat` inside a group (`use d2r_save::item::{Item, ItemStat, Mode};`) | 34, plus 3 groups on several lines | by hand |
| Group of the imports in `d2r-core` | every edited file | by eye: the line leaves the `crate::` group and joins the group of the external crates. `cargo fmt` sorts inside a group, it does not move a line to another group |
| Order of the imports elsewhere | every edited file | `cargo fmt` |
| Comment `d2r_core::game_mode` at the top of `d2r-core/tests/game_mode_reference_saves.rs` | 1 | stays: it speaks of `GameMode` |
| Comments of `installer/windows/D2RSaveManager.iss`: "`GameKind::key` of d2r-core", "`Language::ALL` of d2r-core" | 2 | by hand |
| `doc/development/testing.md`: the table that cites `d2r-core` `language.rs` and its test | 1 row | by hand |

Not searched: names written in prose in the other documents of `doc/`. The documents increment greps them.

## The raw texts closed

### What is taken from the raw texts today

| Who | What |
|---|---|
| `d2r-save`, `codec_tables.rs` | the five codec files of the versions 97, 99 and 105. Columns `Save Bits`, `Save Add`, `Save Param Bits`, `CSvBits` of `itemstatcost.txt`; `code`, `type`, `stackable`, `quest`, `questdiffcheck` of the three item files; the tree of `itemtypes.txt` |
| `d2r-core`, `codec_tables.rs` | the five files of version 105 of each kind of game. It moves into the crate: no cut |
| `d2r-core`, `placement/equipment.rs`, production | `SOURCES_105.itemtypes`: columns `BodyLoc1`, `BodyLoc2`, `Class`, and the families `weap`, `h2h`, `grim`, `bowq`, `bow`, `xboq`, `xbow` and those of `MERCENARY_FAMILIES` |
| tests of `describe/rolls.rs` | `SOURCES_105.itemtypes`, `SOURCES_105_EXPANSION.itemtypes`, and 4 files of `excel/` |
| tests of `statistics/auras.rs`, `statistics/lasting_damage.rs` | 4 and 2 files of `excel/` |
| tests of `collection_catalogue/tests.rs`, `placement/occupancy.rs`, `d2r-save/src/item.rs` | no raw file: they build a `CodecSources` from text written in the test |

### The reader tables of `d2r-save` move down

The file `d2r-save/src/codec_tables.rs` moves to `d2r-game-data/src/save_codec.rs`, by `git mv`, in B1. The sources are then carved out of it into `codec_sources.rs`: `CodecSources`, the macro `sources!`, the `SOURCES_*` constants, `STAT_COUNT`, `stat_id`, `ItemTypes`.

```rust
// d2r_game_data::save_codec
pub struct StatDefinition { /* unchanged, 4 public fields */ }
pub struct ItemBase { /* unchanged, 10 public fields */ }
pub struct CodecTables { /* unchanged, private fields */ }

impl CodecTables {
    pub fn for_version(version: u32) -> &'static CodecTables;        // unchanged
    pub fn parse(sources: &CodecSources<'_>) -> CodecTables;         // was pub(crate)
    pub fn stat(&self, id: u32) -> Option<&StatDefinition>;          // was Result<_, ReadError>
    pub fn item(&self, code: &str) -> Option<&ItemBase>;             // was Result<_, ReadError>
}
```

- The names stay. The module tells them apart from `codec_tables::CodecTables` and `codec_tables::ItemBase`, as the crate does today.
- `parse` becomes public because the tests of `d2r-save/src/item.rs` build tables from their own text (`test_tables`, and one more call).
- `ReadError` stays in `d2r-save`. It does not change.

`d2r-save` keeps a small `codec_tables.rs`, which turns an absent row into the error of the reader:

```rust
pub(crate) fn stat_of(tables: &CodecTables, id: u32) -> Result<&StatDefinition, ReadError>;
pub(crate) fn base_of<'a>(tables: &'a CodecTables, code: &str) -> Result<&'a ItemBase, ReadError>;
```

- `stat_of` answers `ReadError::UnknownStat { id }`, `base_of` answers `ReadError::UnknownItem { code }`: the same errors as today.
- They are not named `stat` and `item`: the call sites already have local variables with these names.
- Call sites to change: 10 in `item.rs`, 1 in `character.rs`. `tables.stat(X)?` becomes `stat_of(tables, X)?`, and `tables.item(&item.code)?` becomes `base_of(tables, &item.code)?`.
- `read_item` and `read_item_list` keep their signature. Their parameter is now the type of `d2r-game-data`. `d2r-save/tests/reference_saves.rs` changes one import.

Tests of the file (14):

- `refuses_an_unknown_stat` and `refuses_an_unknown_item` stay in `d2r-save`, on `stat_of` and `base_of`.
- The 12 others move with the file. Their expected values change shape only: `Ok(&x)` becomes `Some(&x)`, `is_err()` becomes `is_none()`, `is_ok()` becomes `is_some()`. 26 lines, to read one by one.
- The 4 tests of `stat_id` and `ItemTypes` go to `codec_sources.rs`.

Consequence for the mutations: the reader tables lose the tests of `d2r-save` as killers (`item.rs`, `reference_saves`, `golden_parse`). They keep their 12 tests. The mutation run of `d2r-game-data` covers `save_codec.rs`.

### `EquipmentTypes` reads the tables, not the text

`CodecTables` of the description gets two accessors:

```rust
// d2r_game_data::codec_tables
pub struct ItemTypeRow {
    pub body_locations: [String; 2],   // BodyLoc1, BodyLoc2
    pub class: String,                 // Class, empty for every class
}

impl CodecTables {
    pub fn item_type(&self, type_code: &str) -> Option<&ItemTypeRow>;
    pub fn type_family<'a>(&'a self, root: &'a str) -> HashSet<&'a str>;   // ItemTypes::descendants
}
```

In `placement/equipment.rs`:

- `TYPES` becomes `LazyLock::new(|| EquipmentTypes::of(CodecTables::game(GameKind::Warlock)))`;
- `EquipmentTypes::parse(itemtypes: &str)` becomes `EquipmentTypes::of(tables: &CodecTables)`;
- the private `TypeRow` goes away;
- the imports of `ItemTypes`, `SOURCES_105` and `TxtTable` go away.

The behaviour stays the same, and why:

- `EquipmentTypes` reads version 105 of Reign of the Warlock for every kind of game. It still does: the kind is written in the code, `GameKind::Warlock`, never the kind of the save.
- The tables of `GameKind::Warlock` are built from `SOURCES_105`, the text that `EquipmentTypes::parse` reads today (`GAME_TABLES` of `codec_tables.rs`).
- The rows must be gathered by the same rule as today: one entry per `Code`, in the order of the file, a later row of the same code replacing the earlier one, no row filtered out.
- `type_family` calls `ItemTypes::descendants`, the function used today.
- No test calls `EquipmentTypes::parse`. The tests of `equipment.rs` stay as they are, and their green is the proof.
- One side effect, with no value changed: a session that only reads Expansion saves parses the Warlock tables once, at the first equipment check.

Two unit tests are added in `d2r-game-data`, for `item_type` and `type_family`.

### What is closed, and what stays open

| Item | After B3 |
|---|---|
| `SOURCES_97`, `SOURCES_99`, `SOURCES_105`, `SOURCES_105_EXPANSION` | `pub(crate)` |
| `stat_id`, `STAT_COUNT`, `ItemTypes` | `pub(crate)`: nobody outside uses them once `equipment.rs` is changed |
| `PerKind`, `excel!` | `pub(crate)`, as today |
| `CodecSources` | public: a struct of five texts given by the caller. Tests of three crates fill it with text of their own |
| `TxtTable`, `trim` | public: a parser of any text. `describe/text_format.rs` uses `trim` in production, three test modules use `TxtTable` |
| the `parse` constructors of the tables | public, for the same tests |

No public item of the crate returns the text of a game file any more. This is the complete closure that is reasonable. Two things stay possible, and are accepted:

- a test of another crate embeds a file by its path. Criterion 2 of TASK-259 allows it;
- Rust cannot forbid `include_str!` by path. A guard test could scan `crates/*/src` for `d2r-game-data/donnees` outside the test modules. It is not planned.

### Tests that embed raw files

| Test file | Today | After |
|---|---|---|
| `describe/rolls.rs` | `SOURCES_105.itemtypes`, `SOURCES_105_EXPANSION.itemtypes` | `include_str!("../../../d2r-game-data/donnees/codec/105/itemtypes.txt")` and `…/105-expansion/itemtypes.txt` |
| `describe/rolls.rs` | 4 `include_str!` of `../../donnees/excel/…` | `../../../d2r-game-data/donnees/excel/…` |
| `statistics/auras.rs`, `statistics/lasting_damage.rs` | 4 and 2 `include_str!` of `../../donnees/excel/…` | the same change. The path stays valid when the files move to the engine: same depth |
| `properties/ranges.rs`, `experience.rs`, `game_tables_per_kind.rs`, `codec_tables_per_kind.rs` | paths under `../donnees/` | unchanged: they move with their module, at the same depth |
| `collection_catalogue/tests.rs`, `placement/occupancy.rs` | `d2r_save::codec_tables::CodecSources` | `d2r_game_data::codec_sources::CodecSources` |

## 3. The entry of the engine

**What exists.** About 25 public functions, all of the shape `(GameKind, &Character, WeaponSet, &AuraChoice, Language)`. `d2r-app` calls them in `wearers()` of `scan/character_scan.rs`.

**A `Character` is already a value without a file.** It has `Default`, it is cloned, and `two_weapons::with_hands_exchanged` already returns a simulated one. The engine reads only 18 of its fields (`items`, `merc_items`, `class_id`, `level`, the base attributes, `skills`, the mercenary type and experience…). So no new wearer type is needed.

**Stage 1, with the move:** no new type. The entry is the present functions, under `d2r_calculation_engine::statistics::…`. The calls of `d2r-app` change only their crate name (85 lines, 16 files).

**Stage 2, one entry (new code, TDD, phase D):**

```rust
// d2r-calculation-engine/src/sheet.rs
pub struct Wearer<'a> { pub kind: GameKind, pub character: &'a Character }

pub struct Choice {
    pub auras: Option<Vec<(AuraOrigin, i32)>>,   // None: every aura
    pub buttons: [AskedButtons; 2],
    pub mercenary_skill: Option<i32>,
    pub timed_skills: BTreeSet<TimedSkillId>,
    pub mercenary_timed_skills: BTreeSet<TimedSkillId>,
    pub exchanged_hands: [bool; 2],
}

pub fn sheet(wearer: Wearer<'_>, choice: &Choice, language: Language) -> Sheet;
```

- `Choice` mirrors `SheetChoice` of `d2r-app` (`scan/sheet_choice.rs`), minus the text format of the aura keys, which is API format and stays in `d2r-app`.
- `Sheet` holds, per weapon set, the results of the functions that `wearers()` calls today: `character_statistics`, `character_breakdown`, `character_defense`, `character_attack_rating`, `character_damage`, `character_advanced_lines`, `character_passive_chances`, `character_passive_lines`, `character_with_skills`, `character_two_weapons`, `available_timed_skills`, `character_unusable`, the mercenary ones, and `available_auras`. Each field takes the present return type of its function. These types are not listed one by one here.
- `wearers()` then keeps only the naming of sources and the DTOs.
- Two rules must come down from `d2r-app` for this: the default choice of auras in `auras_dto::aura_choice`, and the chosen buttons and own aura in `skill_buttons_dto::HeldSkills`. Both mix a rule with API output. This is a real refactor, pinned by the API golden files.

**How the future tasks would call it.** TASK-249 and TASK-199: clone the `Character`, change `items`, call `sheet` twice, compare.

**Missing for them, NOT to build now:**

- a function that puts an item on a slot of a `Character` (replaced item, two-handed weapon and shield);
- the comparison of two sheets;
- a record and a name for an item that comes from another save (`described_items` needs the bytes of the owner's save for `item_hash`);
- reference cards of the Collection: they are built from the tables, there is no `Item`;
- the try-on for the mercenary.

**TASK-250:** it needs `Runewords`, the bases and sockets of `CodecTables`, `rune_upgrades` and the scan. Not the engine.

## 4. The doubtful modules, settled

| Module | Verdict | Deciding fact |
|---|---|---|
| `placement/attributes` | stays whole in `d2r-core` | `describe` uses `given_stats`; `equipment.rs` (item move) uses `character_attributes`; and it uses `equipment::required_class_id`. `character_attributes` runs the whole machine (`counted`, `resolve`, the totals). The functions only the engine uses sit on the same private helpers, so a split saves nothing |
| `skill_formulas` | tables | no link to any module. `skill_effects` needs it in production (`StatFormula::value`, `DamageByLevel` is a field of `SkillEffects`) |
| `skill_effects`, `skill_screen`, `skill_use`, `skill_description`, `skill_buttons` | tables | `SkillsAndClasses` stores them per skill; they read columns of `skills.txt` |
| `missiles` | tables | reads `missiles.txt`; methods on `Missile`; only the engine uses it |
| `mercenaries` | tables, minus `identity` (cut 4) | |
| `translations` | `d2r-core` | not game data |

After this, the link "`skills_and_classes` uses the engine" of TASK-258 disappears by itself. One backward link is left: `Elements`.

## 5. Open points of the two tasks

| Point | Advice | Reason |
|---|---|---|
| 259-1 name | `d2r-game-data` | says what it holds |
| 259-2 `game_mode`, `language` | `Language` and `GameKind` move, `GameMode` stays. No re-export at the end | one address for each type, at the price of about 300 import lines, changed by script |
| 259-3 hand-kept lists | stay in `d2r-core` | not from the game; their reader uses `describe` and `search` |
| 259-4 one delivery or two | one plan, two merges into `main` (stop points 1 and 2) | each is coherent alone |
| 258-1 name | `d2r-calculation-engine` | |
| 258-2 direction | engine depends on core, save, tables | confirmed by the code |
| 258-3 `placement/attributes` | stays in `d2r-core` | point 4 |
| 258-4 skill modules, missiles | tables | point 4 |
| new: criterion 4 of TASK-258 | drop "and TASK-250" | TASK-250 does not compute a sheet |
| new: `rune_upgrades` | stays in `d2r-core` | no game file behind it |

## 6. Tests and gates

**Where the tests go.**

- Unit tests follow their file. Exceptions: cuts 2, 3, 4, 7, 8, and the tests of `ItemTypes` and `stat_id` (they follow the split of `d2r-save/src/codec_tables.rs`).
- Integration tests to `d2r-game-data/tests/`: `d2r-save/tests/codec_tables_per_kind.rs`, `d2r-core/tests/game_tables_per_kind.rs`, `d2r-core/tests/codec_tables_stack.rs`.
- Integration tests to `d2r-calculation-engine/tests/` (9 files, 103 tests): `auras_on_the_sheet`, `button_choice_reference_saves`, `details_add_up`, `passive_chances_reference_saves`, `passive_lines_reference_saves`, `selected_skill_reference_saves`, `skill_levels_reference_saves`, `spell_damage_reference_saves`, `timed_skills_on_the_sheet`.
- The other tests of `d2r-core/tests` stay. So does `mercenary_level_reference_saves` (it reads saves).

**Golden files.** Read by `d2r-save` (`golden_parse`), `d2r-core` (`golden_describe`, `golden_describe_stats`, `golden_reference`) and the API tests of `d2r-app` and `d2r-server`. None is read by the two new crates. The values of the engine are pinned by the API golden files.

**Fakes and helpers.** None moves. `d2r-app::testing` is untouched.

**The gates.**

| Item | Change |
|---|---|
| `xtask` code | none. The tags gate scans `crates/*`. Tests, coverage and mutants run with `--workspace`. The layers gate reads `d2r-app` only |
| `backend/.cargo/mutants.toml` | one `examine_globs` line per new crate. Without it, the crate is never mutated and nothing says so |
| `deny.toml`, `about.toml`, installer notice | none expected: workspace crates are ignored as private, and no new external crate comes in |
| `ci.yml`, `release.yml`, `release.sh` | none. No crate is named; `release.sh` refreshes `Cargo.lock` with `cargo update --workspace` |
| `tools/game-data/compare.py` | constants `CORE` and `CODEC` |
| `tools/test_game_data.py` | 3 paths |
| `installer/windows/build.sh` | `GAME_LICENSES` and its comment |
| `quality/coverage-ledger.txt`, `mutants-survivors.txt` | no line names a moved file (checked) |
| `tools/groma-accepted.txt` | 7 lines name moved paths. Changing a line needs the approval of the user |
| Documents | `architecture.md` (tree, diagram, crate table, module sections), `rules-implementation.md` (196 mentions of the two crates), `testing.md`, `development.md`, `CLAUDE.md`, `.claude/agents/rust-developer.md`, `game-data-update.md` (90 mentions) and 8 other procedures, `game-data-extraction.md`, `calculation-engine.md` (its link to the modules). `openapi.yaml` names no crate: untouched |

**The coverage trap.** The coverage tool counts two copies of a crate apart: the one built for its unit tests, and the one that `tests/` uses. A branch half covered by each copy counts as missed. When a test leaves for `tests/`, a unit test must still run both sides of each branch.

**The mutation problem.** `cargo mutants --help` says of `--test-workspace`: "If false, only the tests in the mutated package are run", and nothing in the configuration sets it. Consequences:

- tables code loses the tests of `describe`, `statistics` and `golden_describe` as killers;
- `placement/attributes.rs` and `describe/stat.rs` lose the tests of `statistics`;
- the mutation check "on the changed lines" of each increment sees nothing, because a moved file has almost no changed line.

Options: (a) after each move, run the mutants of the new or changed crate, then add unit tests where a mutant survives (advised; tests are only added); (b) set `test_workspace = true`: every mutant then runs all the tests, much slower; (c) a ledger line per survivor: not advised. The number of survivors is unknown.

## 7. Is the gain worth it?

**Tables: yes.** One data folder, and one direction. Today `d2r-core` reaches into `d2r-save` for `TxtTable` and the raw sources, which is odd. The cost is moderate: 8 cuts, 17 items made public, one mutation check.

**Engine: doubtful as a crate.**

- The border is already mostly kept: 6 private sub-modules, internals in `pub(super)`, one backward link, removed by cut 1.
- The crate makes `d2r-core` wider: about 33 internal items become public.
- `attributes` and `describe` lose test killers.
- The real gain would be the build and test cycle. It is not measured.
- The entry (phase D) does not need a crate.

**A simpler way for most of the gain:** cut 1, then a layers file for `d2r-core`. The gate exists for `d2r-app` (`xtask/src/layers.rs`), but its source folder is fixed in the code (`APP_SOURCES`), and it only sees top-level modules. `describe` and `placement` cite each other, so two ledger lines would be needed.

The increments up to the stop point 1 are done. The next ones wait for a request of the user. The measures of the increment 0 are used as a before / after.

## Increments

Each increment has its own worktree and two commits: the `git mv` alone, then the edits. The first commit alone does not compile, so the green is per increment. One agent per increment.

### The list

| # | Content | Prepares | Parallel | Check |
|---|---|---|---|---|
| **0** | Baseline, no code: test counts per type, sorted test names, blob hashes of both `donnees/`, build and test times | the before / after of every later check | — | figures in the task notes |
| **A1** | `Elements` to a new `d2r-core/src/elements.rs`. `mercenaries.rs` imports it there. `statistics.rs` keeps a temporary `pub use` | removes the only link from the tables to the engine | yes | `verify --without-mutants` |
| **A2** | `Category::label` becomes `scan_labels::category_label(category, language)`. 7 call sites, 1 test moved | `codec_tables` no longer needs `translations` | yes | same |
| **A3** | `CodecTables::knows` becomes `known_items::knows(tables, item)`. 3 call sites, 1 test moved | `codec_tables` no longer needs `Item`. One test added: the tables say by themselves that `cs2` is only in Reign of the Warlock | after A2 (same file) | same |
| **A4** | `Mercenaries::identity`, `MercenaryIdentity` and `kind_name` to a new `mercenary_identity` module. 2 call sites, 6 tests and their helpers moved | `mercenaries` no longer needs `Character` nor `translations` | after A1 (same file) | same |
| **A5** | `GameKind`, its methods and its tests to a new `game_kind.rs`. `game_mode.rs` keeps `GameMode`, `is_classic` and a temporary `pub use` | `GameKind` can move alone | yes | same |
| **A6** | Tests of `properties`: 8 tests of `effects.rs` and 1 of `properties.rs` that read described lines go to `d2r-core/tests/described_properties.rs`. The others take their tables from `CodecTables::game`, `Properties::game`, `SkillsAndClasses::game`, `UniquesAndSets::game` | `properties` can move with its tests | yes | same, plus the mutants of `properties/effects.rs` |
| **B1** | New crate `d2r-game-data`, with its line in `mutants.toml`. `git mv`: `txt_table.rs`; `codec_tables.rs` of `d2r-save` to `save_codec.rs`; `donnees/codec/`; the 2 licences; `tests/codec_tables_per_kind.rs`. New `codec_sources.rs` and `item_stat.rs`. `stat` and `item` return `Option`. `d2r-save` gets `stat_of`, `base_of`, its 2 error tests, 11 call sites, and the temporary re-exports | the bottom of the workspace exists; `d2r-save` depends on it | — | verify; blob hashes equal; `golden_parse` green without rewriting |
| **B2a** | `git mv`: `language`, `game_kind`, `per_kind`, `string_table`, `codec_tables`, `elements`, `affixes`, `experience`, `states`, `quest_names`, `chronicle_sources`; `donnees/excel/`, `donnees/strings/`, `LICENSE-d2data.txt`; `game_tables_per_kind.rs`, `codec_tables_stack.rs`. Temporary one-line `d2r_core::language`. Imports of the files that stay (`crate::x` to `d2r_game_data::x`), of `d2r-app` and `d2r-http`. Raw paths of `rolls.rs`, `auras.rs`, `lasting_damage.rs` | the base tables are below | — | verify; test counts equal |
| **B2b** | `git mv`: `skill_formulas`, `skill_effects`, `skill_buttons`, `skill_description`, `skill_screen`, `skill_use`, `skills_and_classes`, `missiles`. Visibility of the items the other crates use | the skills are below | — | same |
| **B2c** | `git mv`: `properties` (4 files), `gems`, `runewords`, `uniques_and_sets`, `mercenaries`. Visibility | every table is below | — | same |
| **B3** | Raw texts closed: `item_type` and `type_family` with their tests; `EquipmentTypes::of`; the `SOURCES_*`, `stat_id`, `STAT_COUNT`, `ItemTypes` become `pub(crate)`; test paths of `rolls.rs`; `CodecSources` imports of 2 test files; the temporary re-exports of `d2r-save` for `txt_table` and the codec names are removed | no raw text is public | — | verify; the tests of `equipment.rs` unchanged and green |
| **O1** | Single address in `d2r-core` | | with O2, O3 | verify |
| **O2** | Single address in `d2r-app` | | with O1, O3 | verify |
| **O3** | Single address in `d2r-http`, `d2r-infra`, `d2r-server`, `d2r-replay`, `d2r-save` | | with O1, O2 | verify |
| **O4** | The four re-exports left are removed: `d2r_core::language`, `GameKind` in `game_mode.rs`, `ItemStat` in `d2r_save::item`, `Elements` in `statistics.rs` | one address each | after O1 to O3 | verify: its green proves that no old address is used |
| **B4** | Tools and documents: `tools/game-data/compare.py`, `tools/test_game_data.py`, `installer/windows/build.sh`, the 2 comments of the `.iss`, the comment of `.gitattributes`, `CLAUDE.md`, `.claude/agents/rust-developer.md`, `architecture.md`, `rules-implementation.md`, `testing.md`, `development.md`, the procedures, `tools/groma-accepted.txt` once approved, groma | the documents match the code | with B5 | `python3 tools/doc_links.py`; the tests of `tools/` |
| **B5** | Mutants of `d2r-game-data`, `save_codec.rs` included. Tests added for each survivor | the gate holds on the new crate | per module | the exact ledger unchanged |
| | **Stop point 1.** TASK-259 done. Merge possible | | | |
| **C1** | In place: about 33 items of `d2r-core` become `pub` (in `placement/attributes.rs`, `describe/stat.rs`, `describe/stats.rs`) | the engine can leave | — | verify |
| **C2** | New crate `d2r-calculation-engine`, with its line in `mutants.toml`. `git mv`: `statistics.rs`, `statistics/`, the 9 integration test files. `lib.rs`: `pub mod statistics;`. 48 import lines (`crate::placement`, `crate::describe` to `d2r_core::…`). The `crate::statistics::` lines stay. 85 lines in 16 files of `d2r-app` and `d2r-http` | the engine is a crate | — | verify; test counts equal |
| **C3** | Mutants of `placement/attributes.rs`, `describe/stat.rs`, `describe/stats.rs`, which lose the tests of the engine. Tests added | the gate holds on `d2r-core` | with C4 | the exact ledger unchanged |
| **C4** | Documents and groma for the engine: `architecture.md`, `rules-implementation.md`, `calculation-engine.md`, `testing.md`, `CLAUDE.md` | | with C3 | `python3 tools/doc_links.py` |
| | **Stop point 2.** TASK-258 done except its entry | | | |
| **D1** | The entry `sheet` of the engine, by TDD. `wearers()` of `d2r-app` goes through it. The rules of `aura_choice` and of `HeldSkills` come down; their API format stays | TASK-249 and TASK-199 | — | API golden files unchanged |

### Order and parallel work

- A1, A2, A5 and A6 can run together. A3 follows A2, and A4 follows A1.
- B1 to B3 are one after the other: each edits the two `lib.rs` and the same import lines.
- O1, O2 and O3 run together, after B3. They are not started earlier: B2b and B2c edit lines next to theirs in the same files.
- B4 and B5 run together, and B5 can be split by module.
- C1 and C2 follow each other. C3 and C4 run together.

### The check that nothing changed, at every increment

- The runner's green on `cargo xtask verify --without-mutants`.
- `git status --porcelain backend/testdata doc/technical/openapi.yaml` empty after the tests. `D2R_GOLDEN_UPDATE` is never set.
- `cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml`.
- The number of tests of each type equal to the baseline, plus the tests added: 1 in A3, 1 in B2c, 2 in B3, 10 in B5, those of C3, those of D1.
- The sorted names of the tests equal, apart from the crate prefix.
- The blob hashes of the data files equal.

### Not checked in this list

- Nothing was compiled. The visibility lists and the import counts come from grep.
- Which of the 29 assertion lines of the reader tests belong to each test.
- That `tray/fakes.rs` of `d2r-server` is compiled for the tests only.
- The number of mutants that survive after B1 to B3 and after C2.

## What was not checked

- Nothing was compiled. No test, no coverage and no mutation was run. The visibility lists come from grep, not from the compiler.
- The default of `--test-workspace` is read from the help text of cargo-mutants 27.1.0, not from a run.
- The return types of the 25 engine functions, for the fields of `Sheet`.
- Which tests of `d2r-save/src/codec_tables.rs` name only `ItemTypes` or `stat_id` (the rule for the split is given, not the list).
- Whether the test moved by cut 3 also asserts something that must stay with the tables.
- That `cargo about` and `cargo deny` give the same output with the new crates.
- The content of the 9 procedures, line by line. Only the mentions were counted.
- Build and test times. None was measured.
- `cargo.exe metadata` and `cargo.exe tree` were not run. The dependency facts come from the `Cargo.toml` files.

## Main files

- `backend/crates/d2r-game-data/src/codec_tables.rs`
- `backend/crates/d2r-save/src/codec_tables.rs`
- `backend/crates/d2r-core/src/placement/attributes.rs`
- `backend/crates/d2r-game-data/src/mercenaries.rs`
- `backend/crates/d2r-app/src/scan/character_scan.rs`
- `backend/.cargo/mutants.toml`
- `backend/crates/d2r-game-data/src/properties/effects.rs`
