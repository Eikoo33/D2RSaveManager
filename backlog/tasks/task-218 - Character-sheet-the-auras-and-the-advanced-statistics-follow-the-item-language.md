---
id: TASK-218
title: >-
  Character sheet: the auras and the advanced statistics follow the item
  language
status: To Do
assignee: []
created_date: '2026-12-27T19:16:08Z'
updated_date: '2026-12-27T19:37:53Z'
labels:
  - frontend
milestone: m-12
dependencies: []
type: bug
ordinal: 226000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's remarks (2026-12-27, captures of Baltazar with two different languages): in the Character tab, some texts follow the interface language where the user wants the item language. Texts in the item language: the names of the rows of the Statistics block (Strength to Damage), the names of the rows of the Resistances block, the lines of the Advanced statistics block, the names of the auras and, in the detail of the damage, the names of the kinds of damage. Texts that stay in the interface language: the titles of the blocks, the column headings, the headings of the aura block, the words after the name of an aura (level, skill, mercenary) and the choice None of the active aura (« Aucune » in French, unchanged). The passive bonus of an aura that is not active says so in the detail of a value, with the points invested: « Tir béni, bonus passif (20 points de base) ».
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With two different languages, every text of the aura block of the Character and Mercenary tabs is in the item language
- [ ] #2 With two different languages, every text of the advanced statistics block is in the item language
- [ ] #3 frontend-character-sheet.md and CLAUDE.md list these texts among those of the item language
- [ ] #4 In the detail of a value, the passive bonus of an aura that is not active says that it is the passive bonus
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
