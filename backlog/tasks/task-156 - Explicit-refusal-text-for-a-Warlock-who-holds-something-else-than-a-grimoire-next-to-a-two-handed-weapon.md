---
id: TASK-156
title: >-
  Explicit refusal text for a Warlock who holds something else than a grimoire
  next to a two-handed weapon
status: Done
assignee: []
created_date: '2026-12-23T12:14:06Z'
updated_date: '2026-12-23T13:16:48Z'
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
- [x] #1 A Warlock who tries to wear a shield in the other hand of a two-handed weapon gets the new text, in English and in French
- [x] #2 A Warlock who tries to wear a two-handed weapon next to a shield gets the same text
- [x] #3 The other classes, and a Warlock with a bow or a crossbow, keep the existing text
- [x] #4 The refusal is logged at INFO like the other refusals of the item move, and documented (business-rules.md, rules-implementation.md, functional-specification.md, api.md and openapi.yaml if a code is added)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | Refusal `EquipRefusal::OnlyAGrimoire` and its text (en, fr), in both directions; tests of each case | 84137d16, a542a92a | GATES OK on a542a92a: 3359 passed, 2 ignored | Done |
| 1 | review | doc-reviewer (4), rust-developer | Wording of four documents, facts corrected; the messages leave business-rules.md for the specification | a6023617, 17c1b460 | doc_links: 0 problems | Done |
| 2 | 2 | rust-developer | With Move to, `first_free_slot` keeps a rule refusal met on a free slot over the taken slot, for every class and for the mercenary | cf70df2d, 4d94e45e | developer: GATES OK, 3366 passed | Done |
| 2 | merge | rust-developer | main merged into the branch (Favourites, character sheet) | 43a44496 | GATES OK on 43a44496: 3372 passed, 0 failed, 2 ignored; the two openapi.yaml identical | Done |
| 2 | review | doc-reviewer (4), rust-developer | Second review of the wording, facts corrected, main merged again (front end only) | ad6cfd01, eb4c4a76, 6265fee5 | backend identical to 43a44496; front end identical to main (3655 tests, PASS on aa583f10) | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Text: "With a two-handed weapon, a Warlock can only hold a grimoire in the other hand." / « Avec une arme à deux mains, un démoniste ne peut tenir qu'un grimoire dans l'autre main. » | user |
| 2026-12-23 | The same text in both directions (shield first or weapon first) | user |
| 2026-12-23 | With Move to, when a hand is free but refused by a rule, the message of that rule is shown, for every class | user |
| 2026-12-23 | No new API code: every equipment refusal shares `EQUIP_REFUSED`; the front end needs nothing | developer, accepted by the orchestrator |
| 2026-12-23 | A Warlock with a two-handed weapon and another weapon (one-handed, bow, crossbow) reads the new text; a bow or a crossbow keeps the general text; arrows and bolts keep the text of the quivers | developer, accepted by the orchestrator, told to the user |
| 2026-12-23 | Criterion 4: the general line "Move refused (EQUIP_REFUSED)" carries the name of the refusal; no line of its own, no change of configuration.md | developer, accepted by the orchestrator |

Changed behaviour with Move to (free hand refused by a rule)

| Case | Before | After |
|---|---|---|
| Warlock, staff, shield | This slot already holds an item. | the new text |
| Other classes, two-handed weapon, shield | This slot already holds an item. | the general text of the two hands |
| Second weapon for a class that holds one | This slot already holds an item. | the text of the two weapons |
| Wrong quiver | This slot already holds an item. | the text of the quivers |
| Barbarian mercenary, two-handed sword, second sword | This slot already holds an item. | the general text of the two hands |

Checks: not tried in the running application; no end-to-end test from the move to the text for this case (the refusal is tested in d2r-core, its text by `a_refused_equipment_says_why`); in-diff mutants of increment 1: 12 of 12 caught; of increment 2: 2 found, both unviable. Definition of Done 3 left unchecked: no screen of the user guide shows this text; the guide is reviewed by TASK-147. Groma after the merge: 31 findings, 29 accepted, 2 new, 1 stale lines (the 2 new and the stale line come from TASK-129, being fixed).

Documents modified: business-rules.md, functional-specification.md (RG-DEP-06), rules-implementation.md, api.md, openapi.yaml, architecture.md, new-class-or-skills.md, new-item-location.md, testing.md.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A Warlock who tries anything but a grimoire next to a two-handed weapon reads an explicit text, in both directions. With Move to, a free hand refused by a rule gives the message of that rule, for every class. Merge commit c4f807e4 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
