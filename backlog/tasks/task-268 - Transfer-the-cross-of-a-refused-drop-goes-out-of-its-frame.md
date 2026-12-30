---
id: TASK-268
title: 'Transfer: the cross of a refused drop goes out of its frame'
status: Done
assignee: []
created_date: '2026-12-30T13:13:43Z'
updated_date: '2026-12-30T13:37:46Z'
labels:
  - frontend
milestone: m-15
dependencies: []
references:
  - backlog/assets/refused-drop-close-button.png
priority: medium
type: bug
ordinal: 276000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the sub-tab Move, a refused drop shows its reason in a red frame, with a cross that closes it. When the reason fits on one line, the button of the cross is taller than the frame: it hangs under it. Seen by the user on 2026-12-30, who also wants the cross in red.

![The cross hangs under the red frame](/assets/refused-drop-close-button.png)

The button (`RefusedDrop.vue`) has an absolute position, so its height does not count in the height of the frame.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The button of the cross stays inside the frame, with a reason on one line, on several lines, and with a list of warnings, in French and in English
- [x] #2 The cross is red, in the colour of the text of the refusal, at rest and on hover
- [x] #3 The text never goes under the cross, in a narrow window either
- [x] #4 The tooltip, the accessible name and the action of the button do not change
- [x] #5 The result is shown to the user on a picture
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
| 1 | 1 | frontend-developer | The place and the colour of the cross, tests, documents, picture | cf7455f08 / 5d6d05d8b | 4833 tests, 100 %, build OK | done |
| 2 | 2 | doc-reviewer, orchestrator | Wording, test figures, merge on the agreement of the user, Groma | f86c89457 / 5d6d05d8b | front 4833 tests (675 unit, 3011 component, 1147 integration), 100 % of lines and branches, build OK, on fec564f2e; Rust 4151 passed, 2 ignored (3302 unit, 796 integration, 53 golden), GATES OK without the mutations, on 8a290448a (same backend) | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The cross in red | user |
| 2026-12-30 | In release 1.10 | orchestrator, told to the user |

| 2026-12-30 | The merge is agreed, once the runner is green | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The cross that closes a refused drop stays inside the red frame, whatever the length of the reason, and it is red like the text. It no longer has an absolute position: the frame lays out the text and the button side by side, so its height counts.

The user guide does not change: its text does not describe the cross.

Checks on the merged result, the same tree as `main` at fc7e44e50: front 4833 tests (675 unit, 3011 component, 1147 integration), 100 % of lines and branches, build OK, on fec564f2e; Rust 4151 passed, 2 ignored (3302 unit, 796 integration, 53 golden), GATES OK without the mutations, on 8a290448a (same backend). Groma scan and lint: 0 new finding.

Merged by 5d6d05d8b. Ships in release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
