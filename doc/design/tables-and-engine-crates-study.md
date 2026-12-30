# Study of the crates of the tables and of the engine

[← Index](../../llm.md)

This document is a proposal. It says how to take two crates out of the backend: `d2r-game-data`, the tables of the game (Backlog task TASK-259), and `d2r-calculation-engine`, the calculation of the character sheet (Backlog task TASK-258). It treats both as one path, from the present code to the final state. Nothing of it is built. The decisions and the progress are in the two tasks.

The facts were read in the code at the commit `9461847e4`. A module that changed since must be read again. The section [What was not checked](#what-was-not-checked) lists the rest.

## Summary

1. **Order: confirmed, with one change.** Tables first, engine second. But the links are cut first, in place, inside today's crates. Both moves then become almost pure file moves.
2. **Why not engine first.** Only one link blocks it (`statistics::Elements` in `mercenaries.rs`). But the 158 import lines of the engine that name table modules would be rewritten twice.
3. **`d2r-game-data`**: 26 files of `d2r-core` (about 11,200 lines, about 300 tests), `txt_table` and the raw sources of `d2r-save`, and all 3.9 MB of game files. Eight changes are needed first (see 1.3): the five links that the task lists, the split of `game_mode`, and two groups of tests. Four more points were found.
4. **`d2r-calculation-engine`**: the 24 files of `statistics` (23,765 lines, 481 tests) and 9 integration test files. `placement/attributes` stays whole in `d2r-core`.
5. **Main risk, not in the tasks: the mutation gate.** cargo-mutants runs only the tests of the crate it mutates. A mutant killed today by a test of another module may survive after a move. Coverage will not show it. Not measured.
6. **Frank view.** The tables crate is worth doing. The engine crate has a weaker gain: `statistics` is already a closed module tree, and about 33 internal items of `d2r-core` must become public for it. Measure the build times first (increment 0), then decide.
7. **TASK-250 (runeword workshop) does not need the engine.** Its criteria name no statistic. It needs the tables and the scan.
8. **To decide:** (a) keep `d2r_core::language` and `d2r_core::game_mode::GameKind` as re-exports (advised, it differs from the task); (b) the mutation policy; (c) whether the raw codec texts stay reachable for now; (d) engine crate or a lighter gate, after the measures; (e) the 7 lines of `tools/groma-accepted.txt` that name moved paths; (f) the wording of criterion 4 of TASK-258.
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
d2r-http                  -> d2r-app, d2r-core, d2r-calculation-engine; d2r-game-data for its tests only
d2r-infra, d2r-server, d2r-replay: unchanged if the re-exports of point 5 are kept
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
| `language` | tables | used by `string_table`. Whole file. `d2r-core` keeps a re-export (point 5) |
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
| `codec_tables` | **split** | Down: `CodecSources`, the macro `sources!`, `SOURCES_105`, `SOURCES_105_EXPANSION`, new consts `SOURCES_97` and `SOURCES_99`, `STAT_COUNT`, `stat_id`, `ItemTypes`, in a new `d2r_game_data::codec_sources`. Stays: `CodecTables`, `StatDefinition`, `ItemBase`, `parse_stats`, `parse_items` |
| `item` | stays, except the struct `ItemStat` | `ItemStat` (3 public integers) is defined in tables. `d2r_save::item` re-exports it, so no caller changes |
| all the others | stay | |

Why the reader view stays in `d2r-save`: its `stat` and `item` return `ReadError`, a type of `d2r-save`. Below `d2r-save` they cannot. Moving it would change 11 call sites in `item.rs` and `character.rs` and the tests on the errors, in the most sensitive code. This also avoids a name clash: both crates have a `CodecTables` and an `ItemBase`. `d2r-app` only uses those of `d2r-core` (24 imports checked).

### 1.3 The cuts, exact

| # | Cut | New form | Callers to change |
|---|---|---|---|
| 1 | `Elements<T>` out of `statistics.rs` (struct, `map`, `zip`) | new `elements.rs`. `statistics.rs` keeps `pub use …::Elements;` | `mercenaries.rs` (2 import lines). Nobody else |
| 2 | `Category::label(self, language)` | `pub fn category_label(category: Category, language: Language) -> &'static str` in `scan_labels` | `describe/described_item.rs` (2), `describe/reference_base.rs` (1), `d2r-app` `collection/collection_view.rs` (2) and `scan/item_search.rs` (1), `d2r-http` `router/tests.rs` (1). Test `labels_of_the_categories_in_french_and_in_english` moves with it |
| 3 | `CodecTables::knows(&self, &Item)` | `pub fn knows(tables: &CodecTables, item: &Item) -> bool`, new module `known_items` of `d2r-core` | `d2r-app` `scan.rs`, `placement/limited_charms.rs`, `placement/attributes.rs` (fn `known`). Test `a_base_of_reign_of_the_warlock_only_is_unknown_to_the_expansion` moves |
| 4 | `Mercenaries::identity(&self, &Character, …)`, `MercenaryIdentity`, `kind_name` | new module `mercenary_identity` of `d2r-core`: `pub fn identity(mercenaries: &Mercenaries, character: &Character, strings: &StringTable, skills: &SkillsAndClasses, language: Language) -> Option<MercenaryIdentity>` | `d2r-app` `scan/character_scan.rs` (1 call, plus the imports of `MercenaryIdentity`), `d2r-core/tests/mercenary_level_reference_saves.rs`. The 6 identity tests and their helpers (`identities`, `identity_strings`, `identity_skills`, `hiring`) move. It only needs what is already public: `mercenary`, `level`, `level_experience`, `name_key`, the fields of `MercenaryDef` |
| 5 | `ItemStat` | defined in `d2r_game_data::item_stat`, re-exported by `d2r_save::item` | none |
| 6 | `GameKind` | `d2r_game_data::game_kind`. `d2r_core::game_mode` keeps `pub use` | none outside. The moved files change `crate::game_mode::GameKind` to `crate::game_kind::GameKind` |
| 7 | Tests of `properties/effects.rs` | 6 of its tests read described lines (`describe_stats`): they move to `d2r-core`. The other tests stay and take their tables from `CodecTables::game`, `Properties::game`, `SkillsAndClasses::game`, `UniquesAndSets::game` in place of `ItemDescriber::game(kind).codec` (the same static objects) | test code only |
| 8 | One test of `properties.rs` calls `ItemDescriber::summed_stat_text` | that test moves to `d2r-core` | test code only |

**Links the task does not list:**

- `ReadError` in the reader view (settled in 1.2).
- `placement/equipment.rs` parses `SOURCES_105.itemtypes` itself in production (`EquipmentTypes::parse`: columns `BodyLoc1`, `BodyLoc2`, `Class`). It always reads the 105 tables, whatever the kind of game. A rewrite on `CodecTables::game(kind)` would change behaviour for the Expansion. So the first pass keeps `SOURCES_105` public.
- The tests of `properties` above.
- Tests that embed raw files and do not move: `describe/rolls.rs` (4 files, plus `SOURCES_105.itemtypes`), `statistics/auras.rs` (4), `statistics/lasting_damage.rs` (2). Their paths become `../../../d2r-game-data/donnees/…`. Criterion 2 of TASK-259 allows this in tests.

**Cycles checked:** `d2r-game-data` needs nothing from `d2r-save` or `d2r-core` once cuts 1 to 8 are done. Every upward `use` of the 26 files was listed, production and tests: only those of the table above remain. No test helper is shared across the future borders. The only `::tests::` imports are inside `statistics`.

## 2. Public surface, raw files, licences

**What other crates use today.** `d2r-app` names table modules in 27 files (48 lines): mostly `codec_tables` (`Category`, `CodecTables`, `ItemBase`, `Tier`), `skills_and_classes`, `string_table`, `mercenaries`. `d2r-http` names `codec_tables::Category` in 2 test files only.

**Becomes public only because of the move** (each checked by grep on its real uses):

| Crate | Items |
|---|---|
| tables (16) | `chronicle_sources::source_entry`, `StatDef::acts_by_itself`, `mercenaries::SKILLS`, `properties::{PER_LEVEL, CHANCE_TO_CAST, STAT_FUNCTIONS}`, `Properties::functions`, `DamageByLevel::{at, in_256ths}`, `skill_formulas::{Named, evaluate_with_params, evaluate_with_percent}`, `SkillUse::accepts_bare_hands`, `skills_and_classes::CLASS_CODES`, `uniques_and_sets::OwnBonusCondition`, `UniquesAndSets::own_bonus_condition`, plus `SOURCES_97` / `SOURCES_99` |
| core, for the engine (about 33) | in `placement/attributes.rs`: 18 functions (`character_detailed_totals`, `character_counted_items`, `mercenary_level`, the `*_hit_totals`, `*_sheet_totals`, `*_source_stats`, `mercenary_skill_bonuses`…), `ItemSource`, `SourceTotals`, `DetailedTotals` and their fields, `EIGHTHS`, 6 methods of `StatTotals`. In `describe`: `stat::shown_fraction`, `ItemDescriber::shown_sign`, `stats::mean_length` |
| engine | nothing. Its internals are already `pub(super)` or in private modules |

**Kept private:** `PerKind`, `excel!`, `properties::columns`, the `read` functions of the skill modules, `skill_effects::{damage, by_level, formula, texts_with_formulas}`.

**Privacy of the raw files.** Today the 5 codec texts of version 105 are already public (`SOURCES_105`). The `excel/` and `strings/` texts are private. The first pass keeps exactly this level. Closing the codec texts is a separate, optional step (B5): it needs the reader view below `d2r-save` and a table reader for `EquipmentTypes`.

**Embedded files.**

- All of `d2r-save/donnees/codec/` and `d2r-core/donnees/excel/` and `strings/` go to `d2r-game-data/donnees/`, same sub-folders.
- The moved sources stay at the same depth (`crates/<crate>/src/x.rs`). So every `include_str!("../donnees/…")` of a moved file, and every `../../../testdata/…` path, stays valid without an edit.
- `d2r-core/donnees/collection/` (2 lists kept by hand) stays, with `collection_catalogue`.
- `translations/en.json` and `fr.json` stay in `d2r-core`.

**Line endings.** `backend/.gitattributes` already says `crates/*/donnees/** -text`. It covers the new folder. Only its comment changes.

**Licences.** `LICENSE-D2ItemToolkit.txt` and `LICENSE-d2s-rs.txt` are identical in both folders (`cmp` done). One copy of each, plus `LICENSE-d2data.txt`, goes to `d2r-game-data/donnees/`.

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
| 259-2 `game_mode`, `language` | move `Language` and `GameKind`, **keep the re-exports** in `d2r-core`; `GameMode` stays | without them: 144 + 92 import lines in `d2r-app`, 41 in `d2r-http`, 23 in `d2r-infra`, 5 in `d2r-server` and `d2r-replay`, about 130 files of `d2r-core`; and three crates would depend on the tables only to name a language. With them: zero of these edits |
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

**The mutation problem.** `cargo mutants --help` says of `--test-workspace`: "If false, only the tests in the mutated package are run", and nothing in the configuration sets it. Consequences:

- tables code loses the tests of `describe`, `statistics` and `golden_describe` as killers;
- `placement/attributes.rs` and `describe/stat.rs` lose the tests of `statistics`;
- the mutation check "on the changed lines" of each increment sees nothing, because a moved file has almost no changed line.

Options: (a) after each move, run the mutants of the new or changed crate, then add unit tests where a mutant survives (advised; tests are only added); (b) set `test_workspace = true`: every mutant then runs all the tests, much slower; (c) a ledger line per survivor: not advised. The number of survivors is unknown.

## 7. Is the gain worth it?

**Tables: yes.** One data folder, and one direction. Today `d2r-core` reaches into `d2r-save` for `TxtTable` and the raw sources, which is odd. The cost is moderate: 8 cuts, 16 items made public, one mutation check.

**Engine: doubtful as a crate.**

- The border is already mostly kept: 6 private sub-modules, internals in `pub(super)`, one backward link, removed by cut 1.
- The crate makes `d2r-core` wider: about 33 internal items become public.
- `attributes` and `describe` lose test killers.
- The real gain would be the build and test cycle. It is not measured.
- The entry (phase D) does not need a crate.

**A simpler way for most of the gain:** cut 1, then a layers file for `d2r-core`. The gate exists for `d2r-app` (`xtask/src/layers.rs`), but its source folder is fixed in the code (`APP_SOURCES`), and it only sees top-level modules. `describe` and `placement` cite each other, so two ledger lines would be needed.

Advice: do phases 0, A and B. Decide the engine crate on the measures of phase 0.

## 8. Plan in increments

Each increment: its own worktree, two commits (`git mv` alone, then the edits). The first commit alone does not compile, so the green is per increment. One agent each.

| # | Content | Parallel | Check |
|---|---|---|---|
| **0** | Baseline, no code: `cargo xtask test-types`; sorted list of test names (`cargo test --workspace -- --list`); blob hashes of both `donnees/` (`git ls-tree -r`); build time clean, after a touch of a table module, after a touch of `statistics`; time of `cargo test -p d2r-core` | — | figures in the task notes |
| **A1** | Cut 1: `elements.rs` | yes | `verify --without-mutants` |
| **A2** | Cut 2: `category_label` | yes | same |
| **A3** | Cut 3: `known_items::knows` | after A2 (same file `codec_tables.rs`) | same |
| **A4** | Cut 4: `mercenary_identity` | after A1 (same file `mercenaries.rs`) | same |
| **A5** | Cut 6 in place: `game_kind.rs`, re-exported by `game_mode.rs` | yes | same |
| **A6** | Cuts 7 and 8: tests of `properties` | yes | same, plus mutants of `properties/effects.rs` (`--re`, count read with `--list` first) |
| **B1** | New crate `d2r-game-data`. `git mv` of `txt_table.rs`, `donnees/codec/`, 2 licences, `tests/codec_tables_per_kind.rs`. New `codec_sources.rs` and `item_stat.rs`. `d2r-save` depends on it and keeps temporary re-exports of `txt_table` and of the moved names of `codec_tables`. `mutants.toml` | — | verify; blob hashes equal |
| **B2a** | `git mv`: `language`, `game_kind`, `per_kind`, `string_table`, `codec_tables`, `elements`, `affixes`, `experience`, `states`, `quest_names`, `chronicle_sources`, with `excel/`, `strings/`, `LICENSE-d2data.txt`, `game_tables_per_kind.rs`, `codec_tables_stack.rs`. Edits: both `lib.rs`, the re-exports of `d2r-core`, imports (`crate::x` to `d2r_game_data::x` in the files that stay; `d2r_save::txt_table` to `crate::txt_table` in the moved ones), the raw paths of `rolls.rs`, `auras.rs`, `lasting_damage.rs`, `Cargo.toml` files, `d2r-app` and `d2r-http` imports | — | verify; test counts equal |
| **B2b** | `git mv` of the 8 skill modules and `missiles`; visibility | — | same |
| **B2c** | `git mv` of `properties` (4 files), `gems`, `runewords`, `uniques_and_sets`, `mercenaries`; visibility | — | same |
| **B3** | Remove the temporary re-exports of `d2r-save`. Tools, installer script, documents, procedures, `CLAUDE.md`, groma | — | verify; `python3 tools/doc_links.py`; the tests of `tools/` |
| **B4** | Mutants of `d2r-game-data` alone; tests added for the survivors | per module, in parallel | exact ledger unchanged |
| | **Stop point 1.** Merge possible. TASK-259 done, apart from the optional B5 | | |
| **B5** (optional) | Close the raw codec texts: reader view below, table reader for `EquipmentTypes` | — | a decision of the user first |
| **C1** | In place: the 33 items of `d2r-core` become `pub` | — | verify |
| **C2** | New crate `d2r-calculation-engine`. `git mv` of `statistics.rs`, `statistics/`, the 9 test files. `lib.rs`: `pub mod statistics;`. Edits: 48 import lines (`crate::placement`, `crate::describe` to `d2r_core::…`); the 71 `crate::statistics::` lines stay; 85 lines in 16 files of `d2r-app` and `d2r-http`; `mutants.toml` | — | verify; test counts equal |
| **C3** | Mutants of `placement/attributes.rs`, `describe/stat.rs`, `describe/stats.rs`; tests added | parallel | ledger unchanged |
| **C4** | Documents and groma for the engine | parallel with C3 | |
| | **Stop point 2.** TASK-258 done except its criterion 4 | | |
| **D1** | `sheet` entry, by TDD; `wearers()` goes through it | — | API golden files unchanged |

**The check that nothing changed, at every increment:**

- the runner's green on `cargo xtask verify --without-mutants`;
- `git status --porcelain backend/testdata doc/technical/openapi.yaml` empty after the tests, `D2R_GOLDEN_UPDATE` never set;
- `cmp doc/technical/openapi.yaml backend/testdata/openapi.yaml`;
- per-type test totals equal to the baseline, plus the tests added;
- sorted test names equal, apart from the crate prefix;
- blob hashes of the data files equal.

**Risks.**

1. Mutation survivors after each move (point 6). Unknown number.
2. `B2a` is large: about 60 files of `d2r-core` get an import edit. It is mechanical, but it is the biggest review.
3. Tests of `properties` rewritten in A6: same assertions, another holder of the tables. To review test by test.
4. Documents: about 700 mentions of the two crates in `doc/`. A wrong crate name in a procedure breaks a manual step.
5. A golden file rewritten by mistake. The status check above catches it.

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

- `backend/crates/d2r-core/src/codec_tables.rs`
- `backend/crates/d2r-save/src/codec_tables.rs`
- `backend/crates/d2r-core/src/placement/attributes.rs`
- `backend/crates/d2r-core/src/mercenaries.rs`
- `backend/crates/d2r-app/src/scan/character_scan.rs`
- `backend/.cargo/mutants.toml`
- `backend/crates/d2r-core/src/properties/effects.rs`
