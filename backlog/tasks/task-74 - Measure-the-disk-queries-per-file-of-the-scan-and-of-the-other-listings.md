---
id: TASK-74
title: Measure the disk queries per file of the scan and of the other listings
status: In Progress
assignee: []
created_date: '2026-12-18T11:42:00Z'
updated_date: '2026-12-19T06:51:45Z'
labels:
  - backend
milestone: m-9
dependencies: []
type: spike
ordinal: 82000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up of Backlog task TASK-73, which made the list of the backup copies use one listing per folder (SaveStore::list_with_kinds) instead of one disk query per file. Other callers still list a folder and then query each entry: scan/snapshot.rs (Walk::read_folder and quick_fingerprint, two queries per save file, plus with_archive_folders), scan/save_files.rs (character_files), backup/restore.rs (current), item_move/buffer.rs (folders), item_move/save_items.rs. The listing only gives the kind of an entry; the scan also needs the date and the size of each file, so the gain is not certain. Goal: measure before deciding, on a copy of the saves, never on the real ones. The user decides what is changed from the figures.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The number of disk queries and the time of a cold and of a warm scan are measured on a copy of the saves (cargo xtask measure), before any change, and written in the notes
- [ ] #2 For each caller listed in the description, the notes give the queries it makes per folder and per file and what a listing with kinds (or with metadata) would save
- [ ] #3 The figures and a recommendation per caller are shown to the user, who decides what is changed; each change decided becomes an increment of this task or a task of its own
- [ ] #4 No behaviour changes without that decision: the golden files and the answers of the API are unchanged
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
| 1 | 1 | rust-developer | Copy of the saves, cold and warm scan timed, disk queries counted per method of SaveStore, queries per caller and what a listing with kinds or with metadata would save, recommendations; nothing committed | | | In progress |
| 2 | 2 | orchestrator | Figures and recommendations shown to the user, who decides what is changed | | | To do |
<!-- SECTION:PLAN:END -->
