---
id: TASK-54
title: 'Bug: stash item list throws on an unexpected location key'
status: In Progress
assignee: []
created_date: '2026-12-17T17:53:57Z'
updated_date: '2026-12-17T18:48:12Z'
labels:
  - frontend
milestone: m-4
dependencies: []
type: bug
ordinal: 62000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Latent bug found by the documentation audit (TASK-52). In frontend/src/components/StashDetail.vue (around line 232) the item list groups records with map.get(r.location)!, which throws a TypeError when a location was not pre-seeded: a tab number above normalTabs, a stash-runes / gems / materials item while materialsTab is false, or a new location key served by a newer backend. The whole stash item list then fails to render. Today the backend keeps these values consistent (stash_scan.rs), so it cannot happen yet. CharacterDetail.vue silently drops unknown keys instead. Fix: no exception; an item with an unexpected location is still shown (behaviour to confirm with the user if unclear).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A Vitest test with a record whose location is not pre-seeded fails (throws) before the fix
- [ ] #2 StashDetail.vue renders the item list without exception and the item stays visible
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
| 1 | F4 | frontend-developer | StashDetail.vue: a tab is added for an unexpected location | | | In progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | One branch for the latent bugs and chores of the audit, feature/latent-fixes | orchestrator |
| 2026-12-17 | Such a location gets its own tab, named by the label the backend sends, after the known tabs; no layout grid | orchestrator |
<!-- SECTION:NOTES:END -->
