---
id: TASK-25
title: Collection tracking (Holy Grail)
status: To Do
assignee: []
created_date: '2026-12-16T19:01:40Z'
updated_date: '2026-12-18T15:01:29Z'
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

| 2026-12-18 | Study of the Chronicle (read-only, on the reference shared stash and on the user's): the tab of type 2 of a version 105 shared stash holds it. Body after the 64-byte tab header: 24 bytes of header (magic c0 ed ea c0, a 16-bit version 1, three 16-bit counts: 126, 363 and 20 in the user's file), then records of 10 bytes: a 16-bit value of unknown meaning (0 for every runeword; 3021, 3062, 3060… elsewhere, not found in the embedded string tables: perhaps the source of the drop), a 32-bit date in minutes since 1970 (2026-02-12 to 2026-11-18 in the user's file), a 32-bit identifier | orchestrator |
| 2026-12-18 | Identifiers of the Chronicle: the first block matches the column *ID of setitems.txt (125 of 126), the second the column *ID of uniqueitems.txt (362 of 363), the third the string identifier of a runeword name (Insight 20568, Spirit 20635, Coven 27650…). One record sits one place off at each boundary and 6 empty records end the tab: the exact bounds of the blocks are to settle when reading it for real. No rune, no character name. The column disableChronicle of both tables (5 set items, 24 uniques) marks what the game leaves out of its own Chronicle | orchestrator |
| 2026-12-18 | Consequence: the take-over of what exists can give a date to each set item, unique and runeword of the Chronicle, but not who found it; the runes and the 'who' can only come from the scan of the characters. Today read_d2i (d2r-save stash.rs) skips this tab (TabKind::Chronicle, no item list) | orchestrator |
<!-- SECTION:NOTES:END -->
