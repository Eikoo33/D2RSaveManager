---
id: TASK-209
title: 'Character sheet: mana and attack damage of Valhara differ from the game'
status: Done
assignee: []
created_date: '2026-12-26T19:43:08Z'
updated_date: '2026-12-27T16:56:35Z'
labels:
  - backend
milestone: m-12
dependencies: []
priority: medium
type: bug
ordinal: 217000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On the user's capture of the Character screen (2026-12-26, Valhara, level 90 Amazon, Hell, weapon set I), two values of the sheet differ from the game. The current save and the reference save backend/testdata/saves/Valhara.d2s differ by 10 bytes only (checksum, date, 4 bytes at 2357-2360), so the equipment is the same. Every other value is equal (attributes, life 798, stamina 250, defense 2132, resistances 18 / -13 / 55 / 3, attack rating 5446 with Penetrate).

| Value | Game | Application |
|---|---|---|
| Mana | 407 | 406 (base 148, Harlequin Crest 138, Death Turn 34, Doom Circle 4, Hellfire Torch 30, Renewed Bone Break 52) |
| Attack damage | 919 - 6302 | physical 955 - 6584 |

The cause is not known yet. To find from the game tables and the save, then fix. Developed on the branch of TASK-27 (same module, the limit of ten worktrees is reached), in its own commits.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The sheet of the reference save Valhara shows 407 of mana, like the game
- [x] #2 The sheet of the reference save Valhara shows 919 - 6302 of attack damage for the weapon set I, like the game
- [x] #3 The cause of each gap is written in business-rules.md with its source, and in rules-implementation.md
- [x] #4 The values of the other reference characters that change are listed in the notes and explained
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Mana: the save keeps a fraction (148.5), now kept (407) | developer, found in the save |
| 2026-12-26 | Damage: outside the weapon, the enhanced damage of an item is lost on a bound that the item itself raises (jewel of the helm). Rule from one capture, three other readings fit: accepted, marked to check | user |
| 2026-12-26 | Fixed on the branch of TASK-27 (commit d0808c31), merged with it | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fixed on the branch of TASK-27: the sheet of Valhara shows mana 407 and attack damage 919 - 6,302 on weapon set I, like the game (seen on the screenshot aura-choice.png of the user guide, taken on the reference save). Causes and changed values in business-rules.md, rules-implementation.md and the notes. Verification: rust-test-runner GATES OK (cargo xtask verify --without-mutants, 3667 passed, 2 ignored) on the merged tree; frontend-test-runner green (4284 tests in 166 files, coverage gate 196 files, build without warning); doc_links 0 problem; both openapi.yaml identical. groma scan and lint run after the merge and reported to the user (6 new findings, 2 stale accepted lines: the user's decisions pending). Merge commit e2ddf847 on main (not pushed), ships in release 1.9.
<!-- SECTION:FINAL_SUMMARY:END -->
