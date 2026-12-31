---
id: TASK-206
title: >-
  Character sheet: a box for the skill effects that are not a number of the
  sheet
status: Done
assignee: []
created_date: '2026-12-26T18:10:20Z'
updated_date: '2026-12-31T14:56:17Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-15
dependencies: []
type: feature
ordinal: 214000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Some passive skills give an effect that the character sheet has no line for: Critical Strike, Dodge, Avoid, Evade, Pierce, the critical chance of the weapon masteries, Weapon Block. Backlog task TASK-27 leaves them out. The user asked on 2026-12-26 for a later task that shows them in another box of the sheet. Open points to ask when the task is launched: where the box goes, which effects, whether item bonuses of the same kind join them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The sheet shows a box with the effects of the passive skills that have no line elsewhere, each with its value at the level of the skill
- [ ] #2 The box is absent when the character has no such skill
- [ ] #3 The rules are written in business-rules.md with their source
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
Covered by TASK-219.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Closed on the user's decision (2026-12-28): TASK-219 covers it. The group Passive skills of the advanced statistics shows these effects, with the bonuses of the items of the same kind. Its commits and its release (1.10) are those of TASK-219.
<!-- SECTION:FINAL_SUMMARY:END -->
