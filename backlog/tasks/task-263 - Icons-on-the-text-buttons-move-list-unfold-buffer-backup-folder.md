---
id: TASK-263
title: 'Icons on the text buttons: move, list, unfold, buffer, backup, folder'
status: In Progress
assignee: []
created_date: '2026-12-29T23:56:50Z'
updated_date: '2026-12-30T08:36:55Z'
labels:
  - frontend
milestone: m-15
dependencies: []
references:
  - backlog/assets/button-icons.png
priority: medium
type: enhancement
ordinal: 271000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-30, with screenshots of eight text buttons without an icon. The icons follow the drawing of the back button of TASK-261: thin lines and right angles.

![The icons chosen by the user, with the disabled state and the large buttons](/assets/button-icons.png)

| Button | Where | Icon |
|---|---|---|
| Move to… | bar of the selected items | from a cell to an arrow |
| Move to {owner} | bar of the selected items | the same |
| Add to a list… | bar of the selected items | star |
| Unfold all | Collection | lines that open |
| Fold all | Collection | lines that close |
| Put in the buffer | favourites panel, Favourites sub-tab | the icon of the buffer, already on the rows of the items |
| Empty the buffer | window of the buffer, Transfer › Move | the tray of the buffer with a cross instead of the arrow |
| Back up now | Backups | floppy disk |
| Open the backup folder | Backups | open folder |
| Open the log folder | Settings, two places | the same |
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Each button of the table has its icon on the left of its text, and the same action has the same icon everywhere
- [x] #2 The texts, the tooltips and the actions of these buttons do not change, and a screen reader ignores the icons
- [x] #3 An icon follows the colour of its button, also when the button is disabled
- [x] #4 The height of the buttons does not change, and no bar nor window overflows with the longest texts in French and in English
- [x] #5 The result is compared with the mockup on a screenshot shown to the user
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
| 1 | 1 | frontend-developer | The icons and the buttons, tests, documents | 29380a679 | 4813 tests (675 unit, 2994 component, 1144 integration), 225 files, 100 % of lines and branches, ledger empty, build OK | validated |
| 1 | 2 | frontend-developer | Smaller star, larger icon of the move | 7c2c58bb8, 353afa8dd | star: same figures. Move: runner on the merge | done |
| 2 | 3 | doc-reviewer, orchestrator | Wording of the documents, test figures | a35749ca8, 234288c4d | doc_links: 0 problem | done |
| 2 | 4 | guide pictures agent | Pictures of the guide that show these buttons, PDF | | | in progress |
| 3 | 5 | orchestrator | Merge, both runners on the merged result, Groma | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-30 | Column C of the mockup for Move to, Add to a list, Unfold all and Fold all | user |
| 2026-12-30 | Column A for Put in the buffer, Back up now and Open the backup folder | user |
| 2026-12-30 | The seven buttons and the same actions elsewhere | user |
| 2026-12-30 | A task of its own, in release 1.10, at once | user |

| 2026-12-30 | Development stopped a few minutes after its start: it resumes tomorrow | user |

| 2026-12-30 | Empty the buffer joins the task: the tray of the buffer with a cross (variant B of three). Neither the arrow that goes out, too close to Put in the buffer, nor the bin, which means a deletion in the application | user |

| 2026-12-30 | Development resumed | user |

| 2026-12-30 | Each button is about 25 px wider: in a narrow window some bars wrap earlier (Collection under 1340 px, character sheet under 1140 px, Transfer under 1300 px). Nothing overflows | shown to the user, accepted as it is |
| 2026-12-30 | Star of Add to a list about 15 % smaller | user |
| 2026-12-30 | Icon of Move to about 20 % larger | user |
<!-- SECTION:NOTES:END -->
