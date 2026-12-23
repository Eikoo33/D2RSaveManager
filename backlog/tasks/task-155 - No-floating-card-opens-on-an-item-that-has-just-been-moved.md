---
id: TASK-155
title: No floating card opens on an item that has just been moved
status: To Do
assignee: []
created_date: '2026-12-23T12:12:39Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 163000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23: when an item is moved, its floating card must not open at the arrival. Today the card opens on hover (hover() of MoveView.vue calls open of useFloatingCards), so after a drop the pointer rests on the moved item and its card opens. Expected: after a move, no card opens on the moved item until the pointer leaves it and comes back, or the user clicks it. Scope: every place where an item is moved by a drag or a button and the card opens on hover (Transfer panels and buffer, character sheet). Open points to ask at the start: none known; default taken by the orchestrator: the card opens again at the next entry of the pointer. To start after TASK-129 is merged (same files).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After an item is dropped at its place in the Transfer tab, no floating card opens on it while the pointer stays on it
- [ ] #2 The card of the moved item opens again when the pointer leaves the item and comes back, or on a click
- [ ] #3 The same holds for a move into or out of the buffer and for a move made from the character sheet
- [ ] #4 A pinned card open before the move stays open
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
