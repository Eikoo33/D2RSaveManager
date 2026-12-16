---
id: TASK-49
title: 'Refactor: the game identifier as the item id'
status: To Do
assignee: []
created_date: '2026-12-16T20:12:37Z'
labels:
  - backend
  - frontend
milestone: m-4
dependencies: []
type: refactor
ordinal: 57000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User decision (2026-12-16, while preparing the favourite lists, TASK-26): the item id exchanged between the front end and the backend becomes the identifier the game gives a complete item when it is created (32 bits, never changed), instead of `<owner>#<number of the item in its file>`, which changes when the file is rewritten. Compact items (the 109 bases with `compactsave` = 1 of `misc.txt`: runes, gems, potions, elixir, scrolls, quest items, gold, torch, ear) have no such identifier: they keep the id `<file>#<rank>` and no longer leave their file. A complete item without identifier does not occur in offline play (user, 2026-12-16).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An item with a game identifier has the id of its identifier in hexadecimal (e.g. 1a2b3c4d), the same wherever the item is
- [ ] #2 When two items share a game identifier (duplicated item), each copy has the id <file>#<identifier> and is marked as a duplicated identifier in the interface
- [ ] #3 A compact item keeps the id <file>#<rank>
- [ ] #4 A compact item moves only inside its own file: between the inventory, the personal stash and the cube of its character, or between the tabs of its shared stash; any other destination is refused with a message
- [ ] #5 A compact item has no buffer button and cannot be put in the buffer
- [ ] #6 Every item route (lists, sheets, search, move, preview, buffer) takes and returns the new id; contract, golden files and documentation updated
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
