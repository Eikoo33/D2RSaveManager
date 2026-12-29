---
id: TASK-238
title: 'Favourite lists: no more talk of trading an item'
status: To Do
assignee: []
created_date: '2026-12-29T10:22:00Z'
labels:
  - frontend
  - docs
milestone: m-15
dependencies: []
type: enhancement
ordinal: 246000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user plays offline. The texts of the application must not speak of trading an item (rule offline-wording.md, 2026-12-28). Some texts of the favourite lists still do.

| Place | Text today |
| --- | --- |
| interface, favourites.notFoundWhy, en | Traded, destroyed, or hidden by Settings |
| interface, favourites.notFoundWhy, fr | Échangé, détruit, ou masqué par Réglages |
| user guide, introduction of the favourite lists | those you keep for trading |
| user guide, "Not found" of an entry and the section on problems | It was traded or destroyed |
| pictures of the guide | the sample list named "Trade" |

Points to ask the user at the start: the new sentences, and the new name of the sample list. Proposal: "No longer in the saves, or hidden by Settings", and a list named "Runewords".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The points of the description are asked to the user before development
- [ ] #2 No text of the interface, in English and in French, speaks of trading, selling or giving an item, names of the game excepted
- [ ] #3 The user guide, its pictures and the documents follow the same rule
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
