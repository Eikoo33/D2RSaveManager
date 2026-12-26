---
id: TASK-205
title: >-
  Character sheet: cast skills that last (Battle Orders, Shout, armours, shapes,
  Fade, Oak Sage) in the statistics
status: To Do
assignee: []
created_date: '2026-12-26T18:10:06Z'
labels:
  - backend
  - frontend
  - docs
dependencies: []
type: feature
ordinal: 213000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The character sheet counts the passive skills and the auras (Backlog task TASK-27). The skills a character casts and that last a while are left out of it: Battle Orders, Shout, Battle Command, Frozen / Shiver / Chilling Armor, Werewolf, Werebear, Fade, Burst of Speed, Holy Shield, Oak Sage and the like. In skills.txt they have aurastat columns and a duration (auralencalc), without aura = 1. The user decided on 2026-12-26 to keep them out of TASK-27 and to record them here. Open points to ask when the task is launched: which skills, how the user says a skill is active (boxes to tick beside the aura choice), whether Battle Command raises the levels of the Skills tab.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The user can say which cast skills are active on the sheet of a character
- [ ] #2 An active cast skill changes the values it gives in the game, with a line in the detail of each value
- [ ] #3 The rules are written in business-rules.md with their source, and marked to check when no capture confirms them
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
