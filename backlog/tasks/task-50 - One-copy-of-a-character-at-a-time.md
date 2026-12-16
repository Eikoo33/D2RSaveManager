---
id: TASK-50
title: One copy of a character at a time
status: To Do
assignee: []
created_date: '2026-12-16T23:05:58Z'
updated_date: '2026-12-16T23:08:04Z'
labels:
  - backend
  - frontend
milestone: m-4
dependencies: []
type: feature
ordinal: 58000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User decision (2026-12-17, while doing TASK-49): there can only be one copy of a character at a time among the saves (the active folder and the archive folders). Two copies of one character would mark every item as a duplicated identifier (TASK-49). The restore from a backup (TASK-14, EF-RST-02) and any other operation must never create a copy of a character in a folder other than the one where the character is present.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A restore puts the character back in the folder where the character is present now, and never creates a second copy in another folder
- [ ] #2 No operation of the application (restore, archive, move between folders) leaves two copies of a character with the same name in two folders
- [ ] #3 An operation that would create a second copy is refused with a message naming the folder where the character is
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
