---
id: TASK-243
title: >-
  Skills tab: the three skill trees told apart by a gold line and a band behind
  each title
status: In Progress
assignee: []
created_date: '2026-12-29T18:11:51Z'
updated_date: '2026-12-29T18:47:44Z'
labels:
  - frontend
milestone: m-15
dependencies: []
type: enhancement
ordinal: 251000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The three trees of the Skills tab stand side by side on the same dark background, without any separation. The user finds it hard to tell which tree a skill belongs to (request of 2026-12-29, with a capture of a Sorceress, asking for a gold line among the ideas).

Three mockups were shown: A the line alone, B the line and a band behind each title, C three separate frames. The user chose B.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A vertical gold line separates two trees that stand side by side
- [ ] #2 The title of each tree is on a band, closed by a thin gold line
- [ ] #3 The middle tree has a slightly lighter background
- [ ] #4 The columns keep their width, and no line is drawn at the left of a tree that starts a row when the trees wrap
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
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | line, band, lighter middle tree, documents | | | in progress |
| 2 | 2 | orchestrator | picture and PDF of the guide, doc-reviewer, Groma, merge | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-29 | variant B: gold line and bands of titles | user |
| 2026-12-29 | in 1.10, now | user |

| 2026-12-29 | merge into `main` accepted once everything is green | user |
<!-- SECTION:NOTES:END -->
