---
id: TASK-239
title: 'Active skills: radio buttons for the skills that exclude each other'
status: In Progress
assignee: []
created_date: '2026-12-29T10:33:28Z'
updated_date: '2026-12-29T11:07:14Z'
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
- [ ] #1 The skills that exclude each other are drawn as a group of radio buttons, with a choice None
- [ ] #2 The group can be understood without a click: the user approves the design on screenshots
- [ ] #3 Feral Rage and Maul are checkboxes under their shape; ticking one chooses its shape, and leaving the shape unticks it
- [ ] #4 A skill alone in its group, and a skill without a group, keep their checkbox
- [ ] #5 The choices already kept by the browser stay valid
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
Branch `wt/skill-groups`, created from `main`.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | groups with radio buttons, tests, front documents, screenshots | | | in progress |
| 2 | 2 | orchestrator | design shown to the user, merge after TASK-237, runners, pictures of the guide | | | to do |

| 1 | 3 | rust-developer | `group` of a skill with a duration in the API | | | in progress |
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
