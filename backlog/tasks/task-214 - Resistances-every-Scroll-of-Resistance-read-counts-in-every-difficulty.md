---
id: TASK-214
title: 'Resistances: every Scroll of Resistance read counts in every difficulty'
status: To Do
assignee: []
created_date: '2026-12-27T13:53:43Z'
labels:
  - backend
  - docs
  - game-data
milestone: m-12
dependencies: []
type: bug
ordinal: 222000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The character sheet gives resistances that are too low in Normal and in Nightmare for a character that read the Scroll of Resistance of Anya in a later difficulty. The application counts +10 per scroll read in the difficulty shown or in the earlier ones. The game counts every scroll read, in every difficulty. In Hell both rules give the same value, so the defect was never seen there. It exists in the published versions.

Seen in game on 2026-12-27:
- Baltazar (three scrolls read, items of the reference save): Nightmare fire 5, lightning 5, cold -10, poison -10 (application: -5, -5, -20, -20); Normal fire 45, lightning 45, cold 30, poison 30 (application: 25, 25, 10, 10).
- Clood: Nightmare lightning 1, cold -10, poison -10 (application: -9, -20, -20); Normal cold 30, poison 30.

Decision of the user (2026-12-27): fixed in 1.9, right away, on the branch of TASK-27 (feature/skills-in-statistics), by the Rust developer of the auras.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The resistances of a character count +10 for each Scroll of Resistance read, in the three difficulties
- [ ] #2 The resistances of Baltazar are those of the game: Normal 45 / 30 / 45 / 30, Nightmare 5 / -10 / 5 / -10, Hell unchanged (fire, cold, lightning, poison)
- [ ] #3 The detail of a resistance shows the scrolls that count
- [ ] #4 The rule is corrected in business-rules.md, functional-specification.md and rules-implementation.md, with the game captures as its source
- [ ] #5 The golden files that change are reviewed line by line
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
