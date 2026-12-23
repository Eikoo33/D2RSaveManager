---
id: TASK-160
title: Floating item card that folds to a compact card
status: To Do
assignee: []
created_date: '2026-12-23T13:34:15Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 168000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23: on the floating cards it would be useful to fold the information to get a smaller card. Proposal chosen by the user (dialog with three mockups): the compact card. A button in the head of the card, beside the pin, folds it: the compact card keeps the image, the name, the base and the quality line, and hides the place (owner, location, size), the characteristics and requirements, the properties and the box of the favourite lists. The same button unfolds it. The fold is per card: a new card always opens unfolded. Applies to every floating card built on the shared base (character sheet, Move and Favourites sub-tabs of the Transfer tab, Collection wall if it uses the same card). The docked card of the Items tab is not concerned.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A floating card has a fold button in its head; folded, it shows only the image, the name, the base and the quality line, with the pin and the close button
- [ ] #2 The same button unfolds the card; its label and tooltip say what it does, in English and in French, and it works with the keyboard
- [ ] #3 The fold is kept per card while the card is open (after a drag of the card, a refresh of its item, a pin); a new card opens unfolded
- [ ] #4 A folded card stays inside the page and keeps its place; unfolding it keeps it inside the page
- [ ] #5 The look and the behaviour are described in ui-design.md, frontend.md and functional-specification.md
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
