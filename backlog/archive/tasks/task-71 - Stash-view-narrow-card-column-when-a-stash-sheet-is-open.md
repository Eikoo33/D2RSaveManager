---
id: TASK-71
title: 'Stash view: narrow card column when a stash sheet is open'
status: Done
assignee: []
created_date: '2026-12-18T10:12:29Z'
updated_date: '2026-12-18T10:30:30Z'
labels:
  - frontend
milestone: m-9
dependencies: []
modified_files:
  - frontend/src/components/CharactersView.vue
  - doc/technical/ui-design.md
  - doc/technical/frontend.md
type: enhancement
ordinal: 79000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-18. On the Shared stash view of the Characters tab, the column of the stash cards keeps the width of its widest card (all its badges on one line, about 690 px at a 1440 px window) when a stash sheet is open, so the sheet only gets about 510 px and its layouts are cramped. Goal: when a stash sheet is open, the card column is 300 px wide, as the card column of the characters, and the sheet takes the rest. Without an open sheet, nothing changes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 With a stash sheet open, the column of the stash cards is 300 px wide, like the card column of the characters with a sheet open, and the sheet takes the rest of the width
- [x] #2 In that state the badges of a stash card wrap on several lines and the name of the stash stays readable in full
- [x] #3 Without an open sheet, the stash view is unchanged: one card per row, at the width of the widest card
- [x] #4 The view of the characters and the closing of the sheet are unchanged
- [x] #5 ui-design.md describes the new widths
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
- [ ] #6 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #7 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #8 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #9 groma scan and groma lint run after the merge and reported
- [ ] #10 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer (own worktree) | CharactersView.vue, CSS only: the stash-view exceptions of the has-drawer state removed, so the general 240 / 300 / rest columns apply; the name of a stash wraps inside the card when a sheet is open; no test added (happy-dom computes no layout) | e63b7946 / not merged | frontend-test-runner on d1316fbb: 82 files, 1456 tests, coverage gate without gap, build without error | done |
| 1 | 2 | orchestrator | Documents: ui-design.md (columns, cards of the Shared stash view), frontend.md; visual check on the reference saves at 1440 x 900 | d1316fbb / not merged | screenshot: card column 300 px, badges on four lines, sheet about 900 px wide | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | With a stash sheet open, the stash card column is 300 px wide, like the one of the characters | user |
| 2026-12-18 | Release 1.6 | user |
| 2026-12-18 | A long stash name wraps inside the card instead of overflowing | developer |

| Check | Result |
|---|---|
| Visual check, headless Edge, reference saves, 1440 x 900, stash sheet open | card column 300 px, badges wrapped, sheet takes the rest, item card column beside the layout |
| Long stash name | not checked on a screenshot (no reference save has one) |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
On the Shared stash view, the card column is 300 px wide when a stash sheet is open, like the one of the characters, so the sheet and its layouts get the rest of the width (about 900 px instead of 510 px at a 1440 px window).

- CharactersView.vue, CSS only: the stash-view exceptions of the has-drawer state removed; a long stash name wraps inside the card.
- Without an open sheet, nothing changes.
- Documents: ui-design.md, frontend.md; user guide: stash-sheet.png retaken and user-guide.pdf regenerated (ac4ea7f1).

Merge commit: b5f2a26f on main. Ships in release 1.6.

Checks on the merged result (main b5f2a26f): cargo xtask verify --without-mutants GATES OK (2460 passed, 0 failed, 1 ignored); npm run test:coverage (82 files, 1458 tests, no gap) and npm run build green; groma scan (1 component created, page-size, for the new module of TASK-46) and lint (0 new finding). Visual check on the reference saves at 1440 x 900 and 1440 x 1100.

Known limit: the wrapping of a long stash name was not checked on a screenshot (no reference save has one).
<!-- SECTION:FINAL_SUMMARY:END -->
