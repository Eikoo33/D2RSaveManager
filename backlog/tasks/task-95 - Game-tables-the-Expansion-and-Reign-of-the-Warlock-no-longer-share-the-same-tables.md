---
id: TASK-95
title: >-
  Game tables: the Expansion and Reign of the Warlock no longer share the same
  tables
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-20T12:21:21Z'
updated_date: '2026-12-20T15:43:25Z'
labels:
  - backend
  - game-data
  - docs
milestone: m-10
dependencies: []
type: spike
ordinal: 103000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since the last update of the game, the tables of the Expansion and those of Reign of the Warlock differ. The application embeds one set of tables, used to read and describe the items of every game mode.

Checked on 2026-12-20:

- The embedded tables are those of Reign of the Warlock: identical byte for byte to data/d2r/excel/ of ResurrectedTrader/D2ItemToolkit (commit 83a585e6).
- The same repository now holds the tables of the Expansion in data/d2r/excel/base/ (22 tables: armor, automagic, cubemain, experience, itemstatcost, itemtypes, magicprefix, magicsuffix, misc, missiles, monstats, monstats2, properties, propertygroups, runes, setitems, sets, skilldesc, skills, states, uniqueitems, weapons).
- blizzhackers/d2data (commit 85b25c06) is a third state: it holds the variants of the ladder seasons 15 and 16.

Differences between the Expansion and Reign of the Warlock that touch an item existing in both:

| Table | Difference |
|---|---|
| uniqueitems | Hellfire Torch: max1 is 6 in the Expansion, 7 in Reign of the Warlock |
| weapons | gemsockets of Blade, Stilleto and Legend Spike |
| itemstatcost | descpriority of 16 statistics |
| runes | 5 rows (Runeword3, 157, 180, 181, 182) |
| magicprefix, magicsuffix | 51 prefixes and 38 suffixes (level, group, mod codes) |
| properties | 8 properties (func, stat, val) |
| sets | UIClass of 19 sets |
| automagic, armor, misc, itemtypes, skills, skilldesc, experience | mostly rows of Reign of the Warlock, disabled or absent in the Expansion: to confirm |

Not checked: whether the application reads each column that differs, so whether an item of an Expansion character is read or described wrongly today.

Also to correct: business-rules.md ('Source of gems.txt and properties.txt') and game-data-update.md say that the differences with d2data touch neither strength nor dexterity. Dimoak's Hew (*ID 48) has dex 15 in the embedded table and str 20 in d2data (ladder season 16); the level requirement of The Battlebranch and The Atlantian differs too.

Open questions for the user, to ask when the task is launched:

1. If the effect is real, does the application embed the tables of the Expansion too, chosen by the game mode of the save?
2. Which milestone?
3. Is a check in the game needed for the items found wrong?
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For each difference between the two sets of tables, the task says whether the application reads the column and which items of the Expansion are read or described wrongly, with one example each
- [ ] #2 The claims of business-rules.md and game-data-update.md about the differences with d2data are corrected
- [ ] #3 The user decided whether the tables of the Expansion are embedded, and a task holds that work if so
- [ ] #4 game-data-update.md says where the tables of each kind of game come from
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
|---|---|---|---|---|---|---|
| 0 | S | general-purpose (Opus) | Study: columns read, gaps with patches 3.3 and 3.4, gaps Expansion / RotW, where the tables are loaded, sources | no commit (report in the notes) | - | done |
| 1 | 1 | rust-developer | Tables: the Reign of the Warlock tables brought to patch 3.4 (rows of d2data applied on the embedded .txt, separators kept), the Expansion tables added beside them, every table in double | | | to do |
| 2 | 2 | rust-developer | d2r-core: every table set is read for a kind of game (GameKind); ItemDescriber, placement, statistics and the collection catalogue take the kind; the Expansion catalogue keeps its exclusions | | | to do |
| 3 | 3 | rust-developer | d2r-app: the scan, the backups, the item move, the buffer, the export and the collection describe each save with the tables of its kind | | | to do |
| 4 | 4 | orchestrator, doc agents | Golden files reviewed, business-rules.md, rules-implementation.md, architecture.md, game-data-update.md (sources per kind, conversion from d2data) and the procedures; the claims on d2data corrected | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-20 | The item changes of the two last ladder seasons (patches 3.3 and 3.4) must be taken into account | user |
| 2026-12-20 | Milestone 1.7 | user |
| 2026-12-20 | Two sets of tables are embedded: the Expansion and Reign of the Warlock, chosen by the game mode of the save | user |
| 2026-12-20 | No check in the game: the public tables and the official notes are enough | user |

Official notes read on 2026-12-20 (Blizzard, Ladder Season 16 with the notes of patch 3.4; the notes of patch 3.3 through a copy):

| Patch | Items changed | Scope written in the notes |
|---|---|---|
| 3.3 (season 15) | 9 uniques (Bloodletter, The Battlebranch, Rogue's Bow, Pluckeye, Bane Ash, Gravenspine, Blinkbat's Form, The Ward, Manald Heal) and the set Angelic Raiment | Reign of the Warlock only, Ladder; moved to Online Non-Ladder by 3.4 |
| 3.4 (season 16) | 18 uniques, the set Isenhart's Armory, the runeword Eternity | Reign of the Warlock only, Online Ladder and Offline; never Classic nor the Expansion |

Only two required levels change: The Battlebranch 25 to 17 (item level 34 to 30) and The Atlantean 42 to 35.

State of the sources: d2data (85b25c06) holds these rows, marked firstLadderSeason 15 or 16; the embedded tables and the top level of D2ItemToolkit (83a585e6) hold the values of before the two patches. The backend reads 'lvl req' of uniqueitems.txt and setitems.txt (uniques_and_sets.rs); the properties of an item come from its save.

Result of the study (2026-12-20, report kept out of the repository):

| Finding | Detail |
|---|---|
| Reading a save | No gap: the codec is chosen by the save version (105 for both kinds), Save Bits, Save Add, Save Param Bits and CSvBits are identical on the 368 statistics |
| What comes from the save | the properties of an item, its own set bonuses, the statistics of a runeword: right whatever the tables |
| Gaps on a column read, embedded against Reign of the Warlock at patch 3.4 | lvl req of The Battlebranch (25 to 17) and The Atlantean (42 to 35); whole-set bonus of Angelical Raiment (+1 to all skills) and Isenhart's Armory (run 20 to 30, hit recovery +25); EType of Summon Tainted and Sigil Death (empty to fire) |
| Eternity | changes only on columns not read |
| Expansion today | one gap: the order of the lines 'Indestructible' and 'chance to cast' (descpriority of itemstatcost) |
| Season columns | one row per item, changed in place, firstLadderSeason = lastLadderSeason = 15 or 16; a saved item does not say which version it is |
| Sources | Reign of the Warlock at 3.4: d2data json/ only (MIT, JSON); Expansion: D2ItemToolkit data/d2r/excel/base/ (MIT, .txt) or d2data json/base/ |

Not proved (assumed): an item found before a patch shows the new required level in the game; the game reads excel/base/ for the Expansion.

| Date | Decision | By |
|---|---|---|
| 2026-12-20 | Every table is embedded in double, even the identical ones | user |
| 2026-12-20 | The order of the lines of an Expansion item follows the Expansion tables | user |
| 2026-12-20 | The collection of the Expansion keeps excluding the 12 uniques and the 5 items of Warlord's Glory that the game does not drop | user |
| 2026-12-20 | The codec that reads a save stays chosen by the save version; only the description takes the kind of game | orchestrator |
<!-- SECTION:NOTES:END -->
