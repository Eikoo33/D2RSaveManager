---
id: TASK-21
title: New version banner
status: Done
assignee: []
created_date: '2026-12-16T19:00:41Z'
updated_date: '2026-12-16T19:34:46Z'
labels:
  - frontend
milestone: m-8
dependencies: []
type: feature
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
When a newer release is published on GitHub, a turquoise banner under the header names it with a link to download it; dismissing it hides that version for good.

> Working file of the feature (branch `feature/new-version-banner`, created from `main` on 2026-12-15). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to `doc/functional/roadmap/archive/`.

**State (2026-12-15): increment N1 done, merged into `feature/new-version-banner` and approved by the user on a screenshot. Left: the user guide, then the merge into `main` when the user says the feature is finished.**

### Goal

User's idea (2026-12-14, roadmap.md (Backlog board)): when the application starts, if a newer version is published, a banner says so, with that version and the link to download it (its GitHub release).
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Increment | State |
| --- | --- | --- |
| N1 | Front end: version comparison and GitHub request (`updateCheck.ts`), turquoise banner with its link and ✕ (`UpdateBanner.vue`, in `App.vue`), i18n en / fr | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

- **Where the latest version is read** (user decision, 2026-12-15, among the backend and the browser): **the browser**. The front end calls the GitHub Releases API, `GET https://api.github.com/repos/Eikoo33/D2RSaveManager/releases/latest` (public repository, no authentication; this route never returns a draft nor a prerelease), and reads `tag_name` (`1.3`) and `html_url` (the page of the release). Nothing changes in the backend: the current version is `version` of `/api/status`.
- **When** (orchestrator choice, 2026-12-15): once per page load, as soon as the first status gives the current version; not again at each status poll.
- **Without internet access** (user decision, 2026-12-15): nothing, silently. A network error, a GitHub error (rate limit included: 60 unauthenticated requests per hour and per address) or an unexpected answer shows no banner and no message; the next page load tries again.
- **Beta versions** (user decision, 2026-12-15): a beta build never checks. A current version with a pre-release part (`1.4.0-beta`) makes no request and shows no banner.
- **Comparison** (orchestrator choice, 2026-12-15): the versions are compared number by number, the missing numbers counting as 0 (`1.3` = `1.3.0`, `1.10` > `1.9`); the banner appears only when the published version is strictly greater. A tag that is not made of numbers separated by dots shows nothing.
- **Closing** (user decision, 2026-12-15): a ✕ closes the banner for that version: the version is remembered in the browser (`localStorage`, key `d2r.dismissedVersion`), the banner does not come back for it, and comes back for the next one.
- **Look** (user's idea, 2026-12-14): the same banner as the one of the unreachable backend (full width under the header, one line, see [ui-design.md](../../doc/technical/ui-design.md) "Banner"), in **turquoise**. It shows after the red and yellow banners when they are present (orchestrator choice).
- **Text** (orchestrator choice): en "Version {version} is available." then a link "Download" to the release page (new tab); fr "La version {version} est disponible." then "Télécharger". The ✕ is an icon-only `ghost` button whose label is "Ignore this version" / "Ignorer cette version".
- **Rendering approved** (user, 2026-12-15, on a screenshot in French): turquoise background `#0f3236`, text `#8fe3dc`, underlined link `#b5f0ea`, the ✕ at the right end of the banner.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.4, merge commit bfcfb71. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
