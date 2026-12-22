---
id: TASK-151
title: Textures of variant B in the graphic base of the application
status: In Progress
assignee: []
created_date: '2026-12-22T20:32:48Z'
updated_date: '2026-12-22T21:15:42Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies:
  - TASK-150
  - TASK-104
references:
  - doc/design/textured-mockup/README.md
type: enhancement
ordinal: 159000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Bring the look of variant B of the textured mockup (doc/design/textured-mockup/textured-b.html, approved by the user on 2026-12-22) into the shared graphic base, so that every tab gets it. Part of the graphic overhaul (user request, 2026-12-22). Textures: the seven CC0 tiles of the mockup, fetched on the internet, never from the game files. The tabs of the header and the secondary tabs stay without plate (user decision). Order: after TASK-105, TASK-117 and TASK-121 are merged into main, before the next layout tasks, because it touches the styles shared by all tabs (choice of the orchestrator). Questions to ask the user at launch: credit of the textures in the About window (CC0 does not require it); ornament band kept as it is or drawn again; stone as dark as the mockup or lighter.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Page background, windows, title bands, buttons, grid cells, header, windows of the left, dividers and floating cards carry the textures of variant B in every tab
- [ ] #2 The tabs of the header and the secondary tabs have no plate: plain small capitals, gold line and gem of the open tab
- [ ] #3 Every text reaches a contrast of 4.5:1 on its textured background, measured on the pages
- [ ] #4 The tiles stay sharp at the page zoom of 1.45 and show no visible repeat at 3840 x 2160
- [ ] #5 The tiles ship with the application and their sources and licences are listed in the documentation
- [ ] #6 Screenshots at 1440, 1100 and 3840 px are compared with textured-b-1440.png before the merge
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
