---
id: TASK-107
title: Readability and journey review of the Collection tab
status: In Progress
assignee: []
created_date: '2026-12-21T11:28:28Z'
updated_date: '2026-12-21T15:32:44Z'
labels:
  - frontend
milestone: m-11
dependencies:
  - TASK-105
type: enhancement
ordinal: 115000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The review of the Characters tab (TASK-34) was a trial of its format, kept by the user on 2026-12-21: a static mockup of the tab in the graphic base of TASK-104, numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. The user asked for the same review of every other tab, one tab at a time, once the Characters tab is done (TASK-105). This task is the review of the Collection tab.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A static mockup of the Collection tab in the graphic base is shown to the user at 1440 px and at 1100 px, outside git
- [ ] #2 The findings on the readability and the journeys of the tab are numbered, each with what the screen shows today and a proposal
- [ ] #3 The user decided each finding, and each decision is in the notes of this task
- [ ] #4 The decisions kept are Backlog tasks of their own, with their acceptance criteria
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
| 2026-12-21 | The review starts before TASK-105 and TASK-104 are done, in parallel with the reviews of the other tabs: the mockup uses the style sheets of mockup E kept in doc/design/characters-tab-mockup/ | user |
<!-- SECTION:NOTES:END -->
