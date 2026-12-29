---
id: TASK-253
title: 'Warmth: only the invested points count in the mana regeneration'
status: Done
assignee: []
created_date: '2026-12-29T20:17:07Z'
updated_date: '2026-12-29T22:02:39Z'
labels:
  - backend
  - docs
milestone: m-15
dependencies: []
type: bug
ordinal: 261000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The sheet gives the mana regeneration of a Sorceress with the full level of Warmth. The game counts her invested points only. Two captures of the screen Advanced Stats: Ilda has 1 point, items 45 %, the game shows 75 %. Azula has 5 points of 11 levels, items 7 %, the game shows 85 % (30 + 4 x 12 + 7), the application 157 % (check 70 of TASK-226, 2026-12-29). The three masteries count their full level.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The line Regenerate Mana gives 85 % for Azula and 75 % for Ilda, set I
- [x] #2 The three masteries and the other passive skills keep their full level
- [x] #3 The detail of the line shows the level that counts for Warmth
- [x] #4 business-rules.md gives the rule with its two captures, and the limitation is removed from the user guide and its PDF
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Warmth counts the invested points only, not the levels of the items. Regenerate Mana gives 85 % for Azula and 75 % for Ilda, as the game. The limitation is removed from the user guide.

Checks on the merged code: cargo xtask verify --without-mutants GATES OK (4148 tests: 3299 unit, 796 integration, 53 golden), npm run test:coverage (4730 tests, 100 % of lines and branches), npm run build. groma scan and lint: no new finding. Merged into main by e06d03d27, for release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
