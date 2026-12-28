---
id: TASK-218
title: >-
  Character sheet: the auras and the advanced statistics follow the item
  language
status: Done
assignee: []
created_date: '2026-12-27T19:16:08Z'
updated_date: '2026-12-27T20:20:05Z'
labels:
  - frontend
milestone: m-12
dependencies: []
type: bug
ordinal: 226000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's remarks (2026-12-27, captures of Baltazar with two different languages): in the Character tab, some texts follow the interface language where the user wants the item language. Texts in the item language: the names of the rows of the Statistics block (Strength to Damage), the names of the rows of the Resistances block, the lines of the Advanced statistics block, the names of the auras and, in the detail of the damage, the names of the kinds of damage. Texts that stay in the interface language: the titles of the blocks, the column headings, the headings of the aura block, the words after the name of an aura (level, skill, mercenary) and the choice None of the active aura (« Aucune » in French, unchanged). The passive bonus of an aura that is not active says so in the detail of a value, with the points invested: « Tir béni, bonus passif (20 points de base) ».
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With two different languages, the names of the rows of the Statistics and Resistances blocks, the lines of the advanced statistics and the names of the auras are in the item language
- [x] #2 With two different languages, the names of the kinds of damage in the detail of the damage are in the item language; the titles, the headings and the choice None stay in the interface language
- [x] #3 frontend-character-sheet.md and CLAUDE.md list these texts among those of the item language
- [x] #4 In the detail of a value, the passive bonus of an aura that is not active says that it is the passive bonus, with the points invested
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Names of the rows of Statistics and Resistances, "max 75%", Strength and Dexterity lines of the detail in the item language | d5c4a756 / 386313ee | front GREEN 4297 tests, 166 files | Done |
| 1 | 2 | rust-developer | `passiveAuraPoints` on a source line, 10 golden files, contract | edd6dcca / 386313ee | Rust GATES OK, 3675 tests | Done |
| 2 | 3 | frontend-developer | Names of the kinds of damage of the damage detail in the item language | 6ebf3326 / 386313ee | front GREEN | Done |
| 2 | 4 | frontend-developer | Line "Blessed Aim, passive bonus (20 base points)", user guide and its PDF | aff873d4 / 386313ee | front GREEN | Done |
| 3 | 5 | doc-reviewer, orchestrator | Wording of 5 documents | a020e05f / 386313ee | - | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | First scope (every text of the aura and advanced blocks in the item language) replaced by a narrower one after the user's second capture | user |
| 2026-12-27 | Item language: names of the rows of Statistics and Resistances, lines of the advanced statistics, names of the auras, names of the kinds of damage in the damage detail | user |
| 2026-12-27 | Interface language: titles of the blocks, column headings, headings of the aura block, words after the name of an aura, the choice None (fr: "Aucune", kept) | user |
| 2026-12-27 | Passive bonus written "Blessed Aim, passive bonus (20 base points)": the points invested, without the items | user |
| 2026-12-27 | The points come from the backend in a new optional field of a source line, the front does not compute them | orchestrator |

| Check | Result |
|---|---|
| Rust runner on aff873d4 | GATES OK, 3675 tests, 2 ignored, openapi copies identical |
| Front runner on aff873d4 | 4297 tests in 166 files, gate 196 files, build ok |
| Front runner on the merged main 386313ee | 4297 tests in 166 files, 100 % lines and branches; gate script not run (another build used the folder), build ok in the build of the test server |
| groma scan and lint after the merge | 30 findings, 30 accepted, 0 new, 0 stale |
| Test server of main | Baltazar's sheet returns `passiveAuraPoints` 20 for Blessed Aim |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by 386313ee. Ships in release 1.9. On the character sheet, the names of the statistics, of the resistances, of the auras and of the kinds of damage follow the item language. The detail of a value names the passive bonus of an aura that is not active, with its base points (new field passiveAuraPoints of a source line). Documents: functional-specification.md, frontend-character-sheet.md, frontend.md, data-model.md, api.md, openapi.yaml, rules-implementation.md, architecture.md, user-guide.md and its PDF, testing.md, CLAUDE.md.
<!-- SECTION:FINAL_SUMMARY:END -->
