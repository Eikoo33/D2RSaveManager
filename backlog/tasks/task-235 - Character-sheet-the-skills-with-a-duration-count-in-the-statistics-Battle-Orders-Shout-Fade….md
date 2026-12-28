---
id: TASK-235
title: >-
  Character sheet: the skills with a duration count in the statistics (Battle
  Orders, Shout, Fade…)
status: In Progress
assignee: []
created_date: '2026-12-28T18:34:41Z'
updated_date: '2026-12-28T21:11:16Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-15
dependencies:
  - TASK-219
type: feature
ordinal: 243000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's answer when TASK-219 started (2026-12-28): the skills with a duration must count too, not only the passive skills. TASK-219 delivers the passive skills. This task adds the skills with a duration, which are bigger: the save does not say whether they are active.

Skills of this kind that act on the character, from `aurastat` of skills.txt (the curses, the summons and the charges are left out):

| Class | Skills |
| --- | --- |
| Barbarian | Shout, Battle Orders, Battle Command, Frenzy, Concentrate, Berserk |
| Sorceress | Frozen Armor, Shiver Armor, Chilling Armor, Enchant |
| Paladin | Holy Shield |
| Druid | Werewolf, Werebear, Feral Rage, Maul, Cyclone Armor |
| Necromancer | Bone Armor |
| Assassin | Quickness, Fade, Venom |
| Warlock | Engorge, Consume, Psychic Ward, the three Hex skills |

Open points, to ask the user through the question dialog when the task starts:

| Point | Proposal |
| --- | --- |
| How the user says that a skill is active | one checkbox per skill, unticked at first, kept by the browser, like Holy Shield of Smite |
| Where the checkboxes are | beside the choice of the auras, under the statistics |
| What they change | every value they touch: life, mana, stamina, defense, attack rating, damage, resistances and selected skills, not the advanced statistics alone |
| Skills that the character has only from its items (Battle Orders of Call to Arms) | they count, at the level that the items give |
| Skills that exclude each other (Quickness and Fade, the three armors of the Sorceress) | ticking one unticks the other |
| Mercenary | the ones that act on the party (Shout, Battle Orders, Battle Command) count for it too |
| Holy Shield of Smite | the checkbox that exists becomes one of these |
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open points of the description are asked to the user before development
- [ ] #2 The user says which skills with a duration are active, and the browser keeps the choice
- [ ] #3 Each value they change shows it, and its detail names the skill and its level
- [ ] #4 business-rules.md gives the rule of each skill and its source
- [ ] #5 The values are compared with captures of the game, or marked to check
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
| 1 | 1 | rust-developer | Table of the skills from the game data, domain: available skills, choice, exclusions, bonuses, rules | | | in progress |
| 2 | 2 | rust-developer | API: parameter, list of the skills, contract, golden files | | | to do |
| 3 | 3 | frontend-developer | Checkboxes under the statistics, kept by the browser, details | | | to do |
| 4 | 4 | orchestrator, doc-reviewer | Documents, guide, PDF, Groma, merge | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | One checkbox per skill the character has, under the statistics beside Other auras, unticked at first, kept by the browser. Ticking a skill unticks the ones the game excludes | user |
| 2026-12-28 | The skills with charges count too, at their maximum charge: Frenzy, Feral Rage, Maul, Concentrate, Berserk | user |
| 2026-12-28 | The level is the one of the weapon set shown, not the best of the two sets | user |
| 2026-12-28 | Shout, Battle Orders and Battle Command also change the values of the mercenary | user |
| 2026-12-28 | This task and TASK-231 start together as soon as TASK-219 is merged | user |
<!-- SECTION:NOTES:END -->
