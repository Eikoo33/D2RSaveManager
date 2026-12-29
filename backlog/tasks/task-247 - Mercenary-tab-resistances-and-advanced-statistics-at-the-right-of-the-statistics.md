---
id: TASK-247
title: >-
  Mercenary tab: resistances and advanced statistics at the right of the
  statistics
status: In Progress
assignee: []
created_date: '2026-12-29T18:19:59Z'
updated_date: '2026-12-29T18:47:46Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: enhancement
ordinal: 255000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On the Character tab, a wide window shows the resistances and the advanced statistics at the right of the main statistics. On the Mercenary tab they are always on a second row, under the doll and the statistics, with empty room at the right. The user asks for the same layout as the Character tab (2026-12-29).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In a wide window, the resistances then the advanced statistics stand at the right of the statistics of the mercenary, as on the Character tab
- [ ] #2 When the room is too small, they go under the doll and the statistics, as today
- [ ] #3 Both tabs take their layout from the same rules
- [ ] #4 The Character tab does not change, and the auras of the side window keep their place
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | shared layout, documents | | | in progress |
| 2 | 2 | orchestrator | runner, picture `mercenary-sheet.png` and PDF of the guide, merge | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | same layout as the Character tab | user |

| 2026-12-29 | merge into `main` accepted once everything is green | user |
<!-- SECTION:NOTES:END -->
