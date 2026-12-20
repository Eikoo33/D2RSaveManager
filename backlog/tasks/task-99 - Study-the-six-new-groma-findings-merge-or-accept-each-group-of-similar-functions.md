---
id: TASK-99
title: >-
  Study the six new groma findings: merge or accept each group of similar
  functions
status: In Progress
assignee: []
created_date: '2026-12-20T17:12:00Z'
updated_date: '2026-12-20T18:51:47Z'
labels:
  - backend
  - frontend
milestone: m-10
dependencies: []
type: refactor
ordinal: 107000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The groma lint reports six new groups of similar functions after TASK-88 and TASK-96. Each group is read in the code, then the user decides, group by group: merge the functions, or accept the finding in tools/groma-accepted.txt with its reason.

| # | Functions | Files |
|---|---|---|
| 1 | deletion_refused_while_running, restore_refused_while_running | d2r-app backup/copies.rs, collection/backup_copies.rs |
| 2 | list_name, base_name | d2r-app data/data_import.rs, d2r-core save_files.rs |
| 3 | add_to_buffer, restore, create_list, rename_list, add_item | d2r-http router/buffer.rs, collection.rs, favourites.rs (the group accepted before held four routes) |
| 4 | load, load | d2r-infra json_settings_store.rs, versioned_json.rs |
| 5 | save, replace | d2r-infra json_settings_store.rs, versioned_json.rs |
| 6 | summary, summary | CollectionRestoreDialog.vue, DataImportDialog.vue |

Open question, to ask when the task is launched: which release (milestone) it goes into.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each of the six groups is shown to the user with what a merge would change
- [ ] #2 Each group is merged, or accepted in tools/groma-accepted.txt with the reason the user approved
- [ ] #3 python3 tools/groma_lint.py reports no new finding and no stale line
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-20 | Release 1.7 | user |
<!-- SECTION:NOTES:END -->
