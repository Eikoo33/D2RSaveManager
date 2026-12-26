---
id: TASK-204
title: 'Character sheet: follow-ups of TASK-194'
status: In Progress
assignee: []
created_date: '2026-12-26T17:14:20Z'
updated_date: '2026-12-26T17:34:54Z'
labels:
  - backend
  - frontend
milestone: m-12
dependencies: []
type: enhancement
ordinal: 212000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's decisions (2026-12-26, questions after TASK-194). (1) The choice of the weapon set I / II is always shown, even when set II is empty: set II then shows the values with bare hands (the 12 lines the game shows for the reference character Eikar). (2) For a save that cannot be read, the statistics panels are hidden; the red message of the partial read stays. (3) Dead code approved for removal by the user: the alias MercenaryDefense of d2r-core statistics/defense.rs with what goes with it (the return type of mercenary_defense, its tests, the sentence of architecture.md), and the interface text stats.title, unused.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The sheet of a character whose weapon set II is empty offers I and II, and II shows the values with bare hands
- [ ] #2 The sheet of a save that cannot be read shows no statistics panel, and keeps the message of the partial read
- [ ] #3 The alias MercenaryDefense and the text stats.title are gone, and the gates stay green
- [ ] #4 functional-specification.md, frontend-character-sheet.md and architecture.md follow
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
