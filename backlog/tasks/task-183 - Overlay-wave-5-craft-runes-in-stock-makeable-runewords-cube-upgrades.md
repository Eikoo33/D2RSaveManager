---
id: TASK-183
title: 'Overlay wave 5: craft (runes in stock, makeable runewords, cube upgrades)'
status: To Do
assignee: []
created_date: '2026-12-23T22:10:51Z'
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
ordinal: 191000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Fifth wave: what can be made with the runes owned. Shown in the overlay and in the ordinary application. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The runes in stock are counted over every owner
- [ ] #2 The runewords that can be made, and those one rune short, are listed with the free socketed base that fits
- [ ] #3 The cube recipes table is embedded with its licence, and the rune upgrades possible with the stock are listed
- [ ] #4 Each rule has its source in business-rules.md and is also shown in the ordinary application
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
