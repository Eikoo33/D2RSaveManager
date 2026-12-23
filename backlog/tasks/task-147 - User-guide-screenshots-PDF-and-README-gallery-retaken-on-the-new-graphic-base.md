---
id: TASK-147
title: User guide screenshots, PDF and README gallery retaken on the new graphic base
status: In Progress
assignee: []
created_date: '2026-12-22T14:57:58Z'
updated_date: '2026-12-23T18:02:51Z'
labels:
  - docs
  - frontend
milestone: m-11
dependencies:
  - TASK-104
type: docs
ordinal: 155000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The graphic base (TASK-104) and the layouts of the tabs (TASK-105 and the following layout tasks) change every screen. The screenshots of the user guide, its PDF and the README gallery are retaken once, after the layouts, before release 1.8 (user decision of 2026-12-22: this criterion left TASK-104).

Also to bring in line: lines 58, 62 and 78 of doc/functional/user-guide.md still say 'on the right' for the card column, which goes under the tab in a narrow window.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every screenshot of doc/functional/images/user-guide/ is retaken on the reference saves, English interface, neutral paths, following the procedure of development.md
- [ ] #2 The text of the user guide matches the screens: no passage places the card column on the right without saying it goes under the tab in a narrow window
- [ ] #3 frontend/public/user-guide.pdf is regenerated with npm run user-guide:pdf and committed
- [ ] #4 The README gallery shows the new thumbnails, three per row, each a link to the full image
- [ ] #5 The text of the user guide describes the ten layouts delivered by TASK-105, 117, 118, 119, 121, 122, 128, 129, 130 and 131 (their own user-guide criterion moved here)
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
| 2026-12-22 | The layout tasks do not touch the user guide: its text, screenshots and PDF are all brought in line here, once the screens no longer move | user |
<!-- SECTION:NOTES:END -->
