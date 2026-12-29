---
id: TASK-246
title: >-
  Selection bar of the items: "Unselect all" looks like the one of the
  characters
status: In Progress
assignee: []
created_date: '2026-12-29T18:17:42Z'
updated_date: '2026-12-29T18:47:46Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: enhancement
ordinal: 254000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The application has two buttons "Unselect all": one in the list of the characters, with an empty box before its label, and one in the selection bar of the items, with its label alone and tighter margins. The user asks for the same design (request with a capture, 2026-12-29).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The button of the item bar has the empty box, the size and the margins of the one of the characters, and the same look when disabled
- [ ] #2 Both buttons come from one piece of code
- [ ] #3 The buttons of the item bar have the same height
- [ ] #4 The bar still wraps without overflow on a narrow sheet and in the Transfer tab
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
| 1 | 1 | frontend-developer | shared button, documents | | | in progress |
| 2 | 2 | orchestrator | runner, pictures of the guide that show the bar, merge | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | the button of the item bar takes the design of the one of the characters | user |
| 2026-12-29 | the other buttons of the bar take the same height, so that the line stays even | orchestrator |

| 2026-12-29 | merge into `main` accepted once everything is green | user |
<!-- SECTION:NOTES:END -->
