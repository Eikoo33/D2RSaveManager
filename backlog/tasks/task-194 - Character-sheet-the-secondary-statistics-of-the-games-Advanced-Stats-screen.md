---
id: TASK-194
title: 'Character sheet: the secondary statistics of the game''s Advanced Stats screen'
status: Done
assignee: []
created_date: '2026-12-26T13:43:13Z'
updated_date: '2026-12-26T17:12:54Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-12
dependencies: []
type: feature
ordinal: 202000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-26, after the game check TASK-29): the sheet computes 16 of the values the game shows on its Character and Advanced Stats screens. Add every secondary statistic that the application can compute from the save and the game tables.

Seen on the Advanced Stats screen of the game and not computed today: mana regeneration (Regenerate Mana 25%), life stolen per hit (7%), vendor prices reduced (11%), poison length reduced (25%), mana after each kill (+1), slows target (10%), a sundered monster immunity. On the Character screen: attack damage, attack rating, defense.

The study of TASK-27 (2026-12-26) found that the character sheet has no Defense, Attack Rating, Damage, critical nor block-chance line; only the mercenary has defense and damage. TASK-27 (skills and auras) changes the same code (statistics of d2r-core): the two tasks are planned together.

Open points, to ask the user when the task starts:
- the list of the lines, from the item statistics the game shows on its Advanced Stats screen (one line per statistic of an item that the game sums there);
- whether defense, attack rating and attack damage of the character are in this task or in TASK-27;
- where the new lines go in the sheet (a new group, folded or not), for the character and for the mercenary;
- the game checks: one capture of the Advanced Stats screen per class of statistic.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The sheet shows each secondary statistic of the list decided at the start, with the detail of its sources, for each weapon set
- [x] #2 Each value agrees with the Advanced Stats screen of the game on the characters checked, or the difference is reported
- [x] #3 A statistic at zero is not shown, as in the game
- [x] #4 business-rules.md gives the rule of each new line with its source (table and column, or deduced from the game), and the user guide shows the new lines
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | C1 | rust-developer | codec_tables.rs: advdisplay and row of a statistic, CodecTables::advanced_stats (97 statistics, row order) | 00339e01 / 1c04c7f1 | GATES OK at 8dbee7a8 (3422 passed, 2 ignored) | Merged |
| 1 | C4 | rust-developer | skills_and_classes.rs: ClassDef.to_hit_factor | 7ef5f1dd, docs 0e564fe7 / 1c04c7f1 | same | Merged |
| 1 | C2 | rust-developer | placement/attributes.rs: totals by statistic and layer, character_counted_items | f62dea39 / a99e2d0e | same | Merged |
| 1 | C3 | rust-developer | describe/stat.rs: summed_stat_text (text of the game for a sum, numbered or not) | af3cebbc, 7f834699 / 8dbee7a8 | same | Merged |
| 2 | C5 | rust-developer | new statistics/advanced.rs: the lines of a wearer with their sources; properties.rs keeps the skill of a chance to cast given by a property | | | To do |
| 2 | C6 | rust-developer | statistics/defense.rs: wearer-neutral, character_defense | | | To do |
| 2 | C7 | rust-developer | statistics/damage.rs: wearer-neutral, character_damage (none for two weapons) | | | To do |
| 3 | C8 | rust-developer | new statistics/attack.rs: attack rating of the character and of the mercenary | | | To do |
| 4 | A1 | rust-developer | DTO AdvancedStatLine, CharacterStats.advanced, MercenaryStats.advanced, contract, golden files | | | To do |
| 4 | A2 | rust-developer | DTO defense, attack rating and damage of the character, attack rating of the mercenary | | | To do |
| 5 | F1 | frontend-developer | api.ts, fixtures, locales | | | To do |
| 5 | F2 | frontend-developer | new AdvancedStats.vue | | | To do |
| 5 | F3 | frontend-developer | attack rating row in StatsPanel, StatSources, SourcedValue | | | To do |
| 6 | F4 | frontend-developer | SheetCharacter, SheetMercenary: the group replaces the panel Other; combat values of the character | | | To do |
| 7 | D | developers, doc-reviewer | business-rules, rules-implementation, functional-specification, frontend and ui-design of the sheet, api, data-model, testing, user guide and PDF; game-check task for the deduced rules | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | The lines are exactly the statistics that the game table marks for its Advanced Stats screen (column `advdisplay` of `itemstatcost.txt`, 97 statistics), in the order of the game, with the text of the game; a value at zero is not shown; a patch that adds a line to the table adds it to the sheet | user |
| 2026-12-26 | Defense, attack rating and attack damage of the character are in this task, without the skills; TASK-27 adds the masteries and the auras to them | user |
| 2026-12-26 | A new group "Advanced statistics" under the present statistics of the Character tab, with the detail of the sources on a click; the same group in the Mercenary tab | user |
| 2026-12-26 | This task is done before TASK-27 | user |
| 2026-12-26 | Branch `feature/advanced-stats`, created from `main` | orchestrator |

| 2026-12-26 | The group 'Advanced statistics' replaces the panel 'Other': its 10 lines are all in the list of the game. | user |
| 2026-12-26 | Defense, attack rating and damage are delivered with each rule that no capture confirms marked 'deduced from the game, to check' in the documents, and a game-check task lists them. | user |
| 2026-12-26 | The lines follow the row order of itemstatcost.txt: it gives the 12 lines seen in the game, descpriority does not. | orchestrator |

| 2026-12-26 | The aura lines are in the group, as in the game. | user |
| 2026-12-26 | The attack rating of the mercenary is in this task, with a deduced formula marked to check. | user |
| 2026-12-26 | The damage of a character who holds two weapons goes to another task of 1.9 (TASK-196). Until then the sheet shows no damage for this case. | user (the task), orchestrator (nothing shown meanwhile) |
| 2026-12-26 | One line of attack damage and one of attack rating, not two as the game. | user |

| Date | Lot | Content | Commits (branch feature/advanced-stats) | Runner | State |
|---|---|---|---|---|---|
| 2026-12-26 | sign | value and sources of an advanced line carry the sign of its text (8 statistics) | 2b8f9d3d, 7042e88e, d4e0cc14, 7b2d9447, 88cb309f, d63f90e1, merge 1c8b8bf1 | Rust GATES OK at 1c8b8bf1 | done |
| 2026-12-26 | F1-F4 | group Advanced statistics instead of the panel Other; defense, attack rating, damage of the character; attack rating of the mercenary | 877d8946, 2f63287e, 09629e47, b21afd10, merge b6b50a34 | front green at b6b50a34: 4114 tests, 163 files, 100 %, gate no gap, build ok | done |
| 2026-12-26 | review | wording of 8 documents reviewed, then 41 facts corrected, one test added (two-handed weapon with a grimoire) | 0d76881f, b88d4a77, 08f06e2b | Rust GATES OK at 08f06e2b (3480 tests, 2 ignored) | done |
| 2026-12-26 | guide | no damage line for a save that cannot be read; user guide text, character-sheet.png and stat-sources.png retaken, PDF | 2e3d3442, e3baaa49, 2f738560 | final front run pending | in progress |

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | The sign of a line is the one its text shows; the total chooses it for the line and all its sources | developer, accepted by the orchestrator, to show the user |
| 2026-12-26 | Item names in the damage detail are plain text (the specification gives this detail no link) | developer, to show the user |
| 2026-12-26 | No damage row for a save that cannot be read | developer, to show the user |
| 2026-12-26 | Terms confirmed only by a total of the game are marked to check, each one | reviewer, orchestrator |

Kept for the user: dead-code candidates (alias MercenaryDefense of d2r-core, i18n key stats.title), the removals made with the panel Other, the I / II choice when weapon set II is empty, zeros shown for a save that cannot be read, quality of the screenshots of the guide, defense of Eikar confirmed by a total only.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Advanced statistics, defense, attack rating and damage on the character sheet, attack rating of the mercenary. Merge commit into main: b0b50c95. The group Advanced statistics replaces the panel Other and follows the Advanced Stats screen of the game (12 lines of Eikar with weapon set II identical to the game). Rules confirmed only by a total of the game are marked to check; their check in the game is TASK-197; the damage with two weapons is TASK-196. Runners on main at b0b50c95: Rust GATES OK (3490 tests, 2 ignored), front 4115 tests in 163 files, 100 % lines and branches, gate no gap, build green. User guide PDF regenerated on main (de05c6c5). Ships in release 1.9. Groma scan and lint are deferred to the end of the overlay feature (user decision of 2026-12-26), so that DoD item stays open.
<!-- SECTION:FINAL_SUMMARY:END -->
