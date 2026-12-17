---
id: TASK-56
title: 'Bug: favourite lists box shown on the read-only sheet of a backup'
status: In Progress
assignee: []
created_date: '2026-12-17T17:59:36Z'
updated_date: '2026-12-17T18:24:36Z'
labels:
  - frontend
milestone: m-4
dependencies: []
type: bug
ordinal: 64000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the documentation audit (TASK-52). frontend/src/components/CharacterDetail.vue (around line 660) shows <ItemFavouriteLists> without checking readOnly: on the read-only sheet of a backed-up character (Backups tab), an item whose game identifier is also in a current favourite list shows the '★ Favourite lists' box, while EF-RST-02 says that sheet carries no favourite mark. User decision (2026-12-17): hide it there. Check on screen first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A Vitest test shows the box on the read-only backup sheet before the fix
- [ ] #2 The ★ Favourite lists box is not shown on a read-only sheet; it still shows on the live character and stash sheets
- [ ] #3 EF-RST-02 and frontend.md state it
- [ ] #4 npm run test:coverage and npm run build are green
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
| 1 | F2 | frontend-developer | CharacterDetail.vue: favourite lists box hidden when the sheet is read-only | | | In progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Fixed with the other defects of the review on one branch, feature/review-fixes | orchestrator |
| 2026-12-17 | Hidden by a condition on readOnly where the box is placed, the component unchanged | orchestrator |
<!-- SECTION:NOTES:END -->
