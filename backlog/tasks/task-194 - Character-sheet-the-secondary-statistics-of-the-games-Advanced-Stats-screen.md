---
id: TASK-194
title: 'Character sheet: the secondary statistics of the game''s Advanced Stats screen'
status: In Progress
assignee: []
created_date: '2026-12-26T13:43:13Z'
updated_date: '2026-12-26T14:06:48Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-12
dependencies: []
type: feature
ordinal: 202000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-26, after the game check TASK-29): the sheet computes 16 of the values the game shows on its Character and Advanced Stats screens. Add every secondary statistic that the application can compute from the save and the game tables.

Seen on the Advanced Stats screen of the game and not computed today: mana regeneration (Regenerate Mana 25%), life stolen per hit (7%), vendor prices reduced (11%), poison length reduced (25%), mana after each kill (+1), slows target (10%), a sundered monster immunity. On the Character screen: attack damage, attack rating, defense.

The study of TASK-27 (2026-12-26) found that the character sheet has no Defense, Attack Rating, Damage, critical nor block-chance line; only the mercenary has defense and damage. TASK-27 (skills and auras) changes the same code (statistics of d2r-core): the two tasks are planned together.

Open points, to ask the user when the task starts:
- the list of the lines, from the item statistics the game shows on its Advanced Stats screen (one line per statistic of an item that the game sums there);
- whether defense, attack rating and attack damage of the character are in this task or in TASK-27;
- where the new lines go in the sheet (a new group, folded or not), for the character and for the mercenary;
- the game checks: one capture of the Advanced Stats screen per class of statistic.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The sheet shows each secondary statistic of the list decided at the start, with the detail of its sources, for each weapon set
- [ ] #2 Each value agrees with the Advanced Stats screen of the game on the characters checked, or the difference is reported
- [ ] #3 A statistic at zero is not shown, as in the game
- [ ] #4 business-rules.md gives the rule of each new line with its source (table and column, or deduced from the game), and the user guide shows the new lines
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | The lines are exactly the statistics that the game table marks for its Advanced Stats screen (column `advdisplay` of `itemstatcost.txt`, 97 statistics), in the order of the game, with the text of the game; a value at zero is not shown; a patch that adds a line to the table adds it to the sheet | user |
| 2026-12-26 | Defense, attack rating and attack damage of the character are in this task, without the skills; TASK-27 adds the masteries and the auras to them | user |
| 2026-12-26 | A new group "Advanced statistics" under the present statistics of the Character tab, with the detail of the sources on a click; the same group in the Mercenary tab | user |
| 2026-12-26 | This task is done before TASK-27 | user |
| 2026-12-26 | Branch `feature/advanced-stats`, created from `main` | orchestrator |

| 2026-12-26 | The group 'Advanced statistics' replaces the panel 'Other': its 10 lines are all in the list of the game. | user |
| 2026-12-26 | Defense, attack rating and damage are delivered with each rule that no capture confirms marked 'deduced from the game, to check' in the documents, and a game-check task lists them. | user |
| 2026-12-26 | The lines follow the row order of itemstatcost.txt: it gives the 12 lines seen in the game, descpriority does not. | orchestrator |
<!-- SECTION:NOTES:END -->
