---
id: TASK-269
title: 'Transfer: choose the favourites that go to the buffer'
status: Done
assignee: []
created_date: '2026-12-30T13:23:00Z'
updated_date: '2026-12-30T15:50:48Z'
labels:
  - frontend
  - backend
milestone: m-15
dependencies: []
references:
  - backlog/assets/favourites-selection.png
priority: medium
type: feature
ordinal: 277000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
"Put in the buffer" sends the whole favourite list. The user wants to choose the items (2026-12-30), in the Favourites panel of the sub-tab Move and in the sub-tab Favourites.

![Move and Favourites, nothing ticked then two items ticked](/assets/favourites-selection.png)

The items and pictures of the mockup are mixed: only the layout counts. The mockup does not show the number of the ticked items on the button, decided after it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A click on a favourite found in the saves ticks it, a second click unticks it; the keyboard does the same
- [x] #2 A ticked favourite has the look of a picked item of the grids: gold frame, gold background and the small gold tick; no empty box on the others
- [x] #3 Put in the buffer sends the ticked items only, says how many on its label, and is disabled while nothing is ticked
- [x] #4 Select all ticks every item found, Unselect all unticks everything; each is disabled when it has nothing to do
- [x] #5 An item not found cannot be ticked
- [x] #6 Nothing is ticked at the opening nor after a change of list; a sending that succeeds unticks everything, a refusal keeps the ticks
- [x] #7 In the sub-tab Favourites, the buttons and the links of a row keep their role and do not tick it
- [x] #8 Nothing overflows in a narrow window, in French and in English
- [x] #9 The result is compared with the mockup on a picture shown to the user
- [x] #10 Folding the panel of Move keeps the ticks
- [x] #11 In the panel of Move, the card of the hovered item opens above the panel: it hides no tile and no button of the panel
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
| 1 | 1 | rust-developer | POST /api/favourites/{name}/buffer takes the ids of the chosen entries, log, contract, golden files | 8ba699361 / 06107b795 | 4155 passed, 2 ignored (3306 unit, 796 integration, 53 golden), GATES OK without the mutations | done |
| 1 | 2 | frontend-developer | The ticks, the buttons, both places, texts, documents | 56f764e8c, 5b80def0b / b780bb70c | 4869 tests, 100 %, build OK | done, accepted by the user |
| 2 | 3 | frontend-developer | Folding the panel keeps the ticks | 131a99a33 / b780bb70c | 4872 tests, 100 %, build OK | done |
| 2 | 4 | orchestrator | Real try of the interface with the new server, on the reference saves | | every point right, buffer and log checked | done |
| 3 | 5 | frontend-developer | The card of a hovered favourite opens above the panel | fdbc266f9 | 4888 tests (698 unit, 3033 component, 1157 integration), 100 %, build OK | done, accepted by the user |
| 3 | 6 | doc-reviewer, orchestrator | Wording, test figures, two pictures and PDF of the guide | fb6798bd2, fc2ca1b45, fe9a9ad35, e96a80d76 and the two commits that follow it | | done |
| 4 | 7 | orchestrator | Merge into main, Groma | 565593f64, 786fdb379, e7fe189a4 | same code as the one checked by the runners | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | No checkbox: a click ticks the item, with the tick and the colours of the grids | user |
| 2026-12-30 | Nothing ticked at the start; everything is unticked after the sending | user |
| 2026-12-30 | Both places, in release 1.10 | user |
| 2026-12-30 | Layout of the mockup, with the number of the ticked items on the button | user |
| 2026-12-30 | The route takes the body `{ "entryIds": [...] }`, required: one single call, so that the answer still says what became of each item | orchestrator |

| 2026-12-30 | The result is accepted on its pictures, and its merge is agreed once everything is green | user |
| 2026-12-30 | Folding the panel keeps the ticks | user |
| 2026-12-30 | The card of a hovered favourite opens above the panel. Beside the tile, it hid the next one: a quick click on that tile fell on the card and ticked nothing | user, after the real try |

| 2026-12-30 | A card taller than the space above the panel scrolls; its band and the favourite lists stay visible | user |
| 2026-12-30 | On the Groma map, the ticks go with the Favourites interface, and the flow speaks of the ticked items. The group of four similar routes is accepted | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The player now chooses the favourites that go to the move buffer, in the Favourites sub-tab and in the Favourites panel of Move. A click ticks an item, with the look of a picked item of the grids. Select all and Unselect all stand beside. Put in the buffer sends the ticked items only, gives their number, and is disabled while nothing is ticked. The ticks stay when the panel is folded.

In the panel of Move, the card of the hovered item now opens above the panel. It used to hide the next tile. A card taller than this space scrolls.

`POST /api/favourites/{name}/buffer` now requires the body `{ "entryIds": [...] }`. The branch `feature/overlay` must follow this when `main` is merged into it. One log line gives the numbers of each sending.

Checks: front end 4888 tests, 100 % of lines and branches, build OK, on fdbc266f9; Rust 4155 passed, 2 ignored, GATES OK without the mutations, on 06107b795. The code of `main` after the merge is the same. The interface was also tried with the new server on a copy of the reference saves, with simulated mouse events. Groma lint: 0 new finding.

Merged by 565593f64. Ships in release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
