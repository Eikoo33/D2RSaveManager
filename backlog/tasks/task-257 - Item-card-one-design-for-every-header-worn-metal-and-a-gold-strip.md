---
id: TASK-257
title: 'Item card: one design for every header, worn metal and a gold strip'
status: In Progress
assignee: []
created_date: '2026-12-29T22:12:44Z'
updated_date: '2026-12-29T22:32:01Z'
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

Design B chosen by the user on a mockup: a plate of worn metal closed by a gold strip at the bottom, the title in the title font. The band of the copies says "Copies" / « Exemplaires » instead of the name of the item, with the number on the right. The first band shows the portrait of the class of the owner, then one line each for the item, the owner, the place and the size, and the archive folder on its own line.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every header of the item card has the same design: worn metal, gold strip at the bottom, title in the title font
- [ ] #2 The first band has the title chosen by the user. No information of today is lost (owner, class, place, size, archive folder), for a screen reader too
- [ ] #3 The block of the copies of a unique or of a runeword is titled Copies / Exemplaires, with the number on the right. The block of a set keeps the name of the set
- [ ] #4 The five pages that show an item card have the new design, docked and floating, with the buttons fold, pin and close, folded or not
- [ ] #5 A long name of owner or of folder never goes over the buttons nor out of the card, at the narrowest width of the card
- [ ] #6 The design is the one chosen by the user on the mockup, compared on a screenshot shown to the user
- [ ] #7 The favourite lists of a card are lines with a star, the name that opens the list and its number of items
- [ ] #8 The card of the Items tab of a character sheet shows no portrait
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | `ItemRecord.ownerClassId`: the class identifier of the owner, null for a shared stash. Contract, golden files, `data-model.md` | 5b3332fce / 5fae8d1bc | GATES OK, 4148 tests | done |
| 1 | 2 | frontend-developer | One header design (worn metal, gold strip) for the favourites, the copies and the set. Title "Copies" with its number | dfbe4608d | 4743 tests, 100 %, build OK | done |
| 2 | 3 | frontend-developer | First band: portrait, Item, Owner, Location, Size in inventory, then the folder on its own line. Shared stash, buttons, folded card, narrow card | | | in progress |
| 2 | 4 | frontend-developer | Favourite lists in lines: a star, the name of the list, its number of items on the right | dfbe4608d | the same run | done |
| 3 | 5 | orchestrator | Mockup kept in `doc/design/item-card-mockup/`, user guide, its pictures and its PDF | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-29 | Design B: a plate of worn metal closed by a gold strip, the title in the title font | user |
| 2026-12-29 | The band of the copies says "Copies" / « Exemplaires », with the number on the right | user |
| 2026-12-29 | Release 1.10, in parallel with TASK-256 | user |
| 2026-12-29 | First band: the portrait of the class on the left, then the lines "Item: name", "Owner: name (class)", "Location: place", "Size in inventory: size", as simple lines. The archive folder comes on its own line, as a badge with the name of the folder | user |
| 2026-12-29 | The name of the item stays under its picture too, as in the game | user |
| 2026-12-29 | For an item of a shared stash, the drawing of a chest replaces the portrait | orchestrator, told to the user |
| 2026-12-29 | The backend sends the class identifier of the owner (`ownerClassId`): the front end never recognises a class by its text | orchestrator (rule of CLAUDE.md) |
| 2026-12-29 | On the Items tab of a character sheet, the card shows no portrait: the page is already the one of the character | user |
| 2026-12-29 | Favourite lists, design F1: one line per list, like the copies, with a star, the name that opens the list, and the number of items of the list on the right | user |
<!-- SECTION:NOTES:END -->
