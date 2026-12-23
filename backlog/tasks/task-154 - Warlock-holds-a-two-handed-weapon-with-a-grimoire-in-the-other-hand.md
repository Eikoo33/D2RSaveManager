---
id: TASK-154
title: Warlock holds a two-handed weapon with a grimoire in the other hand
status: In Progress
assignee: []
created_date: '2026-12-23T10:42:39Z'
updated_date: '2026-12-23T10:42:52Z'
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
- [ ] #1 A Warlock equips a grimoire in the other hand of a two-handed weapon of the same weapon set
- [ ] #2 A Warlock equips a two-handed weapon in a hand whose other hand holds a grimoire
- [ ] #3 A shield, or any item that is not a grimoire, is still refused in the other hand of a two-handed weapon of a Warlock
- [ ] #4 Another class is still refused a grimoire next to a two-handed weapon
- [ ] #5 A bow or a crossbow of a Warlock still accepts only its quiver in the other hand
- [ ] #6 The rule is written in business-rules.md (section Hands), rules-implementation.md and functional-specification.md (RG-DEP-06)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
