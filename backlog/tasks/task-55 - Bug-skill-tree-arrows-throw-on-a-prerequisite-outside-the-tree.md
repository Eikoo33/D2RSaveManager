---
id: TASK-55
title: 'Bug: skill tree arrows throw on a prerequisite outside the tree'
status: In Progress
assignee: []
created_date: '2026-12-17T17:54:01Z'
updated_date: '2026-12-17T18:48:12Z'
labels:
  - frontend
milestone: m-4
dependencies: []
type: bug
ordinal: 63000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Latent bug found by the documentation audit (TASK-52). In frontend/src/components/SkillTreesPanel.vue (around line 55) the prerequisite arrows use tree.skills.find(...)!, which throws a TypeError if a prerequisite is in another tree or missing, breaking the Skills tab. Today two backend rules prevent it (unknown prerequisites dropped, a test checks every prerequisite is in the same tree, skills_and_classes.rs), so the front end depends on them only. Fix: skip the arrow of a prerequisite that is not in the tree.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A Vitest test with a prerequisite outside the tree throws before the fix
- [ ] #2 SkillTreesPanel.vue draws the tree without that arrow and without exception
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
| 1 | F5 | frontend-developer | SkillTreesPanel.vue: no arrow for a prerequisite outside the tree | | | In progress |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | One branch for the latent bugs and chores of the audit, feature/latent-fixes | orchestrator |
| 2026-12-17 | The arrow is left out without a message | orchestrator |
<!-- SECTION:NOTES:END -->
