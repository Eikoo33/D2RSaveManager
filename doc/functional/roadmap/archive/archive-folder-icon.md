# Folder icon in the archive badges

> **Archived** on 2026-12-14: merged into `main` by the commit 921057a. No longer maintained.

> Working file of the feature (branch `feature/archive-folder-icon`, created from `main` on 2026-12-14). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to `roadmap/archive/`.

**State (2026-12-14): done, merged into `main`.**

## Goal

User request (2026-12-14, with a screenshot of the "MuleToto" badge of a copy list): a folder icon appears in the badge, before its text, so that it is clear that the badge names an archive folder.

## Decisions taken

- **Where** (orchestrator choice, 2026-12-14): every badge that names an archive folder (class `badge archived`): the copies of the unique and set panels, the results and the card of the Items tab, the cards of the Characters view, the headers of the character and shared stash sheets ("Archived in …"), the hidden-folder badge of the Characters view; one shared component, so that they all look the same.
- **Icon** (orchestrator choice, 2026-12-14): the folder pictogram of the folder sidebar (the closed folder drawn for an archive folder), at the size of the badge text, in the colour of the badge text, before the text; decorative (`aria-hidden`), the text unchanged.

## Increments

| # | Content | Scope | State |
|---|---------|-------|-------|
| F1 | Folder icon in every archive badge (shared component, the sidebar's folder pictogram) | `frontend` | **done** (2026-12-14): `FolderIcon`, `FolderBadge`; runner green (996 tests) |
