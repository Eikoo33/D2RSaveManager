---
id: TASK-167
title: 'Skills tab: the level of a skill shows its composition under the pointer again'
status: In Progress
assignee: []
created_date: '2026-12-23T17:14:07Z'
updated_date: '2026-12-23T17:14:29Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: enhancement
ordinal: 175000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since TASK-131 (criterion 6) the level of a skill in the trees of the character sheet no longer opens its composition: it shows in the side detail only, after a click on the skill. The user misses the bubble (request of 2026-12-23) and chose in a dialog: the bubble comes back under the pointer; no pinning by a click; the side detail stays as it is. The composition is the one StatSources draws (SourcedValue shows it under the pointer for the values of the Statistics tab).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The pointer on the level of a skill of a tree, or of a skill given by the items, shows the composition of this level for the weapon set shown, as the side detail gives it
- [ ] #2 A level without a source shows no bubble
- [ ] #3 The bubble goes away when the pointer leaves, is not cut by the frame of the tree and does not catch the pointer
- [ ] #4 A click on the skill still opens the side detail with the same composition
- [ ] #5 functional-specification.md, frontend-character-sheet.md and ui-design-character-sheet.md describe the bubble, and the README of the mockup of the sheet says that the application adds it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
