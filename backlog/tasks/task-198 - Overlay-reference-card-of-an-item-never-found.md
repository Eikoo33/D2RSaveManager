---
id: TASK-198
title: 'Overlay: reference card of an item never found'
status: In Progress
assignee: []
created_date: '2026-12-26T17:13:27Z'
updated_date: '2026-12-27T08:31:00Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-13
dependencies: []
type: feature
ordinal: 206000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's decision (2026-12-26, questions of TASK-181): the reference card leaves TASK-181 and becomes this task. It shows an item of the catalogue that the user does not own, described from the game tables with the range of each variable value. It opens from the never-found line of the overlay and from a missing tile of the Collection tab of the application. Runewords have no reference card (user decision). Open points, to ask when the task is launched: the level used for the per-level values (99 or the level of a character), what is shown for a row whose property codes the tables do not know (known lines with a note, or no card), the application screen of each rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 From a never-found line of the overlay, a card shows the item with the range of each variable value
- [ ] #2 From a missing tile of the Collection tab, the same card opens in the application
- [ ] #3 A fixed value is shown as the game writes it, a variable value with its minimum and its maximum
- [ ] #4 business-rules.md gives the rule of the description from the tables, with its sources, and functional-specification.md the requirement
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
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | Launched with TASK-201, after wave 3 | user |
| 2026-12-27 | A value per level is written as its rule alone, without a level ("+1.25 to Life per level"): no level is chosen | user |
| 2026-12-27 | A row with a property code the tables do not know: the card shows the known lines, and a note says that a property could not be described | user |
<!-- SECTION:NOTES:END -->
