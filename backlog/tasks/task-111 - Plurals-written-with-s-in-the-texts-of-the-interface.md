---
id: TASK-111
title: Plurals written with (s) in the texts of the interface
status: In Progress
assignee: []
created_date: '2026-12-21T12:29:00Z'
updated_date: '2026-12-21T18:03:39Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: enhancement
ordinal: 119000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while fixing the summary of a backup of the collection (TASK-86): about fifteen texts of the interface still write a plural as "(s)", in French and in English, where the application elsewhere has a singular key and a plural key (convention of the keys ending in One, chosen when the count is 1). Keys seen on 2026-12-21, fr: move.restored, move.archived, collection.novelties, collection.dated.deletedFound, collection.detail.copies, backup.done, backup.copied, backup.failed, scans.written, scans.errors, scans.reparsed, chars.selected, items.count. en: collection.novelties, collection.dated.deletedFound, backup.done, backup.copied, backup.failed, scans.written, scans.errors, scans.reparsed, items.count. The key collection.restore.done is fixed by TASK-86. The backend texts (translations/en.json, fr.json) are to check the same way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No text of the interface, in any language, holds "(s)": a test of i18n.test.ts checks it over every dictionary
- [ ] #2 Each of these texts reads correctly with a count of 0, of 1 and of several, in English and in French, checked by a test
- [ ] #3 No backend text holds "(s)", checked by a test of d2r_core::translations
- [ ] #4 frontend.md and the user guide quote the new texts where they quoted the old ones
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
| Wave | # | Agent | Content | Commits (work / merge) | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | each text with a bracket plural gets a singular key (One) and a plural key, in en and fr; test over every dictionary that no text holds a bracket plural; tests at 0, 1 and several | | | In progress |
| 1 | 2 | rust-developer | test of d2r_core::translations: no backend text holds a bracket plural (none today) | | | In progress |
| 2 | 3 | general-purpose, doc-reviewer | frontend.md and user guide quote the new texts; screenshots and PDF if a text shown changes | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Also seen in the review of the Collection tab (TASK-107), en: collection.detail.copies (copy(ies)), collection.novelties (find(s)), the text of the finds lost (find(s) lost).

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-21 | The older singular texts that wrote the digit 1 take the real number and go through tCount, so that 0 reads with the singular in French | user |
| 2026-12-21 | The texts without brackets that are wrong at 1 (1 stashes, 1 characters, counts of the statistics, the stash and the backups) are fixed in this task, by the same method | user |
| 2026-12-21 | The backend learns to choose a singular or a plural text by a count, for the write failure of the import and the failed rollback of a move (the orchestrator recommended a rephrasing without plural) | user |
<!-- SECTION:NOTES:END -->
