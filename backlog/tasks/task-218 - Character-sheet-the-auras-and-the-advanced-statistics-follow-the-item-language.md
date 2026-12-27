---
id: TASK-218
title: >-
  Character sheet: the auras and the advanced statistics follow the item
  language
status: To Do
assignee: []
created_date: '2026-12-27T19:16:08Z'
labels:
  - frontend
milestone: m-12
dependencies: []
type: bug
ordinal: 226000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's remark (2026-12-27, capture of Baltazar with the interface in English and the items in French): in the Character tab, the names of the auras and the lines of the advanced statistics are in the item language, but the words around them stay in the interface language (None, lvl, skill, mercenary, the headings of the aura block). The user wants these two blocks in the item language, not the interface language.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With two different languages, every text of the aura block of the Character and Mercenary tabs is in the item language
- [ ] #2 With two different languages, every text of the advanced statistics block is in the item language
- [ ] #3 frontend-character-sheet.md and CLAUDE.md list these texts among those of the item language
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
