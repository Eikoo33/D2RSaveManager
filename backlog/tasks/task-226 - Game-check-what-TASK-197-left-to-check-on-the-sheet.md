---
id: TASK-226
title: 'Game check: what TASK-197 left to check on the sheet'
status: To Do
assignee: []
created_date: '2026-12-28T08:05:00Z'
updated_date: '2026-12-28T08:17:24Z'
labels:
  - game-data
  - docs
milestone: m-15
dependencies: []
type: game-check
ordinal: 234000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-197 (2026-12-28) compared the rules of the sheet with captures of the game. Four cases stay marked "to check" in business-rules.md because no capture proves them. User decision (2026-12-28): they are followed in this task, for the release after 1.9.

1. Enhanced damage of a weapon with two weapons: it should count for that weapon only. The capture of Anjali (two Mosaic claws, Attack Damage 198-454 and 201-463) may already prove it: the computation is to make before asking for a capture.
2. A weapon the character cannot use with the other hand EMPTY: attack rating and damage. No compared capture covers it: Eikar held a grimoire and Picsou held Grief. business-rules.md cites Eikard with Buriza (1251, 163-298, two identical lines), not compared with the application.
3. Enhanced defense of an own set bonus (rule 26 of TASK-197): the capture of Ilda does not prove it, no piece of Tal Rasha's set has one. An armour such as Milabrega's Robe or Sigon's Sabot is needed.
4. An aura together with an attack rating percent of the items or of a mastery: marked in business-rules.md, absent from the table "To check in the game" of RG-PERS-07.

Points of wording found by the reviewers, to settle with the documents of this task: the functional specification says that any unusable item in the other hand of a Barbarian keeps the one-hand damage of his two-handed sword without saying that only the shield is seen in the game; the fact "two identical lines with an unusable weapon and an empty other hand" left the table of RG-PERS-07; the mastery of the Warlock is "Levitation Mastery" in the specification and "Levitate" in business-rules.md; in the table "Weapon in hand", the row "a shield in the other hand" overlaps the row "a shield he cannot use"; the comparison of the advanced statistics leaves out what the skills give without naming the auras (Meditation of the mercenary).

Open points to ask the user when the task starts: which characters and items to use for cases 2 and 3 (a move in the real saves is done on his request only).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The open points are asked to the user through the question dialog before any work
- [ ] #2 Each of the four cases is compared with a capture of the game, or with an existing capture when it proves it, and noted confirmed or wrong
- [ ] #3 A rule found wrong gets its bug task
- [ ] #4 business-rules.md and the table To check in the game of RG-PERS-07 say the same thing for each case, without the mark on a confirmed one
- [ ] #5 The five points of wording are settled in the documents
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
Two more points of wording, found while closing TASK-227 (2026-12-28): api.md, in the description of the sources of a damage, cites the rounding line for the physical damage and the poison only, while the fire, cold and lightning damage of a character can have one too; functional-specification.md (RG-PERS-06 and the table of the Character tab) and user-guide.md say that the lines that vary with the time of day in the game are left out, without saying that it is not checked whether the game shows them.

Three more points of wording (2026-12-28, reviewer of TASK-227): in business-rules.md the row "any other item in the other hand, usable or not" of the table "Weapon in hand" says "deduced from the game" and, read to the letter, covers the item of unknown base, which is a choice of the application; no document says that the bonuses of an item of unknown base count for nothing (the test checks it for the maximum damage); the user guide says that a rounding line can end each type, which is true for a character but not for the fire, cold and lightning damage of a mercenary.
<!-- SECTION:NOTES:END -->
