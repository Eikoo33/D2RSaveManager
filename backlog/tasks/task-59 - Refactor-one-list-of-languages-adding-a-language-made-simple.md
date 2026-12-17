---
id: TASK-59
title: 'Refactor: one list of languages, adding a language made simple'
status: In Progress
assignee: []
created_date: '2026-12-17T18:00:02Z'
updated_date: '2026-12-17T19:15:56Z'
labels:
  - backend
  - frontend
  - installer
milestone: m-4
dependencies: []
type: refactor
ordinal: 67000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request (2026-12-17, documentation audit TASK-52): simplify adding a language. Today a language is listed in many places: the Rust Language enum (key, parse, ALL), translations/<code>.json, a column of the nine game string tables (string_table Entry / Entry::text, with an English fallback arm), the contract enums of both openapi.yaml (language / itemLanguage: [en, fr, null], while the server maps any non-fr value to en and answers 200), golden tests listing en/fr by hand, frontend locales/<code>.ts + LANGUAGES, CLASS_ABBR and CLASS_NAMES (classIcons.ts), the French/English regular expressions of itemBadges.ts, and the installer combo boxes. See doc/procedures/new-language.md for the full list. Goal: one source of truth per side, the rest derived; unknown codes refused instead of silently read as English. Design to agree with the user before coding (questions in the Implementation Notes).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A design (what stays per language, what is derived, API changes) is agreed with the user and recorded in the Implementation Notes
- [ ] #2 The server refuses an unknown language code (400, single error format) and the contract describes the accepted list consistently with the server
- [ ] #3 The front end no longer holds per-language class names, class abbreviations nor status-icon text patterns, or each of them is derived from one place, per the agreed design
- [ ] #4 Golden tests iterate over the list of languages instead of naming en/fr by hand
- [ ] #5 doc/procedures/new-language.md, frontend.md, architecture.md, api.md and CLAUDE.md describe the simplified steps
- [ ] #6 cargo xtask verify --without-mutants, npm run test:coverage and npm run build are green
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
| 1 | L1 | rust-developer | Language codes read strictly: default English, warning at start-up, 400 on PUT; one column per language in the string tables without silent fallback; golden tests over Language::ALL | | | In progress |
| 1 | L2 | rust-developer | DescribedItem.badges: the stats shown as icons, independent of the language | | | In progress |
| 1 | L3 | frontend-developer | Icons from badges, abbreviations from the class name, English by default; patterns and class names removed | | | In progress |
| 2 | L4 | orchestrator | Installer: one list of languages, English by default | | | To do |
| 2 | D1 | orchestrator | Documents, procedure new-language.md, CLAUDE.md, user guide and PDF | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Default language: English for the interface and for the items | user |
| 2026-12-17 | An unknown code at start-up gives the default, with a warning in the log | user |
| 2026-12-17 | Status icons: solution A, the backend sends the stat, the front end no longer reads the texts | user |
| 2026-12-17 | PUT /api/settings accepts the exact codes only (blank: unchanged), 400 BAD_REQUEST otherwise; at start-up the case and a region (FR, fr-CA, fr_FR) are accepted | orchestrator |
| 2026-12-17 | badges holds, for charms, jewels, rings and amulets only, { stat, property (index in properties), value, max, classId, text }; left out of the JSON when empty | orchestrator |
| 2026-12-17 | Class abbreviation: the first two letters of the class name sent by the backend | orchestrator |
| 2026-12-17 | One list per side (Language::ALL, LANGUAGES, the array of the installer), no list served by the API: each side needs its own translation file anyway | orchestrator |
<!-- SECTION:NOTES:END -->
