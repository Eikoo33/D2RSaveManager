---
id: TASK-2
title: Folder icon in the archive badges
status: Done
assignee: []
created_date: '2026-12-16T18:59:42Z'
updated_date: '2026-12-16T19:34:41Z'
labels:
  - frontend
milestone: m-7
dependencies: []
type: enhancement
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
a folder pictogram before the name of an archive folder in its badges; merged into `main` (921057a).

> Working file of the feature (branch `feature/archive-folder-icon`, created from `main` on 2026-12-14). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to `roadmap/archive/`.

**State (2026-12-14): done, merged into `main`.**

### Goal

User request (2026-12-14, with a screenshot of the "MuleToto" badge of a copy list): a folder icon appears in the badge, before its text, so that it is clear that the badge names an archive folder.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Content | Scope | State |
|---|---------|-------|-------|
| F1 | Folder icon in every archive badge (shared component, the sidebar's folder pictogram) | `frontend` | **done** (2026-12-14): `FolderIcon`, `FolderBadge`; runner green (996 tests) |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

- **Where** (orchestrator choice, 2026-12-14): every badge that names an archive folder (class `badge archived`): the copies of the unique and set panels, the results and the card of the Items tab, the cards of the Characters view, the headers of the character and shared stash sheets ("Archived in …"), the hidden-folder badge of the Characters view; one shared component, so that they all look the same.
- **Icon** (orchestrator choice, 2026-12-14): the folder pictogram of the folder sidebar (the closed folder drawn for an archive folder), at the size of the badge text, in the colour of the badge text, before the text; decorative (`aria-hidden`), the text unchanged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.3, merge commit 921057a. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
