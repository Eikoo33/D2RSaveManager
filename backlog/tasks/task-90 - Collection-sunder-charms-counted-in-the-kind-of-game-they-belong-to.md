---
id: TASK-90
title: 'Collection: sunder charms counted in the kind of game they belong to'
status: In Progress
assignee: []
created_date: '2026-12-19T21:17:32Z'
labels:
  - backend
  - docs
  - game-data
milestone: m-10
dependencies: []
type: bug
ordinal: 98000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by comparing the catalogue of the collection with the Holy Grail tool of Maxroll (2026-12-19): the Reign of the Warlock catalogue counts 415 uniques where Maxroll counts 409, the six more being the original sunder charms (rows 401 to 406 of uniqueitems.txt, grand charms), which the game data marks as no longer dropping.

Rule given by the user (2026-12-19): the original sunder charms belong to the Expansion, so they are kept in the Expansion catalogue and removed from the Reign of the Warlock one; conversely the sunder charms of Reign of the Warlock (the six latent and the six renewed ones, rows 426 to 437) are not in the Expansion catalogue, just like the uniques and set items added with Reign of the Warlock.

Today the Reign of the Warlock catalogue counts the six original ones, and the Expansion catalogue counts the twelve latent and renewed ones (they are not in the list of what only exists in Reign of the Warlock).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Reign of the Warlock catalogue does not hold the six original sunder charms: 409 uniques
- [ ] #2 The Expansion catalogue holds the six original sunder charms and none of the twelve latent and renewed ones: 385 uniques
- [ ] #3 Set items, runes and runewords of both catalogues are unchanged (135 / 33 / 99 and 127 / 33 / 94)
- [ ] #4 A find already recorded for an entry that leaves a catalogue stays in the collection file and is no longer counted
- [ ] #5 business-rules.md, rules-implementation.md, functional-specification.md, the procedure collection-warlock-only-list.md and the user guide give the rule and the new counts
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
