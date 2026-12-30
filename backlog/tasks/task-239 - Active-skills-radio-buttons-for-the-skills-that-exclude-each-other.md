---
id: TASK-239
title: 'Active skills: radio buttons for the skills that exclude each other'
status: Done
assignee: []
created_date: '2026-12-29T10:33:28Z'
updated_date: '2026-12-29T12:42:44Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: enhancement
ordinal: 247000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the block "Active skills" of the sheet, some skills cannot be active together. Today each one has a checkbox, and ticking one unticks the others. Nothing shows this before the click.

The user asked on 2026-12-29 to group them, with radio buttons and a choice "None", and a design that makes the grouping easy to understand.

| Group | Skills |
| --- | --- |
| cold armours | Frozen Armor, Shiver Armor, Chilling Armor |
| speed or resistances | Burst of Speed, Fade |
| shapes | Werewolf with Feral Rage, Werebear with Maul |
| hexes | Hex Bane, Hex Siphon, Hex Purge |

The API already tells what each skill excludes (`excludes`) and the shape it asks for (`asksFor`).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The skills that exclude each other are drawn as a group of radio buttons, with a choice None
- [x] #2 The group can be understood without a click: the user approves the design on screenshots
- [x] #3 Feral Rage and Maul are checkboxes under their shape; ticking one chooses its shape, and leaving the shape unticks it
- [x] #4 A skill alone in its group, and a skill without a group, keep their checkbox
- [x] #5 The choices already kept by the browser stay valid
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
All the increments of TASK-237 to TASK-242 are gathered on the branch `feature/active-skills`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | groups with radio buttons, name of each group, bold gold titles | `29266d0c`, `430cdf54`, `84df0128`, `04f8d7c5`, `34201994` / `8c5807bb` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 1 | 2 | rust-developer | `group` of a skill with a duration in the API | `df91a822` / `4cdf9ee2` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 2 | 3 | orchestrator | pictures and PDF of the guide, Groma, merge into `main` | | | in progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
**Decisions**

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | Radio buttons, with a choice "None" | user |
| 2026-12-29 | One line per choice, under the checkboxes | user |
| 2026-12-29 | Druid: the radio buttons choose the shape. Feral Rage and Maul are checkboxes under their shape | user |
| 2026-12-29 | The design must make the grouping easy to understand | user |
| 2026-12-29 | A group with a single skill offered keeps its checkbox | orchestrator, shown to the user |

**Decisions after the first screenshots (2026-12-29)**

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | Design approved, but each group is named in its heading | user |
| 2026-12-29 | The message "Cannot be active with…" is removed, with its texts, tests and documentation | user |
| 2026-12-29 | The API gives the number of the group in the game (`group` of `states.txt`), and the front end names it. An unknown group keeps the heading "Only one at a time" | orchestrator |
| 2026-12-29 | Names: Cold armors, Shadow disciplines, Shapes, Hexes / Armures de froid, Disciplines de l'ombre, Métamorphoses, Maléfices | orchestrator, to show to the user |

| 2026-12-29 | The titles "Other auras" and "Active skills" take the gold of the headings of the groups, in bold | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The active skills that exclude each other are in named groups with radio buttons and a choice None. Feral Rage and Maul are under their shape. The titles of the choices are gold and bold.

Merged into `main` by `0d2e37d5`, shipped in release 1.10. Checks: backend GATES OK, 4093 tests passed; front end 4592 tests passed, coverage without a gap, build OK. Groma scanned and curated, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
