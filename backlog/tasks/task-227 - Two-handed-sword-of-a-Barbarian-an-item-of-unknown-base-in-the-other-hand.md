---
id: TASK-227
title: 'Two-handed sword of a Barbarian: an item of unknown base in the other hand'
status: In Progress
assignee: []
created_date: '2026-12-28T08:05:09Z'
updated_date: '2026-12-28T08:05:24Z'
labels:
  - backend
  - docs
milestone: m-12
dependencies: []
type: task
ordinal: 235000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of TASK-225 (2026-12-28). After the check in the game (Picsou, Shadowfang and a Monarch he cannot use: 92-198), the two-hand damage of a 1or2handed sword is taken only when the other hand of the weapon set holds nothing. The code counts any worn item there, even one whose base the application does not know (an item of a later version of the game). No test nor document states this case. User decision (2026-12-28): the behaviour is validated; a test pins it and business-rules.md says it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test shows that an item of unknown base worn in the other hand keeps the one-hand damage of the sword of a Barbarian
- [ ] #2 business-rules.md and rules-implementation.md state the case, as a choice of the application that no capture shows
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
| 1 | 1 | rust-developer | test of the item of unknown base in the other hand, sentence in business-rules.md and rules-implementation.md | - | - | to do |
| 2 | 2 | orchestrator | merge into main with the late wording review of TASK-224, TASK-225 and TASK-197 (branch wt/docs-review), groma scan and lint | - | - | to do |
<!-- SECTION:PLAN:END -->
