---
id: TASK-58
title: 'Chore: outdated code comments found by the documentation audit'
status: To Do
assignee: []
created_date: '2026-12-17T17:59:45Z'
labels:
  - backend
  - frontend
milestone: m-4
dependencies: []
type: chore
ordinal: 66000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the documentation audit (TASK-52). User decision (2026-12-17): fix them. (1) backend/crates/d2r-app/src/settings.rs:154 rustdoc says 'English, a scan every 15 minutes', the defaults are fr and 10 minutes. (2) backend/crates/d2r-save/src/character.rs:185 rustdoc of item_error says the items read before the error are kept; the whole failing list is lost, only the earlier lists are kept (item.rs read_item_list collects into a Result). (3) frontend/src/selection.ts:41-42 says the ids are order numbers, outdated since TASK-49 except for compact items and copies of a duplicated item.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The three comments match the code
- [ ] #2 cargo xtask verify --without-mutants, npm run test:coverage and npm run build are green
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
