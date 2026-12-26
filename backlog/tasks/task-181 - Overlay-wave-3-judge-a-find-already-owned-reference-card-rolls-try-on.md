---
id: TASK-181
title: 'Overlay wave 3: judge a find (already owned, reference card, rolls, try-on)'
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:41Z'
updated_date: '2026-12-26T15:11:13Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-13
dependencies:
  - TASK-180
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 189000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Third wave: the rules that tell whether a found item is worth keeping. They are shown in the overlay and in the ordinary application. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Searching a unique or set item answers in one line: how many copies are owned, or never found
- [ ] #2 The ranges of the variable values of a unique or set item are served from the game tables, with their source in business-rules.md
- [ ] #3 An item never found has a reference card built from the game tables alone, with its ranges
- [ ] #4 The score of the rolls of an item is defined with the user, documented and shown in the Rolls tab of the card
- [ ] #5 The try-on compares the statistics of a character with the item in place of the worn one, and says whether the character can wear it
- [ ] #6 The pieces of a set and their owners are shown in the card
- [ ] #7 Each rule is also shown in the matching screen of the ordinary application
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
| Date | Decision | By |
|---|---|---|
| 2026-12-26 | Wave 3 is launched; the questions are asked later. The increments that need no decision are built first. | user |
<!-- SECTION:NOTES:END -->
