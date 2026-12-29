---
id: TASK-254
title: >-
  Two weapons in hand: the advanced statistics add up what counts for one weapon
  only
status: Done
assignee: []
created_date: '2026-12-29T20:21:38Z'
updated_date: '2026-12-29T22:02:40Z'
labels:
  - backend
  - docs
milestone: m-15
dependencies: []
type: bug
ordinal: 262000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in the game on 2026-12-29 (check 72 of TASK-226). Anjali holds two Mosaic with weapon set II. Each one gives 20 % of attack speed and 7 % of life stolen. The screen Advanced Stats shows +60 % and 7 %: one weapon counts. The application adds both: +80 % and 14 %.

The column `damagerelated` of `itemstatcost.txt` tells which statistics of a weapon act on its hits only. It is 1 for the attack speed and the life stolen. It is empty for the chance not to consume the charges, whose line shows 100 %, 50 for each Mosaic. The application already follows this column for the damage and the attack rating of each weapon.

The weapon that counts is the one of the right hand (slot 4 of set I, 11 of set II). Two captures of Picsou, set I, prove it. Shadowfang in the right hand and Suicide Branch in the left hand: 9 % of life and 9 % of mana stolen. The two weapons exchanged: both lines disappear. The other lines stay the same, among them +50 % of cast rate (Suicide Branch) and +12 to light radius (Shadowfang gives -2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With two weapons, a statistic whose damagerelated is 1 counts for one weapon only in the advanced statistics: Anjali, set II, has +60 % and 7 %
- [x] #2 The statistics block and the summary of the Overview show the same attack speed as the advanced statistics
- [x] #3 The other statistics of the two weapons still add up: 100 % for the charges
- [x] #4 A wearer with one weapon, or a weapon and a shield, does not change
- [x] #5 business-rules.md gives the rule, its source, its captures and what stays deduced
- [x] #6 The weapon that counts is the one of the right hand: Picsou, set I, has 9 % of life and mana stolen with Shadowfang there, and neither line with Suicide Branch there
- [x] #7 The line of critical strike and the pierce of each weapon count the bonus of this weapon, not the one of the other hand
- [x] #8 The chances to cast and the reanimations of the two weapons are both shown
- [x] #9 A mercenary with two swords follows the same rule, marked as deduced
- [x] #10 business-rules.md has one section that gathers everything known on two weapons in hand: which cell is the right hand, who can hold two weapons, what each hand counts, the order of the lines, each fact with its source (table, capture, Maxroll, players, deduced)
- [x] #11 The user guide explains in a few plain sentences what each hand counts
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | right hand for the statistics on the hits, chances to cast of the two weapons, mercenary, documents | 893c18670 / f332c8201 | with 306480d9e | done |
| 1 | 2 | rust-developer | each weapon counts its own Deadly Strike and pierce, field `weapon` of `PassiveChance` | 306480d9e / f332c8201 | green: xtask verify without mutants, 4143 tests (3297 unit, 793 integration, 53 golden) | done |
| 2 | 3 | frontend-developer | name of the weapon on its lines of chance | d96ada717 / | green: 4732 tests (672 unit, 2963 component, 1097 integration), 100 %, build | done, to merge with the backend |
| 3 | 4 | orchestrator | merge with the results of the game checks, wording (04175dc20), PDF of the guide, Groma | | | in progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-29 | The right hand counts, proven by two captures of Picsou with the weapons exchanged | game check |

| Date | Decision | By |
|---|---|---|
| 2026-12-29 | Deadly Strike and pierce: each weapon counts its own. Source: Maxroll, Attack Modifiers | user |
| 2026-12-29 | Chances to cast and reanimations: those of the two weapons stay shown. Source: players on the Blizzard forum and diablo2.io; nothing found on the reanimations | user |
| 2026-12-29 | Mercenary with two swords: same rule as the character, deduced, no source | user |

| 2026-12-29 | New field `weapon` on `PassiveChance`: names the line of each of two weapons when their chances differ | developer, accepted by the orchestrator |
| 2026-12-29 | The Deadly Strike line of the right hand stays when only one weapon has a mastery; the line of the thrown weapon takes the bonus of the weapon that can be thrown | developer, accepted by the orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
With two weapons in hand, the statistics that act on the hits (damagerelated of itemstatcost.txt) and the attack speed count for the right hand only, as the captures of Anjali and Picsou show. Each weapon counts its own Deadly Strike and pierce, with a line of its own. The chances to cast and the reanimations of both weapons are shown. A mercenary with two swords follows the same rule (deduced). business-rules.md gathers everything on two weapons in one section, with the sources. The naming of two critical strikes by their masteries, now useless, was removed with the approval of the user.

Checks on the merged code: cargo xtask verify --without-mutants GATES OK (4148 tests: 3299 unit, 796 integration, 53 golden), npm run test:coverage (4730 tests, 100 % of lines and branches), npm run build. groma scan and lint: no new finding. Merged into main by e06d03d27, for release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
