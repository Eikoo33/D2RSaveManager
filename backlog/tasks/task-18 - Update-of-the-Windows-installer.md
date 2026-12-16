---
id: TASK-18
title: Update of the Windows installer
status: Done
assignee: []
created_date: '2026-12-16T19:00:22Z'
updated_date: '2026-12-16T19:34:45Z'
labels:
  - installer
milestone: m-7
dependencies: []
type: chore
ordinal: 18000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installation folder page always shown, MinGit no longer embedded, information page on Git, uninstallation of a previous installation in another folder; merged into `main` (cb10652).

> Working file of the feature (branch `feature/update-installer`, created from `main` on 2026-12-13). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to `doc/functional/roadmap/archive/`.

**State (2026-12-13): I1 to I3 done; feature finished, merged.**

### Goal

The user's request (2026-12-13): the Windows installer gets a page to choose where the application is installed, no longer embeds git (MinGit), and only shows a message saying that some features need Git to be installed.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Increment | Parts | State |
|---|---|---|---|
| I1 | Installer: folder page always shown, MinGit removed (`.iss`, `build.sh`, `release.yml` comment), Git information page en / fr; silent uninstallation of a previous installation in another folder | `installer/windows/`, `.github/` | **done** (2026-12-13): `DisableDirPage=no`; MinGit, its download, cache and check removed from `build.sh` (setup 43 MB → 10 MB); no `--d2r.git`; `{app}\git` of an old installation deleted; `GitPage` (`CreateOutputMsgPage` after the scan page); `PreviousDir` / `UninstallPrevious` in `PrepareToInstall`; setup compiled by `build.sh`, not run |
| I2 | Rust doc comments that mention the embedded MinGit | `d2r-infra`, `d2r-app` | **done** (2026-12-13): comments only, runner GATES OK |
| I3 | Documents: windows-installer.md, user-guide.md (and its PDF), README, configuration.md, release.md, development.md, business-rules.md | `doc/` | **done** (2026-12-13): also functional-specification.md (ENF-05, actors), PDF of the guide regenerated |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

- **Scope** (user decision, 2026-12-13): the Windows installer itself (`installer/windows/`), not an update mechanism inside the application; no update check.
- **Installation folder page** (orchestrator choice, 2026-12-13): Inno Setup's own "Select Destination Location" page, shown on every installation, updates included (`DisableDirPage=no`; Inno's default `auto` hides it when a previous installation exists). The default stays `{autopf}\D2R Save Manager` (`%LOCALAPPDATA%\Programs\…`, no administrator rights), or the folder of the previous installation (`UsePreviousAppDir`).
- **No embedded git** (user decision, 2026-12-13): `build.sh` no longer downloads nor stages MinGit, the setup no longer installs `{app}\git` and no longer passes `--d2r.git`: the application uses `git` from the `PATH` (default of `d2r.git`). The `{app}\git` folder of a previous installation is still deleted by the setup (`[InstallDelete]`).
- **Git message** (orchestrator choice, 2026-12-13): an information page of the setup, shown on every interactive installation after the "Scans and mules" page, says that the commit / push of the saves after a backup needs Git for Windows installed (`git` on the `PATH`), with the address of its download page; the rest of the application works without it. Shown whether git is installed or not (no detection). The application already says so when git is missing (`backup.gitNotFound`).
- **Previous installation in another folder** (user's request, 2026-12-13): the setup detects an existing installation (its uninstall key, `InstallLocation`); if the chosen folder differs, it uninstalls the previous installation silently before installing (data folder kept); if that fails, the setup stops with a message. Same folder: the usual update.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.3, merge commit cb10652. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
