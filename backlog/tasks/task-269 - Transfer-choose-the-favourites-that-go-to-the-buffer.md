---
id: TASK-269
title: 'Transfer: choose the favourites that go to the buffer'
status: In Progress
assignee: []
created_date: '2026-12-30T13:23:00Z'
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
- [ ] #1 A click on a favourite found in the saves ticks it, a second click unticks it; the keyboard does the same
- [ ] #2 A ticked favourite has the look of a picked item of the grids: gold frame, gold background and the small gold tick; no empty box on the others
- [ ] #3 Put in the buffer sends the ticked items only, says how many on its label, and is disabled while nothing is ticked
- [ ] #4 Select all ticks every item found, Unselect all unticks everything; each is disabled when it has nothing to do
- [ ] #5 An item not found cannot be ticked
- [ ] #6 Nothing is ticked at the opening nor after a change of list; a sending that succeeds unticks everything, a refusal keeps the ticks
- [ ] #7 In the sub-tab Favourites, the buttons and the links of a row keep their role and do not tick it
- [ ] #8 Nothing overflows in a narrow window, in French and in English
- [ ] #9 The result is compared with the mockup on a picture shown to the user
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
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | POST /api/favourites/{name}/buffer takes the ids of the chosen entries, log, contract, golden files | | | in progress |
| 1 | 2 | frontend-developer | The ticks, the buttons, both places, texts, documents | | | in progress |
| 2 | 3 | runners, doc-reviewer | Merged branch | | | to do |
| 2 | 4 | orchestrator | Pictures and PDF of the guide, merge on the agreement of the user, Groma | | | to do |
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
<!-- SECTION:NOTES:END -->
