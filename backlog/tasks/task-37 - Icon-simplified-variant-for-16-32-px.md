---
id: TASK-37
title: 'Icon: simplified variant for 16 / 32 px'
status: In Progress
assignee: []
created_date: '2026-12-16T19:02:10Z'
updated_date: '2026-12-21T08:53:19Z'
labels:
  - frontend
  - installer
milestone: m-10
dependencies: []
references:
  - installer/windows/make_icon.py
type: enhancement
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The browser tab (favicon.svg) and the 16 and 32 px entries of the .ico show the detailed drawing (chest and flame) reduced, hard to read at that size. A simplified drawing for the small sizes, used by the tab and by those .ico entries (installer/windows/make_icon.py). The multi-size .ico (16 to 256 px) already exists and is embedded in the setup and the executables (checked on 2026-12-14).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The drawing of the small icon is chosen by the user among candidates shown at 16, 24 and 32 px
- [ ] #2 The 16, 24 and 32 px entries of d2r-save-manager.ico show the simplified drawing; the 48, 64 and 256 px entries keep the detailed one
- [ ] #3 The browser tab shows the simplified drawing; the logo of the header and the About window keep the detailed one
- [ ] #4 The icon of the notification area (tray-32.rgba) shows the simplified drawing
- [ ] #5 make_icon.py writes every file from the two drawings in one run, and the two copies of the .ico stay identical (build.sh)
- [ ] #6 windows-installer.md, architecture.md, frontend.md and ui-design.md describe the two drawings and where each one is used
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
| 1 | 1 | frontend-developer | Four candidate drawings and a comparison sheet at 16, 24 and 32 px, outside git; the user chooses | | | in progress |
| 2 | 2 | frontend-developer | The chosen drawing as a file of the front end; the browser tab uses it | | | to do |
| 2 | 3 | rust-developer | make_icon.py draws the small sizes and tray-32.rgba from the simplified drawing; .ico and tray icon regenerated | | | to do |
| 3 | 4 | developers, doc-reviewer | Documents; user guide screenshots when the tab or the icon shows on them | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | Task launched in parallel with TASK-86, on the branch feature/small-icon | user |
| 2026-12-21 | The simplified drawing replaces the detailed one at 16, 24 and 32 px in the .ico | user |
| 2026-12-21 | It is also used by the browser tab and by the icon of the notification area; the logo of the header and the About window keep the detailed drawing | user |
| 2026-12-21 | Milestone 1.7 | user |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | First sheet of four candidates (chest outlined, chest full frame, gem in the arrow, solid gold chest): none kept, the user prefers the look of the current icon. A second sheet is drawn with candidates closer to it (flames, chest, gem, gold frame) | user |
| 2026-12-21 | The 24 px size gets a drawing of its own, traced on a grid of 24 | user |
| 2026-12-21 | The browser tab points to the simplified drawing through its own file; the logo of the header keeps favicon.svg | orchestrator |
| 2026-12-21 | Finding: tray-32.rgba is written by no script (added by hand, same drawing as the 32 px entry of the .ico); make_icon.py will write it | developer |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | Second sheet (E flat flames, F with the gold arc, G original cropped, H gradient flames): candidate E chosen, one tracing per size (16, 24, 32 px), no arc at any size | user |
| 2026-12-21 | The browser tab is served by PNG files of 16 and 32 px rendered from the tracings, since a browser prefers an SVG icon when both are declared | orchestrator |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | Increment 2 at 5692e56a: favicon-16.svg, favicon-24.svg, favicon-32.svg; the tab declares only the PNG icons of 16 and 32 px; test indexHtml.test.ts | developer |
| 2026-12-21 | Increment 3 at 6175da39: make_icon.py reads one drawing per size and writes the two .ico, tray-32.rgba and the tab PNGs in one run; 48, 64 and 256 px entries unchanged byte for byte; developer run: GATES OK | developer |
| 2026-12-21 | CLAUDE.md pitfall of the icon updated on the branch at 1ce38162; runners in progress on 1ce38162 | orchestrator |
<!-- SECTION:NOTES:END -->
