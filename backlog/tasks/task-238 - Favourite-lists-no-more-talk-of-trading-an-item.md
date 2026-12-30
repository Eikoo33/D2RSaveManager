---
id: TASK-238
title: 'Favourite lists: no more talk of trading an item'
status: Done
assignee: []
created_date: '2026-12-29T10:22:00Z'
updated_date: '2026-12-29T12:42:43Z'
labels:
  - frontend
  - docs
milestone: m-15
dependencies: []
type: enhancement
ordinal: 246000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user plays offline. The texts of the application must not speak of trading an item (rule offline-wording.md, 2026-12-28). Some texts of the favourite lists still do.

| Place | Text today |
| --- | --- |
| interface, favourites.notFoundWhy, en | Traded, destroyed, or hidden by Settings |
| interface, favourites.notFoundWhy, fr | Échangé, détruit, ou masqué par Réglages |
| user guide, introduction of the favourite lists | those you keep for trading |
| user guide, "Not found" of an entry and the section on problems | It was traded or destroyed |
| pictures of the guide | the sample list named "Trade" |

Points to ask the user at the start: the new sentences, and the new name of the sample list. Proposal: "No longer in the saves, or hidden by Settings", and a list named "Runewords".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The points of the description are asked to the user before development
- [x] #2 No text of the interface, in English and in French, speaks of trading, selling or giving an item, names of the game excepted
- [x] #3 The user guide, its pictures and the documents follow the same rule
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
All the increments of TASK-237 to TASK-242 are gathered on the branch `feature/active-skills`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | texts en and fr, tests, user guide, documents | `28b05fd2` / `4c3be95f` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 2 | 2 | doc-reviewer | wording of the documents | `7e5226d1` / `0b10036b` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 3 | 3 | orchestrator | pictures and PDF of the guide, Groma, merge into `main` | | | in progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
**Decisions**

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | "Absent des sauvegardes, ou masqué par Réglages" / "No longer in the saves, or hidden by Settings" | user |
| 2026-12-29 | The sample list of the pictures is named "Runewords" | user |
| 2026-12-29 | Done in parallel with TASK-237 | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The favourite lists, the guide and the documents no longer speak of trading. The example list of the guide is "Runewords".

Merged into `main` by `0d2e37d5`, shipped in release 1.10. Checks: backend GATES OK, 4093 tests passed; front end 4592 tests passed, coverage without a gap, build OK. Groma scanned and curated, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
