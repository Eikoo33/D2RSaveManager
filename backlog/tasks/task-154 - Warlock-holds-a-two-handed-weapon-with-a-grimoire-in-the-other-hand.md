---
id: TASK-154
title: Warlock holds a two-handed weapon with a grimoire in the other hand
status: Done
assignee: []
created_date: '2026-12-23T10:42:39Z'
updated_date: '2026-12-23T11:30:12Z'
labels:
  - backend
  - game-data
milestone: m-11
dependencies: []
priority: high
type: bug
ordinal: 162000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The item move refuses a grimoire (item type `grim`, the tome of the Warlock) in the other hand of a two-handed weapon, and a two-handed weapon next to a grimoire. In the game, a Warlock holds any two-handed weapon in one hand with a grimoire in the other, and only a grimoire: never a shield. The reference character Eikar holds Ondal's Wisdom (Elder Staff, two-handed) with Measured Wrath (Burnt Text, a grimoire). User decisions (2026-12-23): every two-handed weapon is concerned; bows and crossbows keep their quiver only; a grimoire still goes in a free hand like a shield, whatever the other hand holds. Source of the rule: deduced from the game (no column of the game tables says it).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A Warlock equips a grimoire in the other hand of a two-handed weapon of the same weapon set
- [x] #2 A Warlock equips a two-handed weapon in a hand whose other hand holds a grimoire
- [x] #3 A shield, or any item that is not a grimoire, is still refused in the other hand of a two-handed weapon of a Warlock
- [x] #4 Another class is still refused a grimoire next to a two-handed weapon
- [x] #5 A bow or a crossbow of a Warlock still accepts only its quiver in the other hand
- [x] #6 The rule is written in business-rules.md (section Hands), rules-implementation.md and functional-specification.md (RG-DEP-06)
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
| Wave | # | Agent | Content | Commits | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | A two-handed weapon next to a grimoire, for a Warlock only, bows and crossbows left out; tests of the shield, of the free hand, of the reference Warlock and of the Iron Wolf | 9666ec4e, 4b06be33, 53498356, 46f60457 | PASS on 3dd08ef0: GATES OK, 3355 tests, mutants of equipment.rs: 116 caught, 15 unviable, 0 missed | Done |
| 1 | docs | rust-developer, doc-reviewer | business-rules, rules-implementation, functional-specification (RG-DEP-06), two procedures, testing; wording reviewed, two facts fixed (15 grimoire bases, the barbarian case) | 3dd08ef0, 50c023c6 | doc_links: 0 problems | Done |
| 2 | 2 | rust-developer | Test of the barbarian: a one- or two-handed sword in one hand and a grimoire in the other, as any class item | 90400b93 | PASS on 50c023c6: GATES OK, 3356 tests passed, 2 ignored | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Every two-handed weapon is concerned; bows and crossbows keep their quiver only | user |
| 2026-12-23 | A grimoire goes in a free hand like a shield, whatever the other hand holds | user |
| 2026-12-23 | Fixed at once, in parallel with the layout tasks, on its own branch | user |
| 2026-12-23 | Source of the rule: deduced from the game; no column of weapons.txt, armor.txt, itemtypes.txt nor charstats.txt gives it | developer, checked in the tables |
| 2026-12-23 | A barbarian who holds a one- or two-handed sword in one hand is offered a grimoire in the other with the class warning, as any class item: behaviour kept and documented | orchestrator |
| 2026-12-23 | The refusal text "A two-handed weapon needs the other hand free" is kept; it does not name the grimoire | orchestrator, shown to the user |

Changed behaviour

| Case | Before | Now |
|---|---|---|
| Warlock, grimoire next to a two-handed weapon (either order, either weapon set) | refused | accepted |
| Warlock, "Move to" of a grimoire while a staff is held | second weapon set | the free hand next to the staff |
| Warlock, shield or one-handed weapon next to a two-handed weapon | refused | refused |
| Warlock, bow or crossbow with a grimoire | refused | refused |
| Other classes, mercenary | unchanged | unchanged |

Checks

| Check | Result |
|---|---|
| Front end | does not compute the rule of the hands: nothing to change |
| Statistics | damage.rs uses "two hands" for the weapon of the mercenary only: nothing to change |
| Golden files | unchanged |
| User guide | does not describe the rule of the two hands: nothing to update |
| groma | scan and lint run after the merge: 30 findings, 29 accepted, 1 new that belongs to TASK-122 (two functions for Scan now), none from this task |

Documents modified: business-rules.md, rules-implementation.md, functional-specification.md (RG-DEP-06), new-class-or-skills.md, new-item-type.md, testing.md.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A Warlock equips a grimoire next to a two-handed weapon, and the reverse; bows, crossbows, shields and the other classes are unchanged. Merge commit 3395ceff on main, pushed. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
