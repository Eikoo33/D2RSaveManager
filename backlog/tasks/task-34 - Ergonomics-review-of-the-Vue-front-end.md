---
id: TASK-34
title: Ergonomics review of the Vue front end
status: Done
assignee: []
created_date: '2026-12-16T19:02:02Z'
updated_date: '2026-12-21T12:29:00Z'
labels:
  - frontend
dependencies: []
type: enhancement
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User's idea (2026-12-08), before a possible Tauri desktop client: journeys, readability, consistency of the views, with the frontend-design skill. The findings become ideas to validate one by one with the user before any development.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Three static mockups of the Characters tab in a look inspired by D2R (A carved, B gold line, C quiet), outside git; the user chooses the graphic direction | none | | done |
| 1 | 1b | frontend-developer | Mockups D and D2: the header of A on the windows of B, without the carved outer frame; D2 has the main action as a slab with gems | none | | done |
| 2 | 2 | orchestrator, frontend-developer | Review of the readability and of the journeys of the Characters tab: 14 numbered findings, each decided by the user | none | | done |
| 2 | 2b | frontend-developer | Mockup E: D2 with the decisions of the review; kept by the user | none | | done |
| 3 | 3 | orchestrator | The direction and the decisions kept become Backlog tasks of milestone 1.8: TASK-104 (graphic base of the whole application), TASK-105 (Characters tab), TASK-106 to TASK-110 (review of each other tab) | none | | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | What bothers the user today: the readability, the journeys, and the graphic look, found much too close to the default look of a Vite application. The user wants an interface that looks like the interfaces of D2R | user |
| 2026-12-21 | The review starts with one tab, as a trial of its format, before the others | user |
| 2026-12-21 | The review judges the application in the browser only; the Tauri desktop client (TASK-41) is not taken into account | user |
| 2026-12-21 | To settle before any drawing: how far the look follows D2R. The application ships its own drawings; the textures, frames and fonts of the game are not copied (rights of the game) | orchestrator |

| Date | Decision or finding | By |
| --- | --- | --- |
| 2026-12-21 | The task starts with mockups of the graphic direction on the Characters tab, before the review of the readability and of the journeys | user |
| 2026-12-21 | References looked at on the web: the main menu and a dialog of D2R (blizzplanet, settings UI article) and a comparison board of Blizzard (technical alpha news): near-black panels, gold double-line frames with corner flourishes, title strips in letter-spaced display capitals, stone slab buttons with gem studs, carved outer frames | orchestrator |
| 2026-12-21 | Limits given to the mockups: original drawings only, no texture, frame nor font of the game; free fonts (OFL or Apache) shipped with the application; body text readable for long sessions | orchestrator |

| Date | Decision on the mockups and on the 14 findings of the Characters tab | By |
| --- | --- | --- |
| 2026-12-21 | Graphic direction: a mix of A and B. The top menu of A is kept (slab tabs). The carved frame around the work area under the menu is refused. The windows are those of B | user |
| 2026-12-21 | Buttons: mockup D2. The main action of a screen is a slab with gems, the other buttons keep the gold hairline | user |
| 2026-12-21 | Finding 1, the game mode written twice in the header: nothing changes | user |
| 2026-12-21 | Finding 2, the counters in the header: nothing changes | user |
| 2026-12-21 | Finding 3, the right column mostly empty: the item card floats next to the clicked item, without a column | user |
| 2026-12-21 | Finding 4, tall list cards: one line per character | user |
| 2026-12-21 | Findings 5 and 13, the date and the "Files:" line: the date leaves the list card and stays in the sheet alone | user |
| 2026-12-21 | Finding 6, the filters of the list: a label above each list, with short values | user |
| 2026-12-21 | Finding 7, "Select all / Unselect all": nothing changes | user |
| 2026-12-21 | Finding 8, the "Room left for" strip: a short help line stays visible under it | user |
| 2026-12-21 | Finding 9, the hover of the free spots: the outline alone, with a very light fill | user |
| 2026-12-21 | Findings 10 and 12, the grids side by side and the wrapped property lines: settled by the floating card, which gives its column back to the sheet | orchestrator |
| 2026-12-21 | Finding 11, the reds under the contrast goal: the red of the game is used | user |
| 2026-12-21 | Finding 14, the "Locations" sidebar: a fixed width that never shrinks | user |
| 2026-12-21 | Fonts of the mockups: Cinzel for the titles, Source Sans 3 for the text and the numbers, both under the OFL | developer, to be accepted by the user |

| Date | Decision on mockup E | By |
| --- | --- | --- |
| 2026-12-21 | Mockup E is kept as the base of the Characters tab: D2 with the decisions of the review | user |
| 2026-12-21 | The floating item card opens next to the clicked item, as in the game, even when it covers the other grid | user |
| 2026-12-21 | The red of the game is #ff4d4d (R 255, G 77, B 77), the red of the game's colour table given by the D2R Data Guide; the HD profile of the game gives a red of R 252. Its contrast is 5.4 to 6.2:1 on the backgrounds of the mockup, under the goal of 7:1, accepted since the user asked for the red of the game | user for the choice, orchestrator for the value |

| Date | Decision on what follows | By |
| --- | --- | --- |
| 2026-12-21 | The work is split in two: first the graphic base common to every tab, then the layout of the Characters tab | user |
| 2026-12-21 | These tasks go to release 1.8 | user |
| 2026-12-21 | Every other tab gets the same review, one task per tab, after the Characters tab | user |

| Date | Decision on the end of the task | By |
| --- | --- | --- |
| 2026-12-21 | Mockup E is copied into the repository, in doc/design/characters-tab-mockup/, and the task is closed | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The review of the Characters tab is done, as a trial of its format. Five mockups were drawn outside git (A carved, B gold line, C quiet, then D and D2). The user kept mockup E: the header of A, the windows of B, the main action as a slab with gems, and the decisions on the 14 findings of the review. Mockup E is in the repository, in doc/design/characters-tab-mockup/ (commit 2510a870 on main). No code of the application changed, so no runner was involved and the task ships in no release by itself. What follows is in release 1.8: TASK-104 (graphic base of the whole application), TASK-105 (Characters tab), TASK-106 to TASK-110 (review of each other tab). Known limit: the red of the game, #ff4d4d, is under the contrast goal of 7:1 (5.4 to 6.2:1), accepted by the user.
<!-- SECTION:FINAL_SUMMARY:END -->
