---
id: TASK-87
title: 'Runeword: where the other copies of the same runeword are'
status: To Do
assignee: []
created_date: '2026-12-19T17:12:40Z'
labels:
  - backend
  - frontend
  - docs
dependencies: []
type: feature
ordinal: 95000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the item lists (Items tab, list of a stash or of a character), the card of a set item or of a unique shows a box that says where the other copies are. Do the same for a runeword: a box in its card that lists where the other copies of the same runeword are, each one opening its owner on the item.

Rule given by the user (2026-12-19): the copies are grouped by the kind of base the runeword was made in. Example: Phoenix can be made in a weapon or in a shield; on the card of a Phoenix shield, only the other Phoenix made in a shield are listed, not those made in a weapon.

Open questions for the user before development:

1. How fine is the kind of base: the family a runeword recipe allows (weapon, body armour, helm, shield), or the exact type of item (sword, polearm, paladin shield)?
2. Does the grouping of the results of the Items tab (key runeword:<name>, which groups the copies of a runeword today) follow the same split by kind of base?
3. Which milestone?
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card of a runeword shows a box listing the other copies of the same runeword made in the same kind of base, with their owner and place
- [ ] #2 A copy made in another kind of base is not listed: a Phoenix shield does not list a Phoenix weapon
- [ ] #3 Each line of the box opens its owner on the item, as the boxes of the set items and of the uniques do
- [ ] #4 The box is shown in the Items tab, in the item list of a character and in the item list of a stash
- [ ] #5 A runeword that has no other copy of its kind of base shows no list of copies, as a unique without other copy does
- [ ] #6 The kind of base comes from the game data, never from the name of the item
- [ ] #7 business-rules.md, rules-implementation.md, functional-specification.md, api.md, openapi.yaml, data-model.md, frontend.md and the user guide describe the box
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
