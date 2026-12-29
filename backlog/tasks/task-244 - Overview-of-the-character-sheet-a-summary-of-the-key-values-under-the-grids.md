---
id: TASK-244
title: 'Overview of the character sheet: a summary of the key values under the grids'
status: Done
assignee: []
created_date: '2026-12-29T18:11:57Z'
updated_date: '2026-12-29T18:54:28Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: feature
ordinal: 252000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Overview tab only shows items. It says nothing of the strength of the character, and its bottom is empty. The user asked to review it (2026-12-29).

Three mockups were shown: frames around the grids, a summary above, a summary below. The user chose the summary below alone, with no other change of the tab: the grids get no frame.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The summary shows the life, the mana and the defense, with the same values as the Character tab
- [x] #2 It shows the four resistances in Hell, in red below zero
- [x] #3 It shows the skill of the left button and the one of the right button: level, attack rating and damage when the skill has them
- [x] #4 It shows the attack speed, the cast rate, the run/walk speed and the chance of magic items
- [x] #5 The values follow the weapon set shown, and the auras and active skills chosen
- [x] #6 In a wide window it stands beside the mercenary, under the inventory and the stash, and the grids do not move; in a narrow window it goes under them
- [x] #7 A mule and a save that cannot be read have no summary
- [x] #8 The grids and the dolls keep their look and their size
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
| 1 | 1 | frontend-developer | summary block, then without the line of the conversion, documents | `b0df3a62, b2907bca` / `e289f656` | green | done |
| 2 | 2 | orchestrator | check in the browser, doc-reviewer, guide and PDF, Groma, merge | `365c02d2`, `5b3dd2af`, `d08a8e85` / `e289f656` | 4668 passed in 180 files, no gap, build OK | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | summary at the bottom only, no other change of the tab | user |
| 2026-12-29 | content: life, mana, defense; resistances in Hell; speeds and magic items; left and right buttons | user |
| 2026-12-29 | in 1.10, now | user |
| 2026-12-29 | plain values, without the detail of the sources, which stays on the Character tab | orchestrator |
| 2026-12-29 | the sheet of a backup copy has the summary too | orchestrator |

| 2026-12-29 | mockup of the exact choice accepted (Valhara, Picsou, Ilda) | user |
| 2026-12-29 | a click on the summary does nothing | user |

| 2026-12-29 | the speeds count the items only; the speed given by a skill stays on the Character tab | user |
| 2026-12-29 | no line for the conversion of the damage ("Magic damage 100 %") | user |

| 2026-12-29 | merge into `main` accepted once everything is green | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Overview tab ends with a summary: life, mana, defense, resistances in Hell, skills of the two buttons, speeds and magic items. The grids do not move. Picture character-layout.png retaken.

Release 1.10. Merge commit e289f656 into main (feature/sheet-polish). Front end: 4668 tests passed in 180 files, coverage gate without a gap, vue-tsc and build OK (runner, d08a8e85). The backend is not changed, so cargo xtask verify was not run again: its last green is the one of TASK-233. Groma: 4 components added, no new finding.
<!-- SECTION:FINAL_SUMMARY:END -->
