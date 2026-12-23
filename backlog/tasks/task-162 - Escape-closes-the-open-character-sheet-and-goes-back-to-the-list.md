---
id: TASK-162
title: Escape closes the open character sheet and goes back to the list
status: To Do
assignee: []
created_date: '2026-12-23T14:15:51Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 170000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23: in the sheet of a character (Characters tab), the Escape key closes the sheet and shows the list of the characters again, like the close cross of the sheet. Escape already closes a floating card (the one focused last), a dialog and a menu: these keep the key first. Orchestrator's reading, to confirm with the user at the end: the sheet closes only when nothing else is open to close, and not while the focus is in a text field with content to clear; the sheet of the shared stash has no close cross (TASK-153) and is not concerned.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With the sheet of a character open and no floating card, dialog nor menu open, Escape closes the sheet and the list of the characters shows again, with the focus back on the row of the character
- [ ] #2 With a floating card, a dialog or a menu open, Escape closes that one first and the sheet stays; a second Escape then closes the sheet
- [ ] #3 The key is described in functional-specification.md and in ui-design.md, and tests cover the order of the closings
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
