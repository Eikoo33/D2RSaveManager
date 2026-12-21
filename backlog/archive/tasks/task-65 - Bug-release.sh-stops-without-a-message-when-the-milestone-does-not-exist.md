---
id: TASK-65
title: 'Bug: release.sh stops without a message when the milestone does not exist'
status: Done
assignee: []
created_date: '2026-12-17T18:23:40Z'
updated_date: '2026-12-17T18:45:19Z'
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
- [x] #1 check_milestone accepts a patch release X.Y.Z without milestone and prints its step
- [x] #2 A release X.Y without milestone stops with the message that names the missing milestone
- [x] #3 A release whose milestone exists behaves as before, checked without commit, tag nor push
- [x] #4 release.md still describes the behaviour of the script
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | S1 | orchestrator | release.sh: milestone_id returns 0 without a match | bdf2c27e | checked by hand: 1.5.1, 1.6, 1.4, 1.5 | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Fixed with the other defects of the review on one branch, feature/review-fixes | orchestrator |
| 2026-12-17 | Fixed in milestone_id, not in its callers | orchestrator |

| Check | Result |
|---|---|
| rust-test-runner on the merged branch: cargo xtask verify --without-mutants | GATES OK, 2426 passed, 0 failed, 1 ignored |
| frontend-test-runner on the merged content: npm run test:coverage, npm run build | 1455 tests passed, 100% lines and branches, build OK |
| User guide | no change needed: no described behaviour nor screenshot changed |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A patch release without milestone goes on and a missing milestone is named. Checked with the two functions run alone on four versions, without commit, tag nor push; release.md was already right. Merge commit on main: 6be03710. Ships in release 1.5.
<!-- SECTION:FINAL_SUMMARY:END -->
