---
id: TASK-85
title: 'Collection: restart the collection of a game mode'
status: To Do
assignee: []
created_date: '2026-12-19T15:28:06Z'
updated_date: '2026-12-19T22:26:24Z'
labels:
  - backend
  - frontend
  - docs
dependencies:
  - TASK-25
type: enhancement
ordinal: 93000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A started collection cannot be reset from the interface: a take-over or a new collection made by mistake is undone only by deleting its file of the data folder by hand (collection/<mode>.json). Give the Collection tab a way to restart the collection of the game mode shown, behind a danger confirmation, after which the tab shows the start screen again (new collection or take-over). Asked by the user on 2026-12-19 while testing TASK-25, kept out of it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A button of the Collection tab restarts the collection of the game mode shown, only after a danger confirmation that names the mode and says the finds and their dates are lost
- [ ] #2 After a restart the tab shows the start screen of that mode, and the collections of the other modes are unchanged
- [ ] #3 The restart is refused with an error code while the collection of the mode is not started
- [ ] #4 The restart is logged at INFO in the collection category, and a failed write at ERROR
- [ ] #5 The confirmation of the start no longer says a started collection cannot be reset
- [ ] #6 api.md, openapi.yaml, golden files, business-rules.md, functional-specification.md, frontend.md, ui-design.md and the user guide describe the restart
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-19 | Merged into TASK-86 (global collection and dated collections): the reset becomes the deletion of the dated collection, and the acceptance criteria of this task are taken over there. Archived without development | user |
<!-- SECTION:NOTES:END -->
