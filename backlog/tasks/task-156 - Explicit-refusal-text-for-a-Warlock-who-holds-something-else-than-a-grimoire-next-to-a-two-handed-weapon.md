---
id: TASK-156
title: >-
  Explicit refusal text for a Warlock who holds something else than a grimoire
  next to a two-handed weapon
status: To Do
assignee: []
created_date: '2026-12-23T12:14:06Z'
labels:
  - backend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 164000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23, follow-up of TASK-154. Today a Warlock who tries to wear a shield (or anything that is not a grimoire) next to a two-handed weapon, or a two-handed weapon next to a shield, gets the general text 'A two-handed weapon needs the other hand free'. The rule must be written explicitly. Texts decided by the user (dialog of 2026-12-23), the same in both directions: en 'With a two-handed weapon, a Warlock can only hold a grimoire in the other hand.' fr 'Avec une arme à deux mains, un démoniste ne peut tenir qu'un grimoire dans l'autre main.'
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A Warlock who tries to wear a shield in the other hand of a two-handed weapon gets the new text, in English and in French
- [ ] #2 A Warlock who tries to wear a two-handed weapon next to a shield gets the same text
- [ ] #3 The other classes, and a Warlock with a bow or a crossbow, keep the existing text
- [ ] #4 The refusal is logged at INFO like the other refusals of the item move, and documented (business-rules.md, rules-implementation.md, functional-specification.md, api.md and openapi.yaml if a code is added)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
