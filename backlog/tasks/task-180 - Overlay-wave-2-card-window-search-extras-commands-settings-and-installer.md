---
id: TASK-180
title: 'Overlay wave 2: card window, search extras, commands, settings and installer'
status: To Do
assignee: []
created_date: '2026-12-23T22:10:36Z'
updated_date: '2026-12-23T22:34:43Z'
labels:
  - frontend
  - backend
milestone: m-13
dependencies:
  - TASK-179
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 188000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Second wave: what moved out of the first wave (TASK-179) to keep it small: moving and pinning the card, several cards, recent searches, commands, the buffer and favourite buttons of the card, the settings of place, screen and shortcut, and the installer. Part of the overlay above the game (study and decisions: TASK-148; reference document: doc/design/overlay-study.md on feature/overlay). Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card window can be moved and pinned, and several cards can be open, up to the limit decided at the start of the wave
- [ ] #2 Recent searches are kept and offered again
- [ ] #3 Typing / lists the commands, each one arriving with the screen it opens
- [ ] #4 The settings view also edits the place (left, centre, right), the screen and the keyboard shortcut
- [ ] #5 The card has its Put in the buffer and Favourite buttons; nothing moves while the game runs
- [ ] #6 The setup installs d2r-overlay.exe, offers to install WebView2 when it is missing, and the licence notice and the manual test procedure are updated
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
