---
id: TASK-265
title: Item cards of the Transfer tab close after half a second
status: In Progress
assignee: []
created_date: '2026-12-30T12:18:21Z'
labels:
  - frontend
milestone: m-15
dependencies: []
priority: medium
type: enhancement
ordinal: 273000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A card of the Transfer tab closes by itself 1 second after the mouse leaves its item and the card. The user finds this too long: a card left behind hides the grids for a while. A trial at 0.5 second was tried on 2026-12-30 on the reference saves, and the user chose it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In Move and in Favourites, a card closes 0.5 second after the mouse has left its item and the card
- [ ] #2 A card is still open just before 0.5 second, and stays open when the mouse comes back in time
- [ ] #3 A pinned card, and a card that holds the keyboard focus, stay open as before
- [ ] #4 The documents and the user guide no longer give 1 second for this closing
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
| 1 | 1 | frontend-developer | The delay, its tests, the documents. On the branch of TASK-264, in a commit of its own | | | in progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | 0.5 second instead of 1, after a trial | user |
| 2026-12-30 | Same branch as TASK-264, `feature/other-button-icons`: one update of the guide and one merge for both | orchestrator |
<!-- SECTION:NOTES:END -->
