---
id: TASK-19
title: User guide
status: Done
assignee: []
created_date: '2026-12-16T19:00:25Z'
updated_date: '2026-12-16T19:34:46Z'
labels:
  - docs
  - frontend
milestone: m-7
dependencies: []
type: docs
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
the complete user guide with screenshots, its PDF and the "?" button of the header; merged into `main` (8dc15ac).

> Working file of the feature (branch `feature/user-guide`, created from `main` on 2026-12-13). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to this archive folder.

**State (2026-12-13): G1, G2 and G3 done; merged.**

### Goal

A complete user guide with screenshots (user's request, 2026-12-13), built on [user-guide.md](../../doc/functional/user-guide.md), which holds the former user guide of the README since 2026-12-13.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Increment | Parts | State |
|---|---|---|---|
| G1 | 15 screenshots (characters, sheet, statistics and their detail, layout and item card, mule, shared stash, archive, Items tab, search, export, Move to…, Transfer tab and buffer, backups, scans, settings); contents, "The interface at a glance", "Troubleshooting" | `doc/` | done (2026-12-13) |
| G2 | Script that turns `user-guide.md` and its screenshots into `frontend/public/user-guide.pdf` (Markdown → HTML → PDF with headless Edge), the PDF generated and committed | `frontend` (script, `public/`) | **done** (2026-12-13): `frontend/scripts/user-guide-pdf.mjs` (`npm run user-guide:pdf`): `user-guide.md` → HTML (`marked`, MIT, screenshots embedded, links to other documents as GitHub links, title page with the version) → A4 PDF with headless Edge; `frontend/public/user-guide.pdf` (19 pages, 2.5 MB); the script is outside the coverage gate (`src/` only), no test |
| G3 | "?" button of the header: downloads the PDF of the user guide (`/user-guide.pdf`), title and label en / fr | `frontend` | **done** (2026-12-13): an `a.ghost` link before ⚙ (styled as the icon buttons) downloads `/user-guide.pdf` as `D2R-Save-Manager-user-guide.pdf`; title and aria-label `userGuide`, "User guide (PDF)" / "Guide utilisateur (PDF, en anglais)" (EF-ETAT-02); 2 tests in `App.test.ts` |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

- **Language of the screenshots** (user decision, 2026-12-13): the interface and the items in English, like the text of the guide.
- **Data shown** (user decision, 2026-12-13): the reference saves of the project (`backend/testdata/saves/`, already public), never the real saves.
- **Paths shown** (orchestrator choice, 2026-12-13): neutral paths (`C:\Users\Public\…`), never a path holding the user's name.
- **Place of the images** (orchestrator choice, 2026-12-13): `doc/functional/images/user-guide/`, PNG, 1440 px wide; the procedure to retake them is in [development.md](../../doc/development/development.md#screenshots-of-the-user-guide).

- **PDF from the interface** (user decisions, 2026-12-13): the guide can be downloaded as a PDF from the interface, through an icon-only button "?" in the header (next to ⚙). The PDF is generated from `doc/functional/user-guide.md` and its screenshots by a script (Markdown → HTML → PDF with headless Edge), committed, and served with the front end (`frontend/public/`); it is generated again whenever the guide changes.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.3, merge commit 8dc15ac. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
