---
id: TASK-215
title: 'Mana: the percent of maximum mana also raises the flat mana of the items'
status: Done
assignee: []
created_date: '2026-12-27T15:03:39Z'
updated_date: '2026-12-27T16:56:33Z'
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
- [x] #1 Picsou with two Suicide Branch shows mana 166, as in the game; with weapon set I it still shows 142
- [x] #2 The detail of the mana names the percent line with the value the game gives (24)
- [x] #3 business-rules.md gives the rule with its source 'deduced from the game, checked on Picsou' and what is not measured; rules-implementation.md names the code
- [x] #4 The golden files that change are reviewed line by line
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | Bug of release 1.9, fixed at once on the aura branch | user |
| 2026-12-27 | Percent applied to base mana + flat mana of the items; mana from item energy and mana per character level not raised (Eikar 325 checked in game) | developer, accepted by orchestrator |
| 2026-12-27 | Life percent left unchanged until a game check (Eikrud, Enigma 5 %) | orchestrator |

| Check | Game | Application |
|---|---|---|
| Picsou set I | 142 | 142 |
| Picsou set II, one Suicide Branch | 154 | 154 |
| Picsou set II, two Suicide Branch | 166 | 166 (was 158) |

Not measured: rounding once or per item; mana of a skill (Battle Orders) with a percent of an item.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Fix 69b53aec (+ docs c97d9a0a, a4f2db80): the percent of maximum mana applies to the base mana plus the flat mana of the items. Only the golden files of Picsou change (158 -> 166, percent line 16 -> 24). Rule in business-rules.md and rules-implementation.md, checked in the game on Picsou with one and two wands. No user-guide change (no visible text changes). Verification: rust-test-runner GATES OK (cargo xtask verify --without-mutants, 3667 passed, 2 ignored) on the merged tree; frontend-test-runner green (4284 tests in 166 files, coverage gate 196 files, build without warning); doc_links 0 problem; both openapi.yaml identical. groma scan and lint run after the merge and reported to the user (6 new findings, 2 stale accepted lines: the user's decisions pending). Merge commit e2ddf847 on main (not pushed), ships in release 1.9. Follow-up: game check of the life percent.
<!-- SECTION:FINAL_SUMMARY:END -->
