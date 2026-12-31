---
id: TASK-259
title: A crate of its own for the tables of the game
status: Done
assignee: []
created_date: '2026-12-29T22:42:24Z'
updated_date: '2026-12-31T14:55:39Z'
labels:
  - backend
  - game-data
milestone: m-13
dependencies: []
type: refactor
ordinal: 267000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-29. Every file of the game and the code that reads it go into one crate (working name `d2r-tables`), at the bottom of the workspace. It answers one question: what do the files of the game say? It knows nothing of a character nor of the screen. No value and no text of the application changes.

**Why.**

- The files of the game are in two folders today: `d2r-save/donnees/` (1.3 MB) and `d2r-core/donnees/` (2.8 MB). A patch of the game then touches one crate for the files and their reading.
- The crate of the calculation engine (TASK-258) needs these tables. With them below, every dependency goes one way.
- The other crates use public functions, never the raw files.

**Target.**

| Crate | Role | Depends on |
|---|---|---|
| `d2r-tables` | the files of the game and their reading | no crate of the application |
| `d2r-save` | reading of the saves | `d2r-tables` |
| `d2r-core` | description, placement, search | both |
| `d2r-engine` (TASK-258) | numbers of the character sheet | the three |

**What is known on 2026-12-29** (links between modules read in the code, nothing compiled nor measured).

- `d2r-save` has five tables per save version (97, 99, 105, and 105 of the Expansion): `itemstatcost`, `itemtypes`, `weapons`, `armor`, `misc`. They give the width in bits of each statistic and the family of each base. A save cannot be read without them. `d2r-core` has no copy: its `codec_tables` reads those of the version 105.
- Modules of `d2r-core` that read tables, about 9,400 lines with their tests: `language`, `game_mode`, `per_kind`, `string_table`, `codec_tables`, `affixes`, `gems`, `properties`, `runewords`, `uniques_and_sets`, `skills_and_classes`, `skill_buttons`, `skill_description`, `skill_effects`, `skill_formulas`, `skill_screen`, `skill_use`, `missiles`, `states`, `mercenaries`, `experience`, `rune_upgrades`, `quest_names`, `chronicle_sources`.
- From `d2r-save` they take `txt_table::TxtTable` and `codec_tables`, which move with them.

Links to cut:

| Module | Link | Way out |
|---|---|---|
| `codec_tables` | `d2r_save::item::Item` (`knows`) | take the code of the base |
| `properties` | `d2r_save::item::ItemStat` | a type of the tables, or the function stays in `d2r-core` |
| `mercenaries` | `d2r_save::character::Character` | take the type and the experience |
| `mercenaries` | `statistics::Elements` | the type moves with the tables |
| `codec_tables`, `mercenaries` | `translations`, the texts of the application | these functions stay in `d2r-core`, or the caller gives the text |

**What the save reader does with its tables.** A save is a run of bits, without the length of each field. The tables tell how to cut it. One wrong width, and all that follows in the item is misread.

| Table | What it tells the reader |
|---|---|
| `itemstatcost.txt` | the bits of each statistic and of its parameter (`Save Bits`, `Save Param Bits`, `CSvBits`), and what to subtract from the value (`Save Add`) |
| `weapons.txt`, `armor.txt`, `misc.txt` | whether the item is stackable or tied to a quest, which changes the bits that follow |
| `itemtypes.txt` | the family of the item: armour, weapon, charm, scroll… An armour has a field for its defense |

The widths depend on the version of the save. An old save is read with the tables of its time. So the four sets stay.

**What the crate brings.**

- One folder for the files of the game, and one place for a patch. The rules of calculation can still change elsewhere.
- Dependencies in one direction. The two links that block the crate of the engine go away.
- The raw files are out of reach. Today this is a convention only.
- Reuse by the overlay or by a tool that does not need the rest.

**What it does not bring.** Little gain in the time of a build when the tables change, since nearly everything depends on them. The gain comes when only the engine changes. Alone, without TASK-258, this crate mostly brings order: the advice was not to do it if the engine never gets its crate.

**Place of the crate: the two ways looked at.**

| Way | Result | Decision |
|---|---|---|
| above `d2r-save` | `d2r-save` keeps its 1.3 MB of tables. The files of the game stay in two folders | left out, after a question of the user |
| at the bottom, below `d2r-save` | one folder. `d2r-save` depends on it | chosen |

**Drawbacks accepted.** `d2r-save` is no longer independent. A change of the tables builds nearly everything again. Many internal functions become public.

**Open points, to ask the user when the task starts.**

1. Name of the crate. Proposal: `d2r-tables`.
2. `game_mode` and `language` are used everywhere (more than 80 uses each in `d2r-app`). Proposal: they move, and `d2r-core` does not export them again.
3. The two lists kept by hand in `donnees/collection/` are not files of the game. Proposal: they stay in `d2r-core` with the collection.
4. One delivery with TASK-258 or two. Proposal: two, this one first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open points of the description are asked to the user through the question dialog before any code
- [x] #2 Every file taken from the game is in one folder, that of the new crate, with its licences. The other crates embed none, except in tests
- [x] #3 The new crate depends on no other crate of the application, apart from the crate of the test tags
- [x] #4 No value changes: the golden files and the contract openapi.yaml have no difference
- [x] #5 No test is lost: the number of tests of each type is the same before and after, except the tests added
- [x] #6 tools/game-data/extract.sh compares with the files at their new place
- [x] #7 The notice of the licences shipped with the installer still holds those of the game data
- [ ] #8 The time of a build after a change of the tables and after a change of the engine is measured before and after, and written in the notes
- [x] #9 The gates of cargo xtask verify, the coverage, the mutations and the shards of the CI cover the new crate
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
- [x] #6 architecture.md, rules-implementation.md, testing.md, CLAUDE.md, .gitattributes and the procedures of doc/procedures that name the files or the modules are up to date
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
The content of each increment is in `doc/design/tables-and-engine-crates-study.md`, section "Increments". Each developer is an Opus agent in its own worktree, each check a Haiku runner (`cargo xtask verify --without-mutants`, types and names of the tests compared with the baseline).

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 0 | 0 | rust-test-runner | Baseline at `bb2d26d62` | none | 4859 tests (4856 passed, 3 ignored), GATES OK | Done |
| 1 | A5 | rust-developer | `GameKind` in `game_kind.rs` | `eb6dfbe95` / `25aca042e` | 4856 passed, 3 ignored, GATES OK | Merged |
| 1 | A1 | rust-developer | `Elements` in `elements.rs` | `842b49e4d` / `8983f3840` | 4856 passed, 3 ignored, GATES OK | Merged |
| 1 | A4 | rust-developer | `mercenary_identity` | `d28251de4` / `8983f3840` | same run as A1 | Merged |
| 1 | A2 | rust-developer | `scan_labels::category_label` | `75accb2d2` / `3ac9075d5` | 4857 passed, 3 ignored, GATES OK | Merged |
| 1 | A3 | rust-developer | `known_items::knows`, one test added in `codec_tables` | `9a0f50086`, `6ca90c06d` / `3ac9075d5` | same run as A2 | Merged |
| 1 | A6 | rust-developer | 9 tests of `properties` that read described lines go to `tests/described_properties.rs` | `3da5e5ad5`, `d1cd1f748` / `2c282d2ce` | 4857 passed, 3 ignored, GATES OK, on A1 to A6 together | Merged |
| 2 | B1 | rust-developer | New crate `d2r-game-data`, tables of the save codec | `25cc0746d`, `69f840ebd` / `ac336e556` | 4857 passed, 3 ignored, GATES OK, 77 data files identical | Merged |
| 3 | B2a | rust-developer | Base tables moved | `61d68cc15`, `b8f970918` / `2a3816cb6` | 4857 passed, 3 ignored, GATES OK, data files identical | Merged |
| 4 | B2b | rust-developer | Tables of the skills moved | `2f8825ce3`, `c3d298a95` / `48abb95fd` | 4857 passed, 3 ignored, GATES OK | Merged |
| 5 | B2c | rust-developer | Properties, gems, runewords, uniques, mercenaries moved. One test added | `a1e7eaa8b`, `1c5bb9d31` / `530e3c0ad` | 4858 passed, 3 ignored, GATES OK | Merged |
| 6 | B3 | rust-developer | Raw texts closed, two tests added | `85c82d38b` / `a39b06e63` | 4860 passed, 3 ignored, GATES OK | Merged |
| 7 | O1, O2, O3, O4 | rust-developer | One address in every crate, by one agent instead of three. Temporary re-exports removed | `0b1fd9189`, `fe7cf7163`, `b1ab243d0`, `24306973c` / `3a1d89a69` | 4860 passed, 3 ignored, GATES OK | Merged |
| 7 | B5 | rust-developer | Mutants of the new crate: 767, 666 killed, 101 not compilable, no survivor (26 before the tests added) | `a5db979d4` / `0aa7cce4b` | 4870 passed, 3 ignored, GATES OK, on the whole at `aa17346a9` | Merged |
| 7 | B4 | rust-developer | Tools and documents. Groma by the orchestrator (`92e46fe64`, `36fc38601`, `b5b25218c`) | `b56fa3dd0`, `7cf6fd5b4`, `5a0372cc2`, `4dd02569a` / `459da1314` | same run as B5 | Merged |
| 8 | Control | new Fable agent | Control at stop point 1, on `aa17346a9`: no fault of behaviour, no test lost, no hole in the boundary. Corrections of documents | `f3ca9fe02`, `f48666a22` | none, documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-29 | A crate of the tables at the bottom of the workspace, below `d2r-save` | user |
| 2026-12-29 | It is done before the crate of the engine (TASK-258) | user |
| 2026-12-29 | After release 1.10 and once the overlay is merged, like TASK-258 | orchestrator |

**Order of the overlay and of the two crates (analysis of 2026-12-29, not decided).** The user decides when release 1.10 is out.

Measured on 2026-12-29: `feature/overlay` has 740 commits that `main` does not have, and `main` has 540 that it does not have. A trial merge gives 51 files in conflict, of which 7 Rust files and 7 of the front end. The overlay changes the tables of the uniques and sets (about 400 lines) and only two files of the engine. The program `d2r-overlay` uses neither the tables nor the engine directly.

The durations are estimates of the orchestrator, drawn from the past waves. They are not measures.

| Way | Order after 1.10 | Before new features | For | Against |
|---|---|---|---|---|
| A (advice) | `main` into the overlay, overlay into `main`, tables, engine, then waves 5 to 8 | 1.5 to 3 days | conflicts settled once, one branch | `main` holds an unfinished overlay. Only `1.10.x` fixes until 2.0 |
| B | `main` into the overlay, crates on `main`, carried over to the overlay | 2 to 3.5 days, then 0.25 to 0.5 day for each synchronisation | a release 1.11 stays possible | two branches to test and document |
| C | `main` into the overlay, waves 5 to 8, overlay into `main`, then the crates | 0.5 to 1 day, then 6 to 12 days of waves | new features sooner, order of today in TASK-186 | more code to move, 0.5 to 1 day of rework |

In every way, the two branches are brought together before the crates. The other way round, the conflicts would fall on moved files.

The way A is under way (2026-12-30): the user asked for the merge of the overlay into `main`, done by `7db080dce` (version 2.0.0-beta). The start of the two crates is still the user's decision.

**Study of the two crates (2026-12-30).** `doc/design/tables-and-engine-crates-study.md` treats this task and the other crate as one path. It is a proposal: its open points are asked to the user before any code. It confirms the order, tables then engine, with the links cut in place first. The orchestrator checked by script that only the links listed there block the moves, and that the three lots B2a, B2b, B2c do not depend on a later one.

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | Fable designs and reviews, Opus moves the code, Haiku runs the tests | user |
| 2026-12-30 | The study treats the two crates as one path, and is versioned | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | Both crates are done, one path, on the branch `feature/tables-engine-crates`. The code starts now, the second trial of the overlay in the game goes on beside it | user |
| 2026-12-30 | Names: `d2r-game-data` and `d2r-calculation-engine` | user |
| 2026-12-30 | One address for the language and the kind of game: nothing is exported again by `d2r-core` at the end | user |
| 2026-12-30 | The raw texts of the codec are closed to the other crates, before the end of this task | user |
| 2026-12-30 | The two lists of the collection kept by hand stay in `d2r-core` | user |
| 2026-12-30 | Mutations: run on each new or changed crate after its move, tests added for the survivors | user |

**Baseline (increment 0), at `bb2d26d62`, dev profile, one measure at a time.**

| Measure | Before |
|---|---|
| Tests | 4859: 3969 unit, 834 integration, 54 golden, 2 measure |
| First build of the workspace with its tests | 45.1 s |
| The same after a change of `codec_tables.rs` (tables) | 14.1 s |
| The same after a change of `statistics/damage.rs` (engine) | 13.2 to 13.8 s |
| Build of the server after a change of the engine | 4.7 s |
| Run of the tests of `d2r-core`, once built | 22.6 s |
| `xtask verify --without-mutants` | 5 min 15 s, GATES OK |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The work stops after this crate (stop point 1 of the study). The crate of the engine, TASK-258, starts only when the user asks for it. This replaces "both crates are done" above | user |
| 2026-12-30 | A test is added in `codec_tables` in A3: the tables themselves say that `cs2` is only in Reign of the Warlock. The baseline becomes 4860 tests, 3970 of them `unit` | developer, accepted by the orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The branch `feature/tables-engine-crates` is pushed to GitHub after each merge | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The Groma scan waits for the end of the moves (B2c): each move changes the paths that the map and `tools/groma-accepted.txt` name. The user then approves the lines once | orchestrator, told to the user |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | From B2a to B2c, `PerKind` is public and `d2r-core/src/per_kind.rs` relays the macro `excel!`, because tables still in `d2r-core` need them. B2c deletes the relay and closes `PerKind`. The final control checks it | developer, accepted by the orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | One test added in B2c, required by the coverage of the workspace: a monster that the strings do not name is not described | developer, accepted by the orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | O1 to O4 are done by one agent: the same replacement of an address in every crate. B4 and B5 run beside it | orchestrator, told to the user |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | Groma: three components for the tables, `known-items` and `mercenary-identity` described each in the backend, three accepted findings moved to their new paths | user |
| 2026-12-31 | The times of a build are not measured again. The criterion 8 is given up | user |

**Times of a build.** The measure that alternates the old and the new code was stopped after one pass. One pass gives an order of size, not a proof.

| First build | Before (`6de2f9a87`) | After (`aa17346a9`) |
|---|---|---|
| Workspace with its tests | 57.1 s | 55.9 s |
| Server | 21.1 s | 19.7 s |

The times after a change of the tables or of the engine were not compared in the same conditions.

**Left by the control.** The full mutation run of `d2r-core` and `d2r-save` was not done, only the 27 mutants of B3. Three functions of `Missile` are called by their tests only (`physical_damage`, `elemental_length`, `elemental_damage`), already before this task.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every file of the game and the code that reads it are in the crate `d2r-game-data`, at the bottom of the workspace. The raw texts are closed to the other crates. No value of the application changes.

- Merged into `main` by `0c4cbb0a2`, figures of the tests in `6e09958b4`. It ships in release 2.0.
- Runners on the merged result: `xtask verify --without-mutants` GATES OK, 4868 tests passed, 3 ignored (3981 unit, 834 integration, 54 golden, 2 measure). Front end: 6298 tests passed, coverage gate and build OK.
- Three functions of `Missile` used by their tests only are removed, with the user's approval (`71e027618`).
- Criterion 8 (times of a build) is given up by the user on 2026-12-31. It stays unchecked.
- The full mutation run of `d2r-core` and `d2r-save` was not done.
- No change visible to the user: the user guide is unchanged.
- The crate of the engine (TASK-258) waits for a request of the user. Its study is `doc/design/tables-and-engine-crates-study.md`.
<!-- SECTION:FINAL_SUMMARY:END -->
