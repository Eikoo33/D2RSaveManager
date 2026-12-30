---
id: TASK-255
title: 'Character tab: a button that simulates the exchange of the two weapons in hand'
status: Done
assignee: []
created_date: '2026-12-29T20:29:11Z'
updated_date: '2026-12-29T22:02:40Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-15
dependencies:
  - TASK-254
type: feature
ordinal: 263000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-29. On the Character tab, a button simulates the exchange of the two weapons in hand. The hand changes the values: only the weapon of the right hand gives its attack speed, its life stolen and the other statistics on the hits (TASK-254). The interface says clearly that the saves are not modified.

Open point: the design of the button and of its notice. Several mockups are shown to the user, who chooses before the development.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The button appears only when the weapon set shown has two weapons in hand
- [x] #2 Once pressed, the Character tab shows the two weapons exchanged and all its values computed with this exchange
- [x] #3 While the simulation is on, a notice says that it is a simulation and that the saves are not modified; a second press puts the weapons back
- [x] #4 The Overview tab and the other tabs keep the real values
- [x] #5 The simulation lasts as long as the sheet is open: opened again, the sheet shows the real equipment
- [x] #6 No file of the saves is written: checked by a test
- [x] #7 The design is the one chosen by the user among the mockups
- [x] #8 The button has a tooltip that explains what a click does, before and during the simulation, in the language of the interface, and says that the saves are not modified
- [x] #9 Each weapon set is simulated apart: the exchange of set I does not touch set II, and is still there when the user comes back to set I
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
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | button, tooltip, notice, dashed outlines, two answers kept (real and simulated), on a mocked API | cff8a232b / | green: 4728 tests (672 unit, 2960 component, 1096 integration), 100 % lines and branches, build | done, to merge |
| 1 | 2 | frontend-developer | brighter yellow of the sign; name of the weapon on the lines of chance (TASK-254) | | | in progress |
| 2 | 3 | rust-developer | parameters `exchangedHands1` and `exchangedHands2` of `GET /api/character` and of `GET /api/backup/copies/{day}/character`, contract, golden files | | | after TASK-254 |
| 3 | 4 | orchestrator | merge, check on a copy of Picsou, exception of the button in CLAUDE.md, figures of testing.md, user guide, picture, PDF | | | to do |

Contract: `exchangedHands1=true` and `exchangedHands2=true` (default false) compute the values of this weapon set with the two weapons in hand exchanged. Only the values change: the items of the answer keep their real slots. A set without two usable weapons ignores the parameter. Nothing is written.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-29 | Release 1.10, after TASK-254 | user |
| 2026-12-29 | The simulation shows on the Character tab only, not on the Overview | user |
| 2026-12-29 | It lasts as long as the sheet is open | user |
| 2026-12-29 | The design is chosen among several mockups | user |

| 2026-12-29 | Design: mockup B, with the sign ⇄ in gold instead of white while the simulation is on | user |

Design chosen (mockup B):
- a framed button with the sign ⇄ only, between the left-hand cell of the equipment (right hand) and the armour, with a tooltip;
- while the simulation is on: the sign is gold, the two weapons have a dashed gold outline, and a notice under the equipment says "Simulation. The two weapons are exchanged. Your saves are not modified.";
- the weapon of the right hand comes first in the Statistics and Skills blocks, as in the game.

Tooltip of the button (user request, 2026-12-29):

| State | English | French |
|---|---|---|
| before the click | Simulate the exchange of the two weapons: the values of this tab are computed again. Your saves are not modified. | Simuler l’échange des deux armes : les valeurs de cet onglet sont recalculées. Vos sauvegardes ne sont pas modifiées. |
| during the simulation (proposed by the orchestrator) | Stop the simulation: put the two weapons back in place. | Arrêter la simulation : remettre les deux armes à leur place. |

| 2026-12-29 | Each weapon set is simulated apart | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A button on the Character tab simulates the exchange of the two weapons. The tab shows the weapons exchanged and its values computed again. The other tabs keep the real values. No save is written: the front end only reads, checked by a test, and the file of a copy of Picsou stayed identical byte for byte. The trial on this copy gives the values of the two captures of the game: 6417 / 127-356 and 9 % stolen, then 5566 / 155-316 and nothing stolen. The guide has a new picture.

Checks on the merged code: cargo xtask verify --without-mutants GATES OK (4148 tests: 3299 unit, 796 integration, 53 golden), npm run test:coverage (4730 tests, 100 % of lines and branches), npm run build. groma scan and lint: no new finding. Merged into main by e06d03d27, for release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
