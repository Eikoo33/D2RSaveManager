---
id: TASK-176
title: >-
  Character sheet, Items tab: the arrows go on from the place whose title was
  clicked
status: In Progress
assignee: []
created_date: '2026-12-23T18:45:47Z'
updated_date: '2026-12-23T18:45:56Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 184000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of TASK-171 (user decision 2026-12-23). In the Items tab of a sheet (SheetItems), a click on the title of a place (Equipment, Inventory...) with no item chosen makes the arrows start again from the top of the list. Same rule as the general Items tab: the arrows go on from that place.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a click that opens or closes a place, with nothing selected, an arrow goes on from that place, not from the top of the list (down: its first item when open, the row after it when closed; up: the row before it)
- [ ] #2 The sheets of a character and of a stash both follow the rule
- [ ] #3 functional-specification.md and frontend.md describe it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
