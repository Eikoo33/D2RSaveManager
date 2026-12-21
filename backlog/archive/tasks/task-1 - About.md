---
id: TASK-1
title: About
status: Done
assignee: []
created_date: '2026-12-16T18:59:39Z'
updated_date: '2026-12-16T19:34:41Z'
labels:
  - backend
  - frontend
milestone: m-7
dependencies: []
type: feature
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
version of the application in the status, ⓘ button of the header and About window; merged into `main` (557f763).

> Working file of the feature (branch `feature/about`, created from `main` on 2026-12-13). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to this archive folder.

**State (2026-12-13): A1 and A2 done; feature finished, merged.**

### Goal

The roadmap item "About in the interface" (user's idea, 2026-12-11): a window that gives the name and the version of the application, its licence and the links to its GitHub repository and releases.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Increment | Crates / parts | State |
|---|---|---|---|
| A1 | `version` field of the status (`GET /api/status`), the version of the workspace; golden files, contract, api.md, data-model.md | `d2r-http` / `d2r-replay` | **done** (2026-12-13): `CARGO_PKG_VERSION` of the workspace, set by `d2r-http`; recorded `dev` by the golden replay (`d2r-replay` normalises `version` and `build` from the application version); contract, golden files, api.md, data-model.md, release.md, development.md |
| A2 | ⓘ button of the header and "About" window: name, version, licence, links to the repository and its releases, sentence on the third-party components; en / fr | `frontend` | **done** (2026-12-13): `Status.version` in `api.ts`; ⓘ `ghost` button after ⚙ (`title` / `aria-label` `about`) opening `AboutDialog` (name, version of the status, absent without a status; licence Apache-2.0; links to the repository and its releases in a new tab, `rel="noopener"`; sentence on the third-party components; framed Close button focused on opening, Escape and backdrop close); `about.*` keys en / fr, texts approved by the user; 6 tests; EF-ETAT-03 |
| A3 | About window restyled (user's request, 2026-12-13) | `frontend` | **done** (2026-12-13): centred header (64 px application icon, name in the serif title font, version as a `badge` pill) closed by a `--border` separator, centred licence, the two links as framed compact buttons side by side (new global rule `a.button` of `style.css`) with an external-link mark, third-party sentence muted; same content, texts and behaviour |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

- **Place** (user decision, 2026-12-13): an icon-only button ⓘ in the header, next to ⚙, opens an "About" window, in the style of the settings window (`SettingsDialog`).
- **Content** (user decision, 2026-12-13): the name of the application, its version, its licence (Apache-2.0), a link to the GitHub repository (`https://github.com/Eikoo33/D2RSaveManager`) and a link to its releases (`…/releases`). The third-party components are only mentioned by a sentence and the link to the repository: no notice is served nor listed in the window.
- **Version** (orchestrator choice, 2026-12-13): the API status has no version today; the backend adds `version` to `GET /api/status`, the version of the workspace (`CARGO_PKG_VERSION`, for example `1.2.0`), shown by the window.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.3, merge commit 557f763. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
