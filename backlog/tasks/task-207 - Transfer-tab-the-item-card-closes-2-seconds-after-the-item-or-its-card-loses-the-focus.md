---
id: TASK-207
title: >-
  Transfer tab: the item card closes 2 seconds after the item or its card loses
  the focus
status: In Progress
assignee: []
created_date: '2026-12-26T18:49:41Z'
updated_date: '2026-12-26T20:49:30Z'
labels:
  - frontend
  - docs
milestone: m-12
dependencies: []
type: enhancement
ordinal: 215000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the Transfer tab, the card of an item stays open after the user leaves the item. The user asked on 2026-12-26 that the card closes by itself: when the item or its card loses the focus, the card closes after 2 seconds. Open points to ask when the task is launched: what losing the focus means (the pointer leaves both the item and its card, the keyboard focus leaves them, or both); whether coming back within the 2 seconds cancels the closing; whether it holds for the sub-tabs Move and Favourites alike, for the buffer, and for a card opened with the keyboard; whether the other tabs (character sheet, shared stash) keep their present behaviour.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the Transfer tab, the card of an item closes 2 seconds after the item and its card have lost the focus
- [ ] #2 The card stays open while the item or its card has the focus
- [ ] #3 The behaviour is written in functional-specification.md and in frontend-item-move.md
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions of 2026-12-26 (dialog with the user)

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Losing the focus means: the pointer is neither on the item nor on its card | user |
| 2026-12-26 | Coming back on the item or on its card within the 2 seconds cancels the closing. The count starts again at the next leave | user |
| 2026-12-26 | The rule holds for the sub-tabs Move and Favourites and for the buffer | user |
| 2026-12-26 | A pinned card stays open | user |
| 2026-12-26 | The item stays selected after its card closes. A click on it opens the card again | user |
| 2026-12-26 | Branch feature/transfer-card-autoclose, from main after the merge of TASK-203 | orchestrator |

| 2026-12-26 | The card opens on hover in the Transfer tab: after an automatic closing it opens again when the pointer is back on the item; a click keeps ticking the item | user |
| 2026-12-26 | The gold mark of the item stays after its card closed by itself, until another card opens | user |
| 2026-12-26 | A card opened with the keyboard stays open while the keyboard focus is on the item or in the card | orchestrator, confirmed by the user |
<!-- SECTION:NOTES:END -->
