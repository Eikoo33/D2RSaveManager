---
id: TASK-125
title: Readability and journey review of the About window
status: Done
assignee: []
created_date: '2026-12-21T17:14:50Z'
updated_date: '2026-12-21T17:57:04Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
type: enhancement
ordinal: 133000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Same review as for the tabs (TASK-106 to TASK-110), asked by the user on 2026-12-21 for the screens outside the tabs: a static mockup of the About window in the graphic base of mockup E (doc/design/characters-tab-mockup/), numbered findings on the readability and the journeys with screenshots, each finding decided by the user through the question dialog. Started in parallel with the others, before TASK-104 is done. It covers the version, the notice of a new version and the licences.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A static mockup in the graphic base is shown to the user at 1440 px and at 1100 px, outside git
- [x] #2 The findings on the readability and the journeys are numbered, each with what the screen shows today and a proposal
- [x] #3 The user decided each finding, and each decision is in the notes of this task
- [x] #4 The decisions kept are Backlog tasks of their own, with their acceptance criteria
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Findings and decisions (user, 2026-12-21, through the question dialog):

| # | Today | Decision |
| --- | --- | --- |
| 1, 2 | Once the notice is closed nothing says a newer version exists; up to date and could not check look the same | The window writes one of three states, and a dot stays on the About button while a newer version exists, even ignored. No check now action |
| 3, 4 | The cross of the notice ignores the version for good; the notice does not say which version runs; Download is a quiet link | Ignore this version as a text button, You have version X added, Download as a framed button |
| 5, 6 | Licences are a dead end; the user guide is absent; three buttons of equal weight | Two groups of links, one per line with a hint, the guide first |
| 7 | Four header buttons without words | The four buttons stay, each with a word under it (the single Help button with a menu is not kept) |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The decisions become one task, as chosen for the Items tab | orchestrator, after the user's choice for TASK-106 |
| 2026-12-21 | The mockup is kept in the repository under doc/design/, fonts shared with characters-tab-mockup, as for the tabs | user |

Definition of Done: items 1 to 4 do not apply to the review itself (no code changed).

The mockup is kept in the repository: doc/design/about-window-mockup (README, pages, screenshots, build scripts, fonts shared with characters-tab-mockup). The folder of the Windows temporary directory named above is no longer the reference.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Review of the About window and of the new version notice done: a static mockup in the graphic base of mockup E and 7 findings, decided by the user. The decisions kept are the task About window and new version notice laid out as in their mockup. No code changed, so there is no merge commit; the follow-up task is planned for release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
