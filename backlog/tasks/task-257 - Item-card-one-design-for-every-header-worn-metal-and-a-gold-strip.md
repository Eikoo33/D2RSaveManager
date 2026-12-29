---
id: TASK-257
title: 'Item card: one design for every header, worn metal and a gold strip'
status: To Do
assignee: []
created_date: '2026-12-29T22:12:44Z'
labels:
  - frontend
milestone: m-15
dependencies: []
priority: medium
type: enhancement
ordinal: 265000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-29: the band of the owner and the band of the copies of an item card look different, and the user likes neither. Every header of a card gets the same design, on every page that shows an item card (Characters, Items, Shared stash, Transfer, Favourites), docked or floating.

Design B chosen by the user on a mockup: a plate of worn metal closed by a gold strip at the bottom, the title in the title font. The band of the copies says "Copies" / « Exemplaires » instead of the name of the item, with the number on the right. The title of the first band (owner, place, size, archive folder) is still being designed with the user.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every header of the item card has the same design: worn metal, gold strip at the bottom, title in the title font
- [ ] #2 The first band has the title chosen by the user. No information of today is lost (owner, class, place, size, archive folder), for a screen reader too
- [ ] #3 The block of the copies of a unique or of a runeword is titled Copies / Exemplaires, with the number on the right. The block of a set keeps the name of the set
- [ ] #4 The five pages that show an item card have the new design, docked and floating, with the buttons fold, pin and close, folded or not
- [ ] #5 A long name of owner or of folder never goes over the buttons nor out of the card, at the narrowest width of the card
- [ ] #6 The design is the one chosen by the user on the mockup, compared on a screenshot shown to the user
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
