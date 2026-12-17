---
id: TASK-53
title: 'Bug: sub-type chips of the Items view always use the char pictogram'
status: In Progress
assignee: []
created_date: '2026-12-17T17:53:52Z'
updated_date: '2026-12-17T18:48:11Z'
labels:
  - frontend
milestone: m-4
dependencies: []
type: bug
ordinal: 61000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Latent bug found by the documentation audit (TASK-52). In frontend/src/components/ItemsView.vue (around line 243) the sub-type chips draw their fallback pictogram with ItemTypeIcon category="char" whatever category is selected. Correct today because SUB_TYPE_CATEGORIES (line 110) only holds 'char'; adding a category to that set would give wrong pictograms. Fix: pass the selected category (query.category).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A Vitest test shows the sub-type chips draw their pictogram with the selected category, failing before the fix
- [ ] #2 ItemsView.vue passes the selected category instead of the literal 'char'
- [ ] #3 npm run test:coverage and npm run build are green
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
| 1 | F3 | frontend-developer | ItemsView.vue: pictogram of the selected category on the sub-type chips | | | In progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | One branch for the latent bugs and chores of the audit, feature/latent-fixes | orchestrator |
| 2026-12-17 | The category is passed as is; the set SUB_TYPE_CATEGORIES is unchanged | orchestrator |
<!-- SECTION:NOTES:END -->
