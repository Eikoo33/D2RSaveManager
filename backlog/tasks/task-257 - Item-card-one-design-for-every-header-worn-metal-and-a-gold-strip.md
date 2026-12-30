---
id: TASK-257
title: 'Item card: one design for every header, worn metal and a gold strip'
status: Done
assignee: []
created_date: '2026-12-29T22:12:44Z'
updated_date: '2026-12-29T23:12:30Z'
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
- [x] #1 Every header of the item card has the same design: worn metal, gold strip at the bottom, title in the title font
- [x] #2 The first band has the title chosen by the user. No information of today is lost (owner, class, place, size, archive folder), for a screen reader too
- [x] #3 The block of the copies of a unique or of a runeword is titled Copies / Exemplaires, with the number on the right. The block of a set keeps the name of the set
- [x] #4 The five pages that show an item card have the new design, docked and floating, with the buttons fold, pin and close, folded or not
- [x] #5 A long name of owner or of folder never goes over the buttons nor out of the card, at the narrowest width of the card
- [x] #6 The design is the one chosen by the user on the mockup, compared on a screenshot shown to the user
- [x] #7 The favourite lists of a card are lines with a star, the name that opens the list and its number of items
- [x] #8 The card of the Items tab of a character sheet shows no portrait
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | `ItemRecord.ownerClassId`: the class identifier of the owner, null for a shared stash. Contract, golden files, `data-model.md` | 5b3332fce / 5fae8d1bc | GATES OK, 4148 tests | done |
| 1 | 2 | frontend-developer | One header design (worn metal, gold strip) for the favourites, the copies and the set. Title "Copies" with its number | dfbe4608d | 4743 tests, 100 %, build OK | done |
| 2 | 3 | frontend-developer | First band: portrait, Item, Owner, Location, Size in inventory, then the folder on its own line. Shared stash, buttons, folded card, narrow card | a1a5f0c0c | 4761 tests, 100 %, build OK | done |
| 2 | 4 | frontend-developer | Favourite lists in lines: a star, the name of the list, its number of items on the right | dfbe4608d | the same run as 2 | done |
| 3 | 5 | frontend-developer | Long archive folder names cut by an ellipsis wherever the badge is shown. Unused style rule removed | 967e7202d | 4766 tests, 100 %, build OK | done |
| 3 | 6 | orchestrator, doc-reviewer | Mockup kept in `doc/design/item-card-mockup/`, documents reviewed, user guide, its pictures and its PDF | 6d5cc6627, 94c286932, 4934abe56 | documents only | done |
| 4 | 7 | orchestrator | Merge into main | e40994958 | front 4766 tests, build OK. Rust GATES OK, 4148 tests | done |
| 4 | 8 | frontend-developer | One function for the number of items of a favourite list, reported by Groma | 22d449778 / 527f90c24 | 4768 tests, 100 %, build OK | done |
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

| 2026-12-30 | A long folder name is cut by an ellipsis everywhere, in this task | user |
| 2026-12-30 | The rule of the chips of a floating card is removed from the style sheet | user |
| 2026-12-30 | The grey of an inferior item keeps the colour of the game (contrast 4.46 on the metal) | user |
| 2026-12-30 | The buttons of a floating card stay as they are. The four variants are kept in TASK-260 | user |
| 2026-12-30 | Groma: the portrait and the count are part of the element Item card | user |
| 2026-12-30 | The number of items of a list is written by one function | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every header of the item card has one design: a plate of worn metal closed by a gold strip. The first one shows the portrait of the owner, or a chest for a shared stash, then the item, the owner, the location, the size and the archive folder. The copies are titled Copies / Exemplaires, and the favourite lists are lines with their number of items. The card of the Items tab of a character sheet has no portrait. A long folder name no longer leaves its row. Merged into main by e40994958 and 527f90c24, for release 1.10. Runners green on the merged result: Rust GATES OK (4148 tests), front 4768 tests, 100 %, build OK. Groma: 32 findings, all accepted.
<!-- SECTION:FINAL_SUMMARY:END -->
