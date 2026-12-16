---
id: TASK-11
title: Mercenary tab laid out like the Character tab
status: Done
assignee: []
created_date: '2026-12-16T19:00:05Z'
updated_date: '2026-12-16T19:34:43Z'
labels:
  - frontend
milestone: m-4
dependencies: []
type: enhancement
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Statistics next to the doll, Resistances and Others on a second row, Auras below, stacked `StatsPanel` mode removed; merged into `main` (a1c7d2b).

Working file of the feature (branch `feature/mercenary-stats-layout`, started on 2026-12-16). Entry of the roadmap (Backlog board).
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Content | State |
|---|---|---|
| 2 | front end: dead stacked mode of `StatsPanel` removed (user approval, 2026-12-16), `only` required | done (runner green 2026-12-16, 1209 tests) |
| 1 | front end: Mercenary tab in three statistics panels, Auras below (CSS of the rows shared with the Character tab) | done (runner green 2026-12-16, 1212 tests) |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions (user, 2026-12-16)

- The **Mercenary** tab takes the layout of the **Character** tab: its statistics split into three framed panels instead of one.
  - Row 1: the doll, then the **Statistics** panel (`StatsPanel only="main"`), which also holds its defense and its damages (they belong to its main statistics).
  - Row 2, across the tab, 12 px below: **Resistances** and **Others** side by side, wrapping one under the other on a narrow tab.
  - Same fixed column widths as the Character tab (main 340 px, resistances 440 px, others 340 px).
- The **Auras** panel stays below both rows, never past the right edge of the statistics panels above it (user decision, 2026-12-16).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: merged into main after release 1.4, to be published in 1.5, merge commit a1c7d2b. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
