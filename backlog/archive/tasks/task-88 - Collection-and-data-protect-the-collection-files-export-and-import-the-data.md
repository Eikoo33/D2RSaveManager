---
id: TASK-88
title: 'Collection and data: protect the collection files, export and import the data'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-19T19:03:04Z'
updated_date: '2026-12-20T14:01:52Z'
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
- [x] #3 Each save backup copies the collection of each started mode into the dated folder of its mode, without any change to the saves folder; an unreadable collection is not copied
- [x] #4 The Collection tab lists the copies of the mode shown and restores one after a confirmation that compares it with the current collection; an unreadable copy is refused and the collection replaced is set aside
- [x] #5 The Settings export a zip of the settings, the collections, the favourite lists and the histories
- [x] #6 The import of a zip lists what it replaces, replaces it only after confirmation, keeps the files the zip does not hold, refuses whole a zip with an unreadable file, and is applied without a restart
- [x] #7 The copy, the restore, the export and the import are logged, and the rules are in storage.md, business-rules.md, the functional specification and the user guide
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
|---|---|---|---|---|---|---|
| 1 | A1 | rust-developer | Backup: the collection of each started mode copied as collection.json into the dated folder of its mode; an unreadable collection is not copied; logs | 01bffa44 / 823ae8df | GATES OK, 2929 passed, 2 ignored | done |
| 1 | A2 | rust-developer | Routes of the Collection: list of the copies of the mode shown, restore of one copy; replaced collection set aside; memory updated; logs; contract and golden files | cfd61039 / 823ae8df | same run | done |
| 1 | B1 | rust-developer | Export: route that answers the zip (manifest, settings.json, collection/, favourites/, history/); log | 96afdb23 / 08a66818 | GATES OK, 2998 passed, 2 ignored | done |
| 1 | B2 | rust-developer | Import: inspection then import, zip checked whole before the first write, bounded (10 000 entries, 256 MiB inflated), files absent from the zip kept, memory reloaded, scan started after each import; logs; contract and golden files | 0793d274, abb0eb0b, 3a1fbf59 / 08a66818 | same run | done |
| 2 | A3 | frontend-developer | Collection tab: button and dialog of the copies, confirmation comparing the copy and the current collection | af5a489a / f433e1e1 | 102 files, 1759 tests, 100 % lines and branches, build OK | done |
| 2 | B3 | frontend-developer | Settings window: Data tab, export link, import dialog listing what is replaced, reload after an import | d07b156b / 8c8772aa | 105 files, 1788 tests, 100 % lines and branches, build OK | done |
| 3 | F1 | rust-developer | True code and text when a backup deletion, a restore of a copy of the collection or an import is refused because another of them runs (COLLECTION_RESTORE_RUNNING added) | ef365352 / fe276b6c | GATES OK, 3008 passed, 2 ignored, on the merged branch | done |
| 3 | F2 | frontend-developer | ApiErrorCode lists every code the backend returns (14 codes added) | ff7b5b9e / cdfa7043 | 105 files, 1788 tests, 100 % lines and branches, build OK | done |
| 4 | D | orchestrator | User guide (restore of a collection copy, collection copy of the backups, export and import of the data), 3 screenshots added and 2 retaken on a copy of the reference saves, README gallery, PDF, test figures | 0a1f9a77 | code identical to the commits checked by the runners (fe276b6c for Rust, ff7b5b9e for the front end) | done |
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

| 2026-12-20 | The scan started after an import uses the existing trigger of a change, no new trigger | developer, accepted by the orchestrator |
| 2026-12-20 | The export is a download link, like the inventory export: a failed export is shown by the browser, not by the interface | developer, accepted by the orchestrator |
| 2026-12-20 | The data section is a third tab of the Settings window, since the settings form has its own Save / Cancel | developer, accepted by the orchestrator |
| 2026-12-20 | The wording of the documents changed by this task is reviewed by the doc-reviewer on main, after the merge, with the whole documents | orchestrator |

Checks of 2026-12-20, end of the development: Rust runner on the merged branch fe276b6c: GATES OK, 3008 passed, 2 ignored, ledgers unchanged, both openapi.yaml identical. Front runner on ff7b5b9e: 1788 tests in 105 files, 100 % lines and branches, build OK (the 97.63 % announced by the developer was wrong). Screenshots taken on a copy of the reference saves (own port and data folder), copies deleted afterwards. Open point for the user: a refusal of its own when a backup deletion runs (today BACKUP_RUNNING). Left for the merge into main: groma scan and lint, Final Summary.

groma after the merge (2026-12-20): scan ok, 16 components created, 89 refreshed; lint: 34 findings, 28 accepted, 6 new, 2 stale lines of groma-accepted.txt, reported to the user, who decides.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by 7652a5af; ships in release 1.7.

What changed:
- each save backup copies the collection of each started mode as collection.json into the dated folder of its mode; the Collection tab lists these copies and restores one after a confirmation, the replaced collection being set aside;
- the Data tab of the Settings window exports the settings, the collections, the favourite lists and the histories as a zip, and imports such a zip: checked whole before the first write, bounded, applied without a restart, followed by a scan;
- a backup deletion, a restore of a collection copy and an import exclude each other, and each refusal names what runs.

Checks: Rust runner GATES OK, 3008 passed, 2 ignored; front runner 1788 tests in 105 files, 100 % lines and branches, build OK; the code merged into main is identical to the code checked.

Follow-ups: TASK-86 extends the copy and the zip to the dated collection and the trophies; open point: a refusal of its own when a backup deletion runs.
<!-- SECTION:FINAL_SUMMARY:END -->
