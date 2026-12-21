---
id: TASK-35
title: Thicker dotted lines on the free cells of the grids
status: In Progress
assignee: []
created_date: '2026-12-16T19:02:05Z'
updated_date: '2026-12-21T07:42:51Z'
labels:
  - frontend
milestone: m-10
dependencies: []
type: enhancement
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Request of the user with a screenshot (2026-12-21), which replaces the first idea of this task.

In the grids of a character (inventory, personal stash), the free cells are drawn in dark green with a dotted outline. The user finds these dotted lines too thin: they are to be a little thicker.

First idea, dropped (user, 2026-12-12): in the free-space strip of a mule (FreeSpacePanel, EF-MULE-02 / EF-MULE-03), each spot of the hovered item size (fits[].spots of freeSpace.ts) outlined in white around its whole footprint. The user asked for the thicker dotted lines instead of it.

Open questions, to ask the user when the task is launched:

1. Which thickness (the screenshot shows 1 px; 2 px proposed, to check on a screenshot)?
2. Every grid that shows free cells (inventory, personal stash, cube, shared stash tabs, item move), or only some of them?
3. Which milestone?
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The dotted outline of a free cell is thicker than before, at the thickness chosen by the user on a screenshot
- [ ] #2 The grids chosen by the user all show the same dotted outline
- [ ] #3 No white outline is drawn around the spots of a hovered size
- [ ] #4 ui-design.md describes the dotted outline of the free cells, and the screenshots of the user guide that show such cells are retaken
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Dotted outline of the free spots of a mule at 2 px (.spot of ItemGrid.vue), ui-design.md, a screenshot before and after for the user | | | in progress |
| 2 | 2 | frontend-developer, doc-reviewer | Screenshots of the user guide that show the free spots retaken, PDF; wording review | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The dotted lines of the free cells become a little thicker; this replaces the white outline of the spots of the hovered size | user |
| 2026-12-21 | Reading of the request: the thicker dotted lines are always shown, not only while a size is hovered; to confirm at the launch | orchestrator |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | Task launched in parallel with TASK-86 and TASK-37, on the branch feature/thicker-free-spots | user |
| 2026-12-21 | Finding: the dark green dotted cells of the screenshot are the free spots of a mule (.spot of ItemGrid.vue, 1 px dashed #2f7a3a), shown only while a size is hovered; it is the only place concerned. Open question 2 and the reading "always shown" are closed by it | orchestrator |
| 2026-12-21 | 2 px tried first, to be validated by the user on a screenshot; milestone 1.7 like the other tasks launched today, to confirm | orchestrator |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | 2 px validated on the screenshots, the double dotted line between two neighbouring spots included | user |
| 2026-12-21 | No screenshot of the user guide shows the free spots (mule-space.png has no hovered size): nothing to retake | developer |
<!-- SECTION:NOTES:END -->
