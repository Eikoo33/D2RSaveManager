---
id: TASK-219
title: 'Character sheet: the statistics given by the skills in the advanced statistics'
status: In Progress
assignee: []
created_date: '2026-12-27T19:43:16Z'
updated_date: '2026-12-28T18:34:49Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-15
dependencies: []
type: feature
ordinal: 227000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's request (2026-12-27): the Advanced statistics block of the Character tab also lists every statistic that comes from the skills of the character. Example given by the user: Dodge of the Amazon, which gives a percent chance to dodge a melee attack. Open points, to ask when the task is launched: which skills count (passive skills only, or also the active aura and the skills with a duration such as Battle Orders); whether these lines join the game's Advanced Stats lines or make a group of their own with the name of the skill; whether a mercenary gets them too; how a line whose value depends on the level of the skill is checked against the game.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Advanced statistics block shows the statistics that the skills of the character give, each with its value at the level of the skill (Dodge of an Amazon: its chance to dodge a melee attack)
- [ ] #2 Each such line names the skill it comes from, in the detail or on the line
- [ ] #3 business-rules.md gives the rule and its source for each statistic added
- [ ] #4 The values agree with a capture of the game for a reference save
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
2026-12-28, game observation on Ilda (Sorceress): Advanced Stats show 'Regenerate Mana 75%'. Her items give 45. Warmth's tooltip: Current Skill Level 10 (Base 1), Mana Recovery Rate +138%. 45 + 30 = 75: the list of the game adds Warmth at its base level 1 (30 %), not at its level with items (138 %). To confirm on another character before coding.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | The passive skills and the skills with a duration count. The second ones are the bigger part and get their own task, TASK-235, as the question proposed | user, split read by the orchestrator |
| 2026-12-28 | The lines of the passive skills are a group of their own, under the group With skills, with the name and the level of the skill, then its value | user |
| 2026-12-28 | TASK-231 waits for this task | user |
<!-- SECTION:NOTES:END -->
