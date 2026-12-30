---
id: TASK-268
title: 'Transfer: the cross of a refused drop goes out of its frame'
status: In Progress
assignee: []
created_date: '2026-12-30T13:13:43Z'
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
- [ ] #1 The button of the cross stays inside the frame, with a reason on one line, on several lines, and with a list of warnings, in French and in English
- [ ] #2 The cross is red, in the colour of the text of the refusal, at rest and on hover
- [ ] #3 The text never goes under the cross, in a narrow window either
- [ ] #4 The tooltip, the accessible name and the action of the button do not change
- [ ] #5 The result is shown to the user on a picture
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
| 1 | 1 | frontend-developer | The place and the colour of the cross, tests, documents, picture | | | in progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The cross in red | user |
| 2026-12-30 | In release 1.10 | orchestrator, told to the user |
<!-- SECTION:NOTES:END -->
