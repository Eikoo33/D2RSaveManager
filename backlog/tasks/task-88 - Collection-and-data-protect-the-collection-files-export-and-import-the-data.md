---
id: TASK-88
title: 'Collection and data: protect the collection files, export and import the data'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-19T19:03:04Z'
updated_date: '2026-12-20T11:50:27Z'
labels:
  - backend
  - frontend
  - docs
milestone: m-10
dependencies: []
type: enhancement
ordinal: 96000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The collection of each game mode lives only in the data folder (collection/<mode>.json). Checked in the code: a save backup copies only the files of the readable characters and the shared stashes of each mode (backup::mode_files::files_by_mode) into the dated folder of the mode, and the git sync commits only the saves folder (git add / commit limited to it). Nothing covers the data folder: a lost or damaged data folder loses the collection (on Reign of the Warlock the Chronicle rebuilds most of it, on Expansion nothing does), the favourite lists, the settings and the histories.

Goal, in two parts (user decisions of 2026-12-20, one task, one branch):

(A) Collection copied at each backup. Each save backup also copies the collection of each started game mode into the dated folder of that mode in the backup folder; the Collection tab lists the copies of the mode shown and restores one, after a confirmation that compares it with the current collection; the collection replaced is set aside in the data folder.

(B) Export / import of the data as a zip, from the Settings. The zip holds the settings, the collections, the favourite lists and the histories (not the move buffer, the versions set aside, the logs, the lock, known_hosts). The import replaces the files the zip holds after a confirmation that lists them, keeps the files the zip does not hold, makes no copy of what it replaces, and is applied without a restart.

Nothing is ever written in the saves folder of the game.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 What the save backups and the git sync cover today is checked in the code and written in the task
- [x] #2 The user chose how the collection files are protected and how they are restored
- [ ] #3 Each save backup copies the collection of each started mode into the dated folder of its mode, without any change to the saves folder; an unreadable collection is not copied
- [ ] #4 The Collection tab lists the copies of the mode shown and restores one after a confirmation that compares it with the current collection; an unreadable copy is refused and the collection replaced is set aside
- [ ] #5 The Settings export a zip of the settings, the collections, the favourite lists and the histories
- [ ] #6 The import of a zip lists what it replaces, replaces it only after confirmation, keeps the files the zip does not hold, refuses whole a zip with an unreadable file, and is applied without a restart
- [ ] #7 The copy, the restore, the export and the import are logged, and the rules are in storage.md, business-rules.md, the functional specification and the user guide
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
|---|---|---|---|---|---|---|
| 1 | A1 | rust-developer | Backup: the collection of each started mode copied as collection.json into the dated folder of its mode (also for a mode without character); an unreadable collection is not copied; counted in the report of the backup; logs | | | to do |
| 1 | A2 | rust-developer (same agent, after A1) | Routes of the Collection: list of the copies of the mode shown (date, start, number of finds, unreadable), restore of one copy (refused: unknown, unreadable, backup running); replaced collection set aside in set-aside/; memory updated; logs; api.md, openapi, golden files | | | to do |
| 1 | B1 | rust-developer | Export: route that answers the zip (manifest, settings.json, collection/, favourites/, history/); log | | | to do |
| 1 | B2 | rust-developer (same agent, after B1) | Import: inspection of a zip (what it holds, what it replaces, both collections compared) then import; every file checked before the first write, the whole zip refused otherwise; files absent from the zip kept; settings, collections, favourites and histories reloaded without restart, scan started; logs; api.md, openapi, golden files | | | to do |
| 2 | A3 | frontend-developer | Collection tab: button and dialog of the copies, confirmation comparing the copy and the current collection, i18n en / fr | | | to do |
| 2 | B3 | frontend-developer | Settings: export button (download), import (file, list of what is replaced, confirmation), reload of the settings and of the status, i18n en / fr | | | to do |
| 3 | D | orchestrator | Documents of each category, user guide, screenshots, PDF, test figures; run on a copy | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-20 | Protection by two means: copy of the collection at each save backup, and export / import of the data as a zip | user |
| 2026-12-20 | No copy through the git sync (it would put a file foreign to the game in the saves folder) | user (option not chosen) |
| 2026-12-20 | The copy of a collection goes into the dated folder of its mode: one copy per day and per mode, deleted with the dated folder by the number of backups kept | user |
| 2026-12-20 | The copy is restored by hand, in the Collection tab; nothing is proposed automatically | user |
| 2026-12-20 | A restore replaces the current collection after a confirmation that gives the dates and the number of finds of both; the collection replaced is set aside in the data folder | user |
| 2026-12-20 | The zip holds the settings, the collections, the favourite lists and the histories; not the move buffer, set-aside/, the logs, the lock, known_hosts | user |
| 2026-12-20 | The import replaces the files of the zip after confirmation, without a copy of what it replaces; a file absent from the zip is kept | user |
| 2026-12-20 | The import is applied without a restart (files read again, scan started); a setting read at launch only (port) applies at the next start | user |
| 2026-12-20 | Export / import in the Settings; restore of a copy in the Collection tab | user |
| 2026-12-20 | One task and one branch for both parts | user |
| 2026-12-20 | An unreadable collection is not copied by a backup, so that it never replaces the good copy of the day; an unreadable copy cannot be restored | orchestrator |
| 2026-12-20 | A zip is checked whole before the first write and refused whole when one of its files cannot be read | orchestrator |

| 2026-12-20 | A dated folder that only holds collection.json (mode with a collection and no character) stays listed in the Restore tab, with no character | user |
| 2026-12-20 | Every import starts a scan, whatever the zip holds | user |
| 2026-12-20 | The restore of a copy is not a danger confirmation (like the restore of a character); after it the novelties of the restored collection are cleared, the tab being shown | developer, accepted by the orchestrator |
<!-- SECTION:NOTES:END -->
