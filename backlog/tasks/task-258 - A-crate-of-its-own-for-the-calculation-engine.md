---
id: TASK-258
title: A crate of its own for the calculation engine
status: To Do
assignee: []
created_date: '2026-12-29T22:34:07Z'
updated_date: '2026-12-31T14:57:34Z'
labels:
  - backend
milestone: m-13
dependencies:
  - TASK-259
type: refactor
ordinal: 266000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-29. The code that computes the numbers of the character sheet gets a crate of its own (working name `d2r-engine`). Today it is a part of `d2r-core`, about 28,000 lines of 49,000, tests included. No value of the sheet changes.

**Why.** The compiler then keeps the border: the rest of the application only reaches what the crate makes public. The engine gets one clear input (a wearer, its items, the choices of auras, of active skills and of exchanged weapons) and one output (the values with their detail). Trying an item on a character (TASK-249, TASK-199) and the runeword workshop (TASK-250) need such an entry. The tests and the mutations of the engine can also run alone.

**When.** No version is set. It comes after TASK-259, the crate of the tables of the game, and before TASK-249 and TASK-250. The orchestrator advises to do it after release 1.10 and once `feature/overlay` is merged, since that branch changes `placement/attributes.rs` and `statistics/damage.rs`.

**What is known on 2026-12-29.**

| Module of `d2r-core` | Role | Lines |
|---|---|---|
| `statistics/` (23 files) and `statistics.rs` | the values of the sheet | 23,766 |
| `placement/attributes` | the active items and their totals | 2,045 |
| `skill_formulas` | the formulas of `skills.txt` | 1,028 |
| `skill_effects` | what a skill or an aura gives | 639 |
| `missiles` | the damage of the missiles | 483 |
| `skill_screen` | what the character screen shows for a skill | 289 |

- The engine reads the tables of the game, the classes, the skills, the mercenaries and the placement. These modules are in `d2r-core`.
- Two files of `d2r-core` use the engine: `mercenaries.rs` (`statistics::Elements`) and `skills_and_classes.rs` (`skill_effects::SkillEffects`, `skill_screen::SkillScreen`). These links must be cut first, otherwise the two crates would depend on each other.
- 16 files of the other crates name these modules.

**What the crate brings.**

| Advantage | Detail |
|---|---|
| a border kept by the compiler | today nothing stops another module of `d2r-core` from calling an internal function of the engine |
| one input and one output | trying an item and the runeword workshop compute a character again with other equipment |
| a shorter cycle of work on the rules | the tests and the mutations of the engine run alone. `d2r-core` is not built again when only the engine changes. Not measured |
| the code follows the documentation | `doc/functional/calculation-engine.md` describes one crate |
| reuse | for example in a command line tool |

**What it does not bring.** No value is more exact, no calculation is faster, nothing is seen on the screen. The overlay does not need it to use the engine: it can already go through `d2r-core`.

**What it costs.** About 28,000 lines to move. Internal functions to make public. Possible conflicts with `feature/overlay`: only two files of the engine differ there on 2026-12-29. The documents of the architecture and the procedures to update.

**What the engine is today.** It reads no file and knows neither the API nor the screen. It receives a character already read and returns numbers. It also uses the description of the items (`describe`) for the names of its lines, and the placement. That is why it stays above `d2r-core`.

**Other crates looked at, and the advice given to the user.**

| Candidate | Lines | Advice | Why |
|---|---|---|---|
| tables of the game | about 9,400 | yes, before the engine: TASK-259 | the engine and the description of the items both depend on them |
| item move (`item_move` of `d2r-app`) | 12,600 | later, only if the measures of this task show a real gain | the most sensitive code, it writes to the saves. Only the favourites, the API and the facade use it, but it depends on the scan |
| collection | 12,100 | no | the backup and the export of the data use it |
| scan | 21,500 | no | nearly everything depends on it |
| description of the items (`describe`) | 5,300 | no | small, and the engine uses its texts |
| adapters (`d2r-infra`) | 8,800 | no | small modules, already in a crate of their own |
| cut `d2r-app` (83,000 lines) | | no | the layers gate already keeps the borders between its modules. A crate would mostly bring shorter builds, not measured |

More crates than these two are not advised: each one adds configuration, public functions and documents to keep up to date.

**Open points, to ask the user when the task starts.**

1. Name of the crate. Proposal: `d2r-engine`.
2. Direction of the dependency. The user chose on 2026-12-29 a crate of the tables at the bottom (TASK-259). `d2r-engine` then depends on `d2r-tables`, `d2r-save` and `d2r-core`.
3. `placement/attributes`: the item move also uses the attributes for its warnings. Proposal: decide after reading its callers.
4. Whether `skill_effects`, `skill_screen` and `missiles`, which read tables, go with the tables. Settled by TASK-259: they go with the tables. The two links above are cut there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open points of the description are asked to the user through the question dialog before any code
- [ ] #2 The calculation engine is a crate of the workspace. d2r-core does not depend on it
- [ ] #3 The crate makes public only what the other crates use
- [ ] #4 One entry of the crate computes the values of a wearer from its items and its choices, without a save file, so that TASK-249 and TASK-250 can call it
- [ ] #5 No value changes: the golden files and the contract openapi.yaml have no difference
- [ ] #6 No test is lost: the number of tests of each type is the same before and after, except the tests added
- [ ] #7 The time of a build and of the tests after a change of the engine is measured before and after, and written in the notes
- [ ] #8 The gates of cargo xtask verify, the coverage, the mutations and the shards of the CI cover the new crate
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
- [ ] #6 architecture.md (tree, diagram, table of the crates), rules-implementation.md, testing.md, CLAUDE.md and the procedures that name the moved modules are up to date
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-29 | A task for a crate of the engine, without a version, before TASK-249 and TASK-250 | user |
| 2026-12-29 | The crate of the tables comes first (TASK-259) | user |
| 2026-12-29 | After release 1.10 and once the overlay is merged | orchestrator, told to the user |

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

The decisions common to the two crates are in the notes of TASK-259.

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The single entry of the engine is written in this work, as the last step. TASK-250 does not need it | user |
| 2026-12-30 | Trial of a way to refactor: Fable studies the impact and defines the steps, Opus does the work, Fable controls. An agent type is created at the end if the trial is conclusive | user |
| 2026-12-30 | The control is made by a new Fable agent, not the one that designed, at each stop point | orchestrator, told to the user |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The work stops after the first crate, TASK-259. This task starts only when the user asks for it | user |
<!-- SECTION:NOTES:END -->
