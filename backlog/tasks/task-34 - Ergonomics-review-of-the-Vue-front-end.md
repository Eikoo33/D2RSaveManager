---
id: TASK-34
title: Ergonomics review of the Vue front end
status: In Progress
assignee: []
created_date: '2026-12-16T19:02:02Z'
updated_date: '2026-12-21T10:28:38Z'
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
| 1 | 1 | frontend-developer | Three static mockups of the Characters tab in a look inspired by D2R (carved, gold line, quiet), outside git; the user chooses the graphic direction | none | | in progress |
| 2 | 2 | orchestrator, frontend-developer | Review of the readability and of the journeys of the Characters tab: numbered findings with screenshots, sorted by the user | | | to do |
| 3 | 3 | to define | The findings and the direction kept become Backlog tasks | | | to do |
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
<!-- SECTION:NOTES:END -->
