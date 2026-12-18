---
id: TASK-33
title: Minimum height of the item list of a sheet
status: In Progress
assignee: []
created_date: '2026-12-16T19:02:00Z'
updated_date: '2026-12-18T10:16:34Z'
labels:
  - frontend
milestone: m-9
dependencies: []
modified_files:
  - frontend/src/style.css
  - doc/technical/ui-design.md
  - doc/technical/ui-design-character-sheet.md
  - doc/technical/frontend.md
  - doc/technical/frontend-character-sheet.md
type: task
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user's opinion on --list-min-height (200 px) of the item list of a sheet in a small window; not a game check, listed with the open points of the character statistics.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The user has given their opinion and the value is kept or changed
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer (own worktree) | --list-min-height of style.css from 200 px to 300 px; no test pins a CSS value, none invented | 603c38b6 / not merged | frontend-test-runner on 5b04d2f8: 82 files, 1456 tests, coverage gate without gap, build without error | done |
| 1 | 2 | orchestrator | Documents: ui-design.md (3 places), ui-design-character-sheet.md, frontend.md, frontend-character-sheet.md | 7777bc51 / not merged | - | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The minimum height of the item list of a sheet becomes 300 px (it was 200 px), chosen on screenshots of the stash sheet at a 900 px window and of the character sheet at a 500 px window, with 120, 200 and 300 px | user |
| 2026-12-18 | Release 1.6 | orchestrator, to confirm by the user |
<!-- SECTION:NOTES:END -->
