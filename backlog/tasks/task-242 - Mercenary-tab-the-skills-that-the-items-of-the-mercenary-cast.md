---
id: TASK-242
title: 'Mercenary tab: the skills that the items of the mercenary cast'
status: In Progress
assignee: []
created_date: '2026-12-29T11:50:03Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-15
dependencies:
  - TASK-241
type: enhancement
ordinal: 250000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Fortitude and Treachery are often worn by the mercenary. TASK-241 counts the skills that the items of the character cast. The user asked on 2026-12-29 for the same thing for the items of the mercenary, in its own tab.

The mercenary tab already shows the active skills of the character that reach the mercenary (Shout, Battle Orders, Battle Command). The new block is beside it, with its own choices.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Mercenary tab offers the skills with a duration that the items of the mercenary cast (Fortitude, Treachery…), with the item, the trigger and the chance
- [ ] #2 A chosen skill changes the values of the mercenary, and never those of the character
- [ ] #3 The choice is kept by the browser per character, apart from the one of the character
- [ ] #4 The skills that exclude each other are in a group, as in the Character tab
- [ ] #5 The skills in charges are left out
- [ ] #6 The level of the item is fixed, without the points nor the masteries of the character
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
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | list of the skills that the items of the mercenary cast, values of the mercenary, parameter of the API, golden files, documents | | | in progress |
| 1 | 2 | frontend-developer | block of the Mercenary tab, choice kept by the browser, documents, screenshots | | | in progress |
| 2 | 3 | orchestrator | merge, runners, wording, pictures of the guide, Groma | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
**Decisions**

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | In 1.10 | user |
| 2026-12-29 | The skills in charges are left out: a mercenary does not use charges. To check in the game | orchestrator, told to the user |
| 2026-12-29 | `mercenaryTimedSkills` in the answer and in the query, with the ids of TASK-241 | orchestrator |
| 2026-12-29 | A skill that the items of the mercenary cast changes the values of the mercenary only | orchestrator |
<!-- SECTION:NOTES:END -->
