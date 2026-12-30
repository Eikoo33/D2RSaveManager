---
id: TASK-270
title: 'Transfer: the gold mark of an item goes away with its card'
status: In Progress
assignee: []
created_date: '2026-12-30T15:52:48Z'
labels:
  - frontend
milestone: m-15
dependencies: []
priority: medium
type: enhancement
ordinal: 278000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the Transfer tab, a card closes by itself 0.5 second after the mouse leaves its item and the card. Its item keeps the gold mark of the item shown. The user wants the mark to go away with the card (2026-12-30), on the items of the grids and on the tiles of the favourites and of the buffer.

The mark was kept on purpose: `left` in `useHoverCards` (`frontend/src/hoverCards.ts`). Both sub-tabs use this module.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In Move, an item of a grid or of the equipment loses its gold mark when its card closes by itself, 0.5 second after the mouse has left both
- [ ] #2 The tiles of the buffer and of the favourites, and the rows of the Favourites sub-tab, do the same
- [ ] #3 An item keeps its mark while its card is open: pinned, hovered, or with the keyboard focus
- [ ] #4 The gold and the tick of an item picked for a move, or ticked for the buffer, do not change
- [ ] #5 The documents no longer say that the mark stays after the closing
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
| 1 | 1 | frontend-developer | The mark goes away with the card, tests, documents | | | in progress |
| 2 | 2 | runner, doc-reviewer, orchestrator | Check, wording, test figures, guide if needed, merge, Groma | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The mark goes away with the card, on the grids, the favourites and the buffer | user |
| 2026-12-30 | The Favourites sub-tab follows the same rule, since it shares the cards of Move. In release 1.10 | orchestrator, told to the user |
<!-- SECTION:NOTES:END -->
