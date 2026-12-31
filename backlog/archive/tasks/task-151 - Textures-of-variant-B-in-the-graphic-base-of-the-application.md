---
id: TASK-151
title: Textures of variant B in the graphic base of the application
status: Done
assignee: []
created_date: '2026-12-22T20:32:48Z'
updated_date: '2026-12-23T08:24:50Z'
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
- [x] #1 Page background, windows, title bands, buttons, grid cells, header, windows of the left, dividers and floating cards carry the textures of variant B in every tab
- [x] #2 The tabs of the header and the secondary tabs have no plate: plain small capitals, gold line and gem of the open tab
- [x] #3 Every text reaches a contrast of 4.5:1 on its textured background, measured on the pages
- [x] #4 The tiles stay sharp at the page zoom of 1.45 and show no visible repeat at 3840 x 2160
- [x] #5 The tiles ship with the application and their sources and licences are listed in the documentation
- [x] #6 Screenshots at 1440, 1100 and 3840 px are compared with textured-b-1440.png before the merge
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 groma scan and groma lint run after the merge and reported
- [x] #4 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Style layer textures.css after style.css, the seven tiles in frontend/src/assets/textures/, class side for the side windows in worn metal, guard test of the layer | 6dfacd73, 17a0db84, c9828ed7 / 45081d5e | PASS, 2735 tests in 118 files | Done |
| 2 | 2 | frontend-developer | Ornament band on the title of a dialog | cd83e44b / 45081d5e | PASS | Done |
| 3 | 3 | writer, doc-reviewer | Documents: ui-design.md (Textures), frontend.md, architecture.md, testing.md, windows-installer.md; then llm.md, doc/index.md, README of the mockup, licences of the tiles in the README | 84ae0f49, db84a468, 04b6a8dc / 1bb94fd7 | documents only | Done |
| 4 | 4 | frontend-developer | Buffer button of a row without the stone plate, like the star | 9bc94856, 858bd7d9 (docs) / 1bb94fd7 | PASS, 3138 tests in 131 files | Done |
| 5 | 5 | orchestrator | Screenshots of every tab at 1440, 1100 and 3840 px compared with textured-b-1440.png; contrast of every text measured on 14 pages | - | see the checks table | Done |
| 5 | 6 | doc-reviewer | Wording of ui-design.md (Textures read whole), frontend.md, architecture.md, README.md, README of the mockup | cc90457d / 1bb94fd7 | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-22 | The task is launched now, in parallel with TASK-105, 117 and 121, instead of after their merge | user |
| 2026-12-22 | No credit of the textures in the About window; sources and licences in the documentation only | user |
| 2026-12-22 | The ornament band is kept as in the mockup | user |
| 2026-12-22 | The stone stays as dark as the mockup | user |
| 2026-12-22 | The textures are a separate style layer (textures.css after style.css), so that the branches of the layout tasks, which change style.css, merge without conflict | orchestrator |
| 2026-12-22 | A surface with text that the mockup did not measure (toast, dialog, menu, table, field) stays flat and dark | orchestrator |

State saved on 2026-12-23: the work of this task validated so far is merged into main (local, not pushed), its branch is at the tip of main and its worktree removed. Front runner on main content: 3136 tests in 131 files, 100% lines and branches; Rust GATES OK, 3349 tests. Left before Done: the documents of the task, their wording review, the screenshots compared with the mockup, the tables of this record.

Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-22 | The ornament band also goes on the title of a dialog | user |
| 2026-12-22 | Confirmation dialogs (DialogHost) have no title strip, so no band | orchestrator, told to the user |
| 2026-12-23 | The star and the buffer button of a row are alike: both without the stone plate | user |
| 2026-12-23 | The Backups tab keeps its four windows in stone, none in worn metal | user |
| 2026-12-23 | Contrast accepted as measured: the grey text of the small buttons on stone (Show more) reaches 4.81 on 90 % of its plate and 4.26 on its lightest grains; nothing changed | user |
| 2026-12-23 | The backgrounds that the textures cover (App.vue .top, body, primary, window-title, card-band, subtabs of style.css, .cells of ItemGrid) stay: they are the fallback when a tile does not load | orchestrator |

| Check | Result |
|---|---|
| Front runner on the merged result | PASS, 3148 tests in 131 files, 100% lines and branches (a4d76675) |
| Rust runner | GATES OK, 3349 tests (b3119597; backend unchanged since, git diff empty) |
| Contrast on the pages, 1440 x 900, 14 pages (Characters, sheet, card, mule sheet, Items, card, open group, star menu, Collection, Transfer, Backups, Scans, Settings, About) | every enabled text at 4.5:1 or more on 90 % of the pixels behind it; lowest 4.81 (Show more), then 5.22 (red name); two disabled buttons under 4.5 (exempt) |
| Screenshots 1440, 1100, 3840 px against textured-b-1440.png | same look; tiles sharp at the zoom of 1.45, no visible repeat at 3840 x 2160 |
| doc_links.py | 0 problems |
| groma scan and lint, after the merge | scan ok; lint 30 findings, 30 accepted, 0 new; 25 new front components wait for the curation, put off by the user until the layout tasks end |

The Definition of Done item about the user guide is removed: the guide, its screenshots and its PDF follow in TASK-147 (user decision of 2026-12-22 for the layout tasks).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The seven CC0 tiles of variant B dress the page, the windows, the title bands, the buttons, the grid cells, the header, the side windows, the dividers and the floating cards, in a style layer of its own (frontend/src/textures.css) over style.css. The tabs keep no plate. The star and the buffer button of a row keep the flat dark frame. Contrast measured on 14 real pages: every enabled text reaches 4.5:1 on 90 % of its background, the lowest being 4.81; the user accepted the 4.26 reached on the lightest grains under the small stone buttons. Runners: front 3148 tests in 131 files, 100% lines and branches; Rust GATES OK, 3349 tests. Merge commits into main: 45081d5e, then 1bb94fd7 for the documents and the buffer button. Ships in release 1.8. The user guide follows in TASK-147.
<!-- SECTION:FINAL_SUMMARY:END -->
