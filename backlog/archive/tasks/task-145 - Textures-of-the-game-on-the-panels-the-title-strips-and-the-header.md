---
id: TASK-145
title: Textures of the game on the panels, the title strips and the header
status: To Do
assignee: []
created_date: '2026-12-22T00:47:39Z'
labels:
  - frontend
dependencies:
  - TASK-104
priority: low
type: enhancement
ordinal: 153000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user gave three menu textures of the game on 2026-12-22: a dark stone, a light stone with a gold edge, a dark ornament band with a corner. A first trial on one screen (the Characters tab at 1440 x 900, not committed) put the dark stone under each panel, the ornament band under the title strips and the light stone under the header. The user wants to come back to it later.

The limit on the pictures of the game was lifted in TASK-104 on 2026-12-22.

What the trial showed: the grain of the stone reads well in the empty parts of a panel; the ornament band is stretched and repeated, its pattern gets blurred; the grids of items and the cards keep their plain black ground, the texture does not go under them.

The three textures are kept outside the repository, on the machine of the user, until this task starts.

Open points, to ask when the task starts: which texture goes where; clean sources at the right size (the pictures given are small crops); whether the grids and the cards take a texture too; the licence note for the pictures of the game.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The user has chosen where each texture goes, on a mockup of doc/design/ shown at 1440 px and at one wide screen
- [ ] #2 The textures kept are in the repository at a size that stays sharp at 3840 px of width, and listed with the sources and licences
- [ ] #3 The secondary text keeps a contrast of 7:1 on every textured ground
- [ ] #4 The shared base of the mockups and ui-design.md describe the textures and where they apply
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
