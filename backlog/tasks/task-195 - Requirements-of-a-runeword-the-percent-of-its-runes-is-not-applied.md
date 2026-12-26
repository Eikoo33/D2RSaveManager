---
id: TASK-195
title: 'Requirements of a runeword: the percent of its runes is not applied'
status: In Progress
assignee: []
created_date: '2026-12-26T14:06:37Z'
updated_date: '2026-12-26T15:29:42Z'
labels:
  - backend
  - game-data
milestone: m-12
dependencies: []
type: bug
ordinal: 203000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the game check TASK-30 (2026-12-26). The application does not apply the 'Requirements -20%' that a runeword gets from its Hel rune. Ethereal Breath of the Dying on a War Pike (base 165 strength, 106 dexterity): the game shows 122 / 75, the application 155 / 96 (only the 10 of the ethereal item are removed). The application shows the line 'Requirements -20%' in the properties of the item. Death (Decapitator, application 179 / 23) and Obedience (Thresher, application 142 / 108) of the user's saves have the same Hel rune and are probably wrong too. A unique item with its own percent is right (The Redeemer: 40 / 16 in the game and in the application). Rule confirmed by the game: the percent first, the reduction rounded down, then 10 less for an ethereal item.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An ethereal Breath of the Dying on a War Pike requires 122 strength and 75 dexterity
- [ ] #2 A runeword with a Hel rune on a base that is not ethereal has its requirements lowered by 20 %
- [ ] #3 The requirements of a unique item with its own percent are unchanged (ethereal The Redeemer: 40 / 16)
- [ ] #4 business-rules.md and rules-implementation.md say where the percent of the requirements comes from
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
|---|---|---|
| 2026-12-26 | Cause: the requirements summed the statistic 91 of the saved statistics only; the bonus of a rune comes from gems.txt (property ease of the Hel rune). Fix: one list of the statistics an item gives (given_stats), read by the card, the requirements and the statistics of the wearer. Branch feature/runeword-requirements: fix 4df5bf06, documents 427a95bb, wording 630f3a9a, facts b585714b. Runner: GATES OK at 427a95bb, 3407 passed, 2 ignored (documents only after). No golden file changed: no reference save holds a socketed Hel rune. | developer, orchestrator |
| 2026-12-26 | A Hel rune alone in a socketed item is fixed too; its -15 % in a helm, an armour or a shield comes from the table and is marked to check. | developer |
| 2026-12-26 | Waiting for the user's word to merge into main. For the release note: items with a Hel rune may become usable for their wearer. | orchestrator |
<!-- SECTION:NOTES:END -->
