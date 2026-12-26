---
id: TASK-204
title: 'Character sheet: follow-ups of TASK-194'
status: Done
assignee: []
created_date: '2026-12-26T17:14:20Z'
updated_date: '2026-12-26T20:24:54Z'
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
- [x] #1 The sheet of a character whose weapon set II is empty offers I and II, and II shows the values with bare hands
- [x] #2 The sheet of a save that cannot be read shows no statistics panel, and keeps the message of the partial read
- [x] #3 The alias MercenaryDefense and the text stats.title are gone, and the gates stay green
- [x] #4 functional-specification.md, frontend-character-sheet.md and architecture.md follow
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by 4fe6fa40 (git merge --no-ff feature/sheet-followups), ships in release 1.9.

- The sheet of a character always offers the weapon sets I and II, and goes back to I when another character opens (user decisions). The sheet of a save that cannot be read shows neither the statistics nor their colour legend, and keeps the message of the partial read. The alias MercenaryDefense and the text stats.title are removed (approved by the user).
- Runners on main after the merge: front 4139 tests in 164 files, 100 % lines and branches, coverage gate 193 files without gap, build without chunk-size warning; Rust GATES OK (cargo xtask verify --without-mutants), 3490 tests, 2 ignored.
- Documents: functional-specification.md, frontend-character-sheet.md, ui-design-character-sheet.md, architecture.md, data-model.md, user-guide.md and its PDF, testing.md.
- Left open: the screenshots of the guide are retaken at release 1.9 (user decision); groma scan and groma lint after the merge (DoD 4), to run when the user asks.
<!-- SECTION:FINAL_SUMMARY:END -->
