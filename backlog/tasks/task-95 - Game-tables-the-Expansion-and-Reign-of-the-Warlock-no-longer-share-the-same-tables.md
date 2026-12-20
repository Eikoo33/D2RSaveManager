---
id: TASK-95
title: >-
  Game tables: the Expansion and Reign of the Warlock no longer share the same
  tables
status: To Do
assignee: []
created_date: '2026-12-20T12:21:21Z'
labels:
  - backend
  - game-data
  - docs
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
