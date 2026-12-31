---
id: TASK-212
title: 'Front end: components sorted into sub-folders by screen'
status: Done
assignee: []
created_date: '2026-12-27T12:01:40Z'
updated_date: '2026-12-27T19:04:54Z'
labels:
  - frontend
milestone: m-12
dependencies:
  - TASK-27
type: refactor
ordinal: 220000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The folder frontend/src/components holds 151 components (274 files with their tests) at one level. The user finds it too crowded (2026-12-27) and wants them sorted into sub-folders.

Decisions of the user (2026-12-27):
- sorted by screen: one sub-folder per part of the application (character sheet, stash, Collection, item search, backups, settings, overlay...);
- done on main right after the aura branch of 1.9 (TASK-27) is merged, before the release 1.9; main is then merged once into feature/overlay.

Open points, asked when the task is launched:
- where the components shared by several screens go (proposal of the orchestrator: a sub-folder common/ for a component used by at least two screens);
- the list 'file -> folder' is shown to the user and approved before any move.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The user has approved the list 'file -> folder' before any move
- [x] #2 No component, test or style file stays at the root of frontend/src/components unless the approved list says so
- [x] #3 Each test file sits beside its component, and every import is updated
- [x] #4 No behaviour changes: the front tests keep their count and pass, the coverage gate has no gap, the build shows no chunk warning
- [x] #5 frontend.md, architecture.md, the procedures and CLAUDE.md name the new paths (checked with grep on the moved names)
- [x] #6 main is merged into feature/overlay after the move, with the overlay components in their folder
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
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 0 | list | frontend-developer | list file -> folder of the 236 files, questions for the user | | | approved by the user |
| 1 | 1 | frontend-developer | guard tests that read the components at any depth; no two components of the same name | 3e375fd6 / 2283baa3 | with 2 | merged |
| 1 | 2 | frontend-developer | 236 files moved with git mv into 20 folders, imports, two lines of groma-accepted.txt | ad2f3d48 / 2283baa3 | front GREEN, 4290 tests in 166 files, gate 196 files, build identical (752 files, 23 JS chunks, 2 CSS) | merged |
| 1 | 3 | frontend-developer, doc-reviewer | 14 documents, section Folders of the components of frontend.md, CLAUDE.md | 462e05ce, 8580bbe0, 8b90568e, e0b029dc / 2283baa3 | doc_links 0 problems | merged |
| 2 | 4 | rust-developer, frontend-developer | main merged into feature/overlay: 40 conflicts, the 40 files of the overlay moved into overlay/, common/item-card/, collection/ and settings/, golden files regenerated, user guide PDF regenerated | e7ebcd1a on feature/overlay | GATES OK, 4287 passed, 3 ignored; front GREEN, 5199 tests in 189 files, gate 242 files, build ok | merged, pushed |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | Sub-folders in common/ (owner, item-card, item-layout, item-list, item-move) and in character-sheet/ (skills, statistics) | user |
| 2026-12-27 | The parts of the item move shared by several screens go to common/item-move/ | user |
| 2026-12-27 | transfer/ has two sub-folders, move/ and favourites/ | user |
| 2026-12-27 | SlottedText, ExternalIcon, DialogHost, ViewLoading and ViewFailed go to common/ | user |
| 2026-12-27 | Release 1.9; the moves are made on main after the merge of TASK-27 | user |
| 2026-12-27 | The eight remaining doubts keep the folder of the list: SkillDetails, StatSources, StashTabs, MoveMenu, FreeSpacePanel, CollectionPicture, SheetItems, CarryConflicts | user |
| 2026-12-27 | The lines of groma-accepted.txt that name a component are rewritten with the new paths (two lines, not three) | user |
| 2026-12-27 | StashTabs and FavouritesPanel go to transfer/move/; only TransferView stays at the root of transfer/ | developer, accepted by the user |
| 2026-12-27 | Two components never have the same name, even in two folders; a guard test keeps it | developer, accepted by the user |
| 2026-12-27 | CLAUDE.md names the rule of the folders | user |

| Check | Result |
|---|---|
| Front runner on wt/t212 | GREEN, 4290 tests in 166 files (4284 before, 6 guard tests added), gate 196 files, no chunk warning |
| Build before / after | same 752 files, JS, CSS and index.html identical apart from the hashes |
| Backend | not touched on main |
| groma scan / lint after the merge into main | created 126, refreshed 135 (9b09911c); 30 findings, 30 accepted, 0 new, 0 stale |
| Merge into feature/overlay | GATES OK 4287 / 3; front 5199 tests in 189 files, gate 242 files |
| User guide | no screen changes; PDF regenerated on feature/overlay because both sides had changed the guide |
| Left | .groma of feature/overlay still names the old paths of the overlay components: a scan there is to do; the sentences written during the merge were not reviewed by doc-reviewer |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The 236 files of frontend/src/components are sorted into 20 folders, one per screen, with common/ for what several screens share. Guard tests read the components at any depth and refuse two components of the same name. No behaviour changes: same tests plus six guard tests, same build. Documents: frontend.md (section Folders of the components), architecture.md, testing.md, ui-design.md, rules-implementation.md, frontend-character-sheet.md, eight procedures, CLAUDE.md. Merge commit 2283baa3 on main, ships in 1.9. main is merged into feature/overlay (e7ebcd1a), with the overlay components in their folders.
<!-- SECTION:FINAL_SUMMARY:END -->
