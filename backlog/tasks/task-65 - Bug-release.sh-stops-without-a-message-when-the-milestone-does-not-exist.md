---
id: TASK-65
title: 'Bug: release.sh stops without a message when the milestone does not exist'
status: In Progress
assignee: []
created_date: '2026-12-17T18:23:40Z'
updated_date: '2026-12-17T18:24:37Z'
labels:
  - installer
milestone: m-4
dependencies: []
references:
  - release.sh
  - doc/development/release.md
priority: medium
type: bug
ordinal: 73000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the code review of 1.4..main on 2026-12-17 (read in the code, not reproduced in the application). In `release.sh`, `milestone_id` ends on a failed test when no milestone file matches, so under `set -e` the assignment in `check_milestone` (line 164) ends the script with code 1 and no message. The two cases written just after it are never reached: a patch release X.Y.Z without milestone, which is allowed, and the message for a missing milestone. The same shell pattern was run alone and exits with code 1.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 check_milestone accepts a patch release X.Y.Z without milestone and prints its step
- [ ] #2 A release X.Y without milestone stops with the message that names the missing milestone
- [ ] #3 A release whose milestone exists behaves as before, checked without commit, tag nor push
- [ ] #4 release.md still describes the behaviour of the script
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
| 1 | S1 | orchestrator | release.sh: milestone_id returns 0 without a match | | | In progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Fixed with the other defects of the review on one branch, feature/review-fixes | orchestrator |
| 2026-12-17 | Fixed in milestone_id, not in its callers | orchestrator |
<!-- SECTION:NOTES:END -->
