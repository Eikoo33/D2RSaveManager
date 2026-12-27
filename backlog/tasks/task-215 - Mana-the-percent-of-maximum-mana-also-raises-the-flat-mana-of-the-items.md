---
id: TASK-215
title: 'Mana: the percent of maximum mana also raises the flat mana of the items'
status: To Do
assignee: []
created_date: '2026-12-27T15:03:39Z'
labels:
  - backend
milestone: m-12
dependencies: []
type: bug
ordinal: 223000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Game check of 2026-12-27 on Picsou (Barbarian 75), weapon set II, two Suicide Branch (Increase Maximum Mana 10 % each): the game shows mana 166, the application 158. The application applies the percent to the base mana of the character only (84, +16). The game gives +24: 20 % of 124 = base 84 + the flat mana of the items (Raven Frost +40). The mana that comes from the energy given by items (Mara's Kaleidoscope +5, Hellfire Torch +13) is not raised. Same values on both builds (main and the aura branch): old computation, not TASK-27. Decision of the user (2026-12-27): bug of release 1.9, fixed at once on the aura branch, on this single capture. Not measured: whether the game rounds once (20 % of 124) or per item (2 x 10 %), both give 24 here; the life percent (same shape) is not checked.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Picsou with two Suicide Branch shows mana 166, as in the game; with weapon set I it still shows 142
- [ ] #2 The detail of the mana names the percent line with the value the game gives (24)
- [ ] #3 business-rules.md gives the rule with its source 'deduced from the game, checked on Picsou' and what is not measured; rules-implementation.md names the code
- [ ] #4 The golden files that change are reviewed line by line
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
