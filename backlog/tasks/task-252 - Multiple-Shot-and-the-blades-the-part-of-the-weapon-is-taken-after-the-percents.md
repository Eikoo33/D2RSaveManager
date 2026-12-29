---
id: TASK-252
title: >-
  Multiple Shot and the blades: the part of the weapon is taken after the
  percents
status: Done
assignee: []
created_date: '2026-12-29T20:07:03Z'
updated_date: '2026-12-29T22:02:38Z'
labels:
  - backend
  - docs
milestone: m-15
dependencies: []
type: bug
ordinal: 260000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen in the game on 2026-12-29 (check 42 of TASK-226). Valhara, weapon set II, with her aura Fanaticism: Multiple Shot has 293-1220, the application gives 285-1220. The application takes the 96/128 of `SrcDam` before the percents and rounds it down. The game applies the percents first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Multiple Shot 26 of Valhara, set II, with Fanaticism gives 293-1220; set I keeps 884-6066
- [x] #2 Blade Shield keeps 975-1144 and Echoing Strike keeps 1609-2397, as their captures
- [x] #3 business-rules.md gives the order, its captures, its diagram and its calculations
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | order of the calculation, golden files, documents | | | in progress |
| 2 | 2 | orchestrator | runner, doc-reviewer, Groma, merge | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision or fact | By |
| --- | --- | --- |
| 2026-12-29 | order: weapon and flat damage x percents, rounded down, then x 96/128, then the parts of the elements, the sum rounded down once. It fits the four captures: 293-1220, 884-6066, 975-1144 and the set I of today | orchestrator |
| 2026-12-29 | Echoing Strike keeps its own order: its capture refuses this one | orchestrator |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The part of the weapon of Multiple Shot and of the blades (96/128 for Multiple Shot) applies after the percents. Multiple Shot 26 of Valhara gives 293-1220, as the game. Multiple Shot 29, Blade Shield and Echoing Strike keep the values of their captures.

Checks on the merged code: cargo xtask verify --without-mutants GATES OK (4148 tests: 3299 unit, 796 integration, 53 golden), npm run test:coverage (4730 tests, 100 % of lines and branches), npm run build. groma scan and lint: no new finding. Merged into main by e06d03d27, for release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
