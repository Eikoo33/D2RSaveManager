---
id: TASK-210
title: >-
  Rolls: the properties picked from a group are missing (Rogue's Bow, Opalvein,
  crafted charms)
status: To Do
assignee: []
created_date: '2026-12-26T23:08:32Z'
updated_date: '2026-12-29T19:10:17Z'
labels:
  - backend
  - game-data
milestone: m-13
dependencies: []
type: bug
ordinal: 218000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen by the user on 2026-12-27 in the Items tab: Rogue's Bow, changed by the last Reign of the Warlock patch, shows '+2 to Cold Arrow (Amazon Only)' on its card, but the tab Rolls lists only '+58% Enhanced Damage' (1 roll).

Cause found by reading the game tables of the repository: in reign-of-the-warlock/uniqueitems.txt, the row Piercerib (Rogue's Bow) has a new property 'roguesbow-affix1'. This code is not in properties.txt. It names a group of properties among which the game picks one (table propertygroups.txt of the game), and that table is not embedded in backend/crates/d2r-core/donnees. So the rolls cannot know this property nor its range.

The same cause touches, in reign-of-the-warlock: Opalvein (magdam-rand), Wraithstep (skilltab-war), the runeword Eternity (eternity-update), and the crafted sunder charms (Gelid-, Incendiary-, Magnetic-, Virulent-, Breaching-, Mystical-Affix1..6). Codes starting with '*' (Ironstone *enr, Blacktongue *hp, The Grim Reaper *hp, Crow Caw *charged) are commented out by the game and are not concerned.

Open points to ask the user when the task is launched: where the table propertygroups.txt comes from (extracted from the game by the user, procedure game-data-update.md); how a roll picked among several properties is shown (the property the item has, with its range; the other possible properties or not); whether the same display goes to the overlay card.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The tab Rolls of a Rogue's Bow of Reign of the Warlock lists its skill roll (Cold Arrow or Fire Arrow) with its range
- [ ] #2 Every property code of uniqueitems.txt, setitems.txt and runes.txt is known to the application or listed as ignored with its reason, checked by a test
- [ ] #3 business-rules.md and rules-implementation.md describe the properties picked from a group, with their table and columns
- [ ] #4 game-data-update.md names the new table among the files to refresh after a patch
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
| Date | Decision or fact | By |
| --- | --- | --- |
| 2026-12-29 | stays in 2.0: the tab Rolls only exists on `feature/overlay` | user |
| 2026-12-29 | the table `propertygroups.txt` (33 groups) is already extracted, patch 3.4.95032, in `C:\dev\d2r-game-data\3.4.95032\excel` | orchestrator |
<!-- SECTION:NOTES:END -->
