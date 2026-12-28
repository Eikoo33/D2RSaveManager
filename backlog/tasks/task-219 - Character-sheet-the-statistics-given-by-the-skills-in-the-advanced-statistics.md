---
id: TASK-219
title: 'Character sheet: the statistics given by the skills in the advanced statistics'
status: In Progress
assignee: []
created_date: '2026-12-27T19:43:16Z'
updated_date: '2026-12-28T19:10:24Z'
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | rust-developer | List of the passive skills per weapon set, API, contract, golden files, rules | `06578ddf` | verify without mutants green, 3930 tests (unit 3135, integration 742, golden 53) | done |
| 2 | 2 | frontend-developer | Group Passive skills in the Advanced statistics block | | | in progress |
| 3 | 3 | orchestrator, doc-reviewer | Documents, screenshots, PDF, Groma, merge | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-28, game observation on Ilda (Sorceress): Advanced Stats show 'Regenerate Mana 75%'. Her items give 45. Warmth's tooltip: Current Skill Level 10 (Base 1), Mana Recovery Rate +138%. 45 + 30 = 75: the list of the game adds Warmth at its base level 1 (30 %), not at its level with items (138 %). To confirm on another character before coding.

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | The passive skills and the skills with a duration count. The second ones are the bigger part and get their own task, TASK-235, as the question proposed | user, split read by the orchestrator |
| 2026-12-28 | The lines of the passive skills are a group of their own, under the group With skills, with the name and the level of the skill, then its value | user |
| 2026-12-28 | TASK-231 waits for this task | user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-28 | Weapon Block needs a usable claw in each hand. A mastery needs one held weapon of its type | developer, accepted by the orchestrator |
| 2026-12-28 | Throwing Mastery shows its lines only with a throwing weapon in hand | developer, accepted by the orchestrator |
| 2026-12-28 | Left out: Lycanthropy, Enhanced Entropy, Blood Oath. They act on a shape, on other skills or on a demon | developer, accepted by the orchestrator |
| 2026-12-28 | No field for the mercenary: Iron Skin is the only passive skill of hireling.txt, and the defense counts it | developer, accepted by the orchestrator |

| Value to check in the game | Weapon set | Lines |
| --- | --- | --- |
| Valhara | I and II | Critical Strike 15: 63 %, Dodge 7: 42 %, Avoid 7: 50 %, Evade 7: 42 %, Pierce 8: 65 % |
| Picsou | I | Blade Mastery 6: 19 % of critical strike, Increased Speed 6: +30 % |
| Picsou | II | Increased Speed 8: +33 % |
| Anjali | I | Claw Mastery 7: 14 % of critical strike, Weapon Block 7: 46 % |
<!-- SECTION:NOTES:END -->
