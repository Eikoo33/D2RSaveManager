---
id: TASK-242
title: 'Mercenary tab: the skills that the items of the mercenary cast'
status: Done
assignee: []
created_date: '2026-12-29T11:50:03Z'
updated_date: '2026-12-29T12:42:46Z'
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
- [x] #1 The Mercenary tab offers the skills with a duration that the items of the mercenary cast (Fortitude, Treachery…), with the item, the trigger and the chance
- [x] #2 A chosen skill changes the values of the mercenary, and never those of the character
- [x] #3 The choice is kept by the browser per character, apart from the one of the character
- [x] #4 The skills that exclude each other are in a group, as in the Character tab
- [x] #5 The skills in charges are left out
- [x] #6 The level of the item is fixed, without the points nor the masteries of the character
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
| 1 | 1 | rust-developer | list of the skills that the items of the mercenary cast, values, parameter of the API, golden files, documents | `0f843327` / `40e04dd7` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 1 | 2 | frontend-developer | second block of the Mercenary tab, choice kept by the browser, documents | `d2196472` / `fb1ca004` | backend `14fb84e9`: GATES OK, 4093 passed; front end `fb1ca004`: 4592 passed, coverage without a gap, build OK | done |
| 2 | 3 | orchestrator | pictures and PDF of the guide, Groma, merge into `main` | | | in progress |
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

Capture of the user, 2026-12-29: Hoku, Barbarian of act 5 (Iron Skin), level 91, mercenary of Eikard, after Treachery cast its skills. He holds a War Sword of Blight (7 poison damage over 3 seconds) and a Static Dimensional Blade (1-94 lightning). Application: the build in progress of wt/merc-casts-backend, on a copy of the save.

| Value | Game | Application without the skills | Application with Venom 15 of Treachery | Result |
| --- | --- | --- | --- | --- |
| damage, War Sword of Blight | 562-634 | 264-316 | 562-634 | confirmed |
| damage, Static Dimensional Blade | 579-776 | 274-451 | 579-776 | confirmed |
| defense, with Iron Skin 16 | 7411 | 7411 | 7411 | confirmed |
| life, strength, dexterity | 2311, 222, 144 | the same | the same | confirmed |

- Venom 15 adds 305-325 of poison to both weapons.
- The 7 poison damage of the War Sword no longer count once Venom is active: the short length of Venom applies to them too, and less than 1 point is left.
- Fade is not proved by this capture. The four resistances are at the cap of 75 %. In Hell only, fire, lightning and poison are at 74 % without Fade, and at 75 % with it.

Second capture of the user, 2026-12-29: Hoku in Hell, Fade 15 of Treachery active, tooltip of the fire resistance. It replaces the line "Fade is not proved by this capture".

| Value | Game | Application with Fade 15 of Treachery | Result |
| --- | --- | --- | --- |
| bonus to the fire resistance | +234 % | 159 (level) + 15 (Harlequin Crest) + 60 (Fade) = 234 | confirmed |
| penalty of the difficulty | -100 % | -100 | confirmed |
| fire resistance shown | 75 % | 75 (134, capped) | confirmed |

Without Fade, the bonus would be 174 and the resistance 74 %.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Mercenary tab has a second block with the skills that the items of the mercenary cast. Confirmed in the game on Hoku (Venom and Fade of Treachery).

Merged into `main` by `0d2e37d5`, shipped in release 1.10. Checks: backend GATES OK, 4093 tests passed; front end 4592 tests passed, coverage without a gap, build OK. Groma scanned and curated, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
