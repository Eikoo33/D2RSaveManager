---
id: TASK-212
title: 'Front end: components sorted into sub-folders by screen'
status: To Do
assignee: []
created_date: '2026-12-27T12:01:40Z'
updated_date: '2026-12-27T12:03:46Z'
labels:
  - frontend
milestone: m-12
dependencies:
  - TASK-27
type: refactor
ordinal: 220000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The folder frontend/src/components holds 151 components (274 files with their tests) at one level. The user finds it too crowded (2026-12-27) and wants them sorted into sub-folders.

Decisions of the user (2026-12-27):
- sorted by screen: one sub-folder per part of the application (character sheet, stash, Collection, item search, backups, settings, overlay...);
- done on main right after the aura branch of 1.9 (TASK-27) is merged, before the release 1.9; main is then merged once into feature/overlay.

Open points, asked when the task is launched:
- where the components shared by several screens go (proposal of the orchestrator: a sub-folder common/ for a component used by at least two screens);
- the list 'file -> folder' is shown to the user and approved before any move.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The user has approved the list 'file -> folder' before any move
- [ ] #2 No component, test or style file stays at the root of frontend/src/components unless the approved list says so
- [ ] #3 Each test file sits beside its component, and every import is updated
- [ ] #4 No behaviour changes: the front tests keep their count and pass, the coverage gate has no gap, the build shows no chunk warning
- [ ] #5 frontend.md, architecture.md, the procedures and CLAUDE.md name the new paths (checked with grep on the moved names)
- [ ] #6 main is merged into feature/overlay after the move, with the overlay components in their folder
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
|---|---|---|
| 2026-12-27 | Components sorted by screen, one sub-folder per part of the application | user |
| 2026-12-27 | Done on main right after TASK-27 is merged, before the release 1.9; main merged once into feature/overlay afterwards | user |
| 2026-12-27 | A component used by at least two screens goes into a sub-folder common/; a component used by one screen stays in the folder of that screen | orchestrator, approved by the user |
<!-- SECTION:NOTES:END -->
