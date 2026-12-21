---
id: TASK-127
title: Readability and journey review of the character sheet
status: In Progress
assignee: []
created_date: '2026-12-21T17:14:58Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
type: enhancement
ordinal: 135000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Same review as for the tabs (TASK-106 to TASK-110), asked by the user on 2026-12-21 for the screens outside the tabs: a static mockup of the character sheet in the graphic base of mockup E (doc/design/characters-tab-mockup/), numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. Started in parallel with the others, before TASK-104 is done. It covers the sheet opened from the Characters tab: equipment, grids, skills, quests, and the sheet of a shared stash. To check first: what mockup E already settles for the sheet.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A static mockup in the graphic base is shown to the user at 1440 px and at 1100 px, outside git
- [ ] #2 The findings on the readability and the journeys are numbered, each with what the screen shows today and a proposal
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
