---
id: TASK-157
title: Selected location shown with a vertical gold bar, as in the mockup
status: Done
assignee: []
created_date: '2026-12-23T13:02:13Z'
updated_date: '2026-12-23T13:09:21Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 165000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23, with a crop of the mockup (doc/design/character-sheet-mockup/archived.png): in the Locations window of the Characters tab, the selected location (Retired in the crop) has a vertical gold bar on its left edge and a lighter background. The application only shows the background. Expected: the same bar on the selected location, as the selected row of the characters list already has. The developer lists the other selection lists of the application and says which ones have the bar and which do not, without changing them (to show to the user).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The selected location of the Locations window has a vertical gold bar on its left edge, for a folder and for the fixed locations
- [x] #2 The bar does not move the text of the row: selected and unselected rows keep the same alignment
- [x] #3 The look is described in ui-design.md and a test guards it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer, doc-reviewer | Gold bar of 2 px on the selected entry of `FolderSidebar` (left border and inner shadow, not on a drop target), guard test, ui-design.md | aa583f10, docs commit after the review | PASS on aa583f10: 3655 tests in 153 files, 100% lines and branches, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The selected location gets the vertical gold bar of the mockup | user |
| 2026-12-23 | Same colour and width as the open row of the characters list (2 px, `--gold`); no shared rule exists, none created | developer, accepted by the orchestrator |
| 2026-12-23 | Other lists left as they are; to ask the user: the favourite lists have no bar, and the bar is 3 px on items and in the star menu, 2 px elsewhere | orchestrator |

Checks: screenshot of the Locations window with Mules selected (bar visible, text not moved); backend not touched; user guide screenshots left to TASK-147; doc_links 0 problems; groma lint after the merge reported with TASK-129 (its two duplicates are being fixed).

Definition of Done 3 is left unchecked: the screenshots of the user guide that show the Locations window and its PDF are redone once by TASK-147, after the layout tasks. Groma after the merge: 31 findings, 29 accepted, 2 new, 1 stale line, all three from TASK-129 and being fixed on its follow-up branch; none from this task.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The selected location of the Locations window shows a vertical gold bar, as in the mockup. Merge commit 7480953e on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
