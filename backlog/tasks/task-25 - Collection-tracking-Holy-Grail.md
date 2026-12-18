---
id: TASK-25
title: Collection tracking (Holy Grail)
status: To Do
assignee: []
created_date: '2026-12-16T19:01:40Z'
updated_date: '2026-12-18T14:40:18Z'
labels:
  - backend
  - frontend
  - game-data
dependencies: []
type: feature
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Show the uniques, set items, runes and runewords found and missing, with a percentage of the collection (the 'Holy Grail' of the players). Decisions taken with the user on 2026-12-18, before any development: see the notes. Not started; no milestone chosen yet. First step when it starts: a spike that checks whether the shared stash of the recent saves (version 105) holds a Chronicle of the finds kept by the game, as another tool (D2R Arcane Tracker) says, and what it gives (item, date, character).
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The collection counts the uniques, the set items, the runes and the runewords. An ethereal variant (each unique counted normal and ethereal) is kept as an idea for later, not in the first version | user |
| 2026-12-18 | An item found one day stays counted after it is sold, lost or destroyed: the application remembers each item seen, with the date of the first time | user |
| 2026-12-18 | Softcore and hardcore are two separate collections | user |
| 2026-12-18 | At the first start with the feature (first install or update), the user chooses: a new collection from scratch, or a scan of what exists. The scan of what exists reads the Chronicle of the game with everything it gives (date, who…), then scans every character to complete, those items getting a special status ('found before' or similar) | user |
| 2026-12-18 | A new tab 'Collection' in the header | user |
| 2026-12-18 | A wall of item images grouped by category: found in colour, missing greyed, with a filter missing / found | user |
| 2026-12-18 | Statistics: global percentage and per category, last finds, progress over time | user |
| 2026-12-18 | A new find shows a small badge on the Collection tab with the number of novelties; the number is cleared when the tab is consulted | user |
| 2026-12-18 | Seen elsewhere (D2R Arcane Tracker, TheHolyGrail, d2-holy-grail, Maxroll): totals differ between tools (502 or 506 uniques and set items; 381 + 127 + 33 runes + 93 runewords = 634 in Arcane Tracker); our list comes from the embedded game tables | orchestrator |
| 2026-12-18 | Still open: the milestone, the exact categories of the wall, what 'who' and the date are when the Chronicle does not give them, the old dated backups (not asked for) | orchestrator |
<!-- SECTION:NOTES:END -->
