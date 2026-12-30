---
id: TASK-264
title: >-
  Icons on the other action buttons: restore, collection, folder, filters,
  export, scan
status: Done
assignee: []
created_date: '2026-12-30T08:50:57Z'
updated_date: '2026-12-30T13:37:45Z'
labels:
  - frontend
milestone: m-15
dependencies:
  - TASK-263
references:
  - backlog/assets/button-icons-collection.png
  - backlog/assets/button-icons-others.png
priority: medium
type: enhancement
ordinal: 272000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User remark of 2026-12-30, after TASK-263: the button "Restore a backup…" of the Collection has no icon. The user wants an icon on every action button that has none yet.

Restore, and its two neighbours of the Collection. The user chose A, the clock that goes back:

![Three icons for Restore, with the calendar and the bin on its neighbours](/assets/button-icons-collection.png)

The other buttons. The user chose column A, except "Open Move", which takes column B:

![Two icons for each of the other buttons](/assets/button-icons-others.png)

| Button | Where | Icon | State |
|---|---|---|---|
| Restore a backup… | Collection | clock that goes back | chosen |
| Restore | windows that restore a character or a collection | the same | chosen |
| New dated collection | Collection | calendar with a plus | chosen |
| Delete the dated collection | Collection | the bin of BinIcon | chosen |
| New folder | Characters | folder with a plus | chosen |
| Back to the active characters | sheet of an archived character | the crossed arrows of the active characters, as in the column of the folders | chosen |
| Full export | Items | file with an arrow down | chosen |
| Reset the filters | Items | funnel with a cross | chosen |
| Open Move | Favourites sub-tab | arrow in a frame (column B): this button opens a screen and moves nothing | chosen |
| Remove from the list | Favourites sub-tab | cross | chosen |
| Add | Favourites sub-tab, window Add items | plus | chosen |
| Default message | Backups, settings of Git | arrow that goes back | chosen |
| Scan now | Scans | round arrow, the sign of Scan in the header | chosen |
| Refresh | Settings, Log tab | the same round arrow | chosen |
| Export the data… | Settings, Data tab | file with an arrow down | chosen |
| Import data… | Settings, Data tab | file with an arrow up | chosen |

The buttons of the dialogs keep no icon: Cancel, Close, Save, Create, Move.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The icons of the buttons New dated collection and Delete the dated collection are asked to the user before the development
- [x] #2 Each button of the table has its icon on the left of its text, drawn by ButtonIcon, and the same action has the same icon everywhere
- [x] #3 The + written in New folder and in Add is replaced by the icon
- [x] #4 The tooltips and the actions of these buttons do not change, and a screen reader ignores the icons
- [x] #5 The height of the buttons does not change, and no bar nor window overflows with the longest texts in French and in English
- [x] #6 The result is compared with the mockups on a screenshot shown to the user
- [x] #7 Remove from the buffer, Retry, Reload and Create a favourite list have the icon of the same action elsewhere
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | The icons in ButtonIcon, the buttons of the table, tests, documents, pictures to show | 5c42299ff / cc0d3fd34 | 4827 tests, 100 %, build OK | done, accepted by the user |
| 1 | 2 | frontend-developer | Icons on Remove from the buffer, Retry, Reload and Create a list | 03e058bad / cc0d3fd34 | 4827 tests, 100 %, build OK | done |
| 2 | 3 | doc-reviewer, orchestrator | Wording of the documents, test figures | fedee515a, a48874097, 004167e6a, 6450f6a0c, b29f64cb6 | | done |
| 2 | 4 | orchestrator | Pictures of the guide and its PDF | dfb668c5d, 8959b6337 | | done |
| 3 | 5 | orchestrator | Merge on the agreement of the user, both runners on the merged result, Groma | cc0d3fd34, map e8fed3727 | front 4833 tests (675 unit, 3011 component, 1147 integration), 100 % of lines and branches, build OK, on fec564f2e; Rust 4151 passed, 2 ignored (3302 unit, 796 integration, 53 golden), GATES OK without the mutations, on 8a290448a (same backend) | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | Restore: the clock that goes back (variant A of three), on every button that restores | user |
| 2026-12-30 | Every action button without an icon, in release 1.10 | user |
| 2026-12-30 | Column A for the other buttons, column B for Open Move | user |
| 2026-12-30 | The task is noted with its mockups and taken up later. The two other buttons of the Collection stay to be chosen | user |

| 2026-12-30 | New dated collection: the calendar with a plus, as on the mockup | user |
| 2026-12-30 | Delete the dated collection: the bin | user |
| 2026-12-30 | Open Move keeps column B, every other button column A: confirmed | user |
| 2026-12-30 | The choice "+ New folder…" of the menu Move to keeps its +: a list of choices cannot hold an icon | orchestrator |

| 2026-12-30 | The icons are accepted on the running application and its pictures | user |
| 2026-12-30 | Some bars wrap earlier in a narrow window, and the first row of Add items is taller at 1280 px and less in French: accepted as it is | user |
| 2026-12-30 | Three more places get an icon: the cross on Remove from the buffer, the round arrow on Retry and Reload, the plus on Create a list | user |
| 2026-12-30 | Period, Show more, Details, Change, Switch, Rename, Dismiss and the buttons of the dialogs keep no icon | user |

| 2026-12-30 | On the Groma map, the shared icons go with the shared interface parts | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Every action button that had no icon now has one, on the left of its text, drawn by `ButtonIcon`. The same action has the same icon everywhere. Remove from the buffer, Retry, Reload and Create a list got theirs too. The user tried the result on a test server and accepted it.

Some bars wrap earlier in a narrow window: accepted by the user.

Checks on the merged result, the same tree as `main` at fc7e44e50: front 4833 tests (675 unit, 3011 component, 1147 integration), 100 % of lines and branches, build OK, on fec564f2e; Rust 4151 passed, 2 ignored (3302 unit, 796 integration, 53 golden), GATES OK without the mutations, on 8a290448a (same backend). Groma scan and lint: 0 new finding.

Merged by cc0d3fd34. Ships in release 1.10.
<!-- SECTION:FINAL_SUMMARY:END -->
