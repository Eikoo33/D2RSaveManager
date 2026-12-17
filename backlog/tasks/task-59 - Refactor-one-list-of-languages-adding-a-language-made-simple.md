---
id: TASK-59
title: 'Refactor: one list of languages, adding a language made simple'
status: Done
assignee: []
created_date: '2026-12-17T18:00:02Z'
updated_date: '2026-12-17T20:12:20Z'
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
- [x] #1 A design (what stays per language, what is derived, API changes) is agreed with the user and recorded in the Implementation Notes
- [x] #2 The server refuses an unknown language code (400, single error format) and the contract describes the accepted list consistently with the server
- [x] #3 The front end no longer holds per-language class names, class abbreviations nor status-icon text patterns, or each of them is derived from one place, per the agreed design
- [x] #4 Golden tests iterate over the list of languages instead of naming en/fr by hand
- [x] #5 doc/procedures/new-language.md, frontend.md, architecture.md, api.md and CLAUDE.md describe the simplified steps
- [x] #6 cargo xtask verify --without-mutants, npm run test:coverage and npm run build are green
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | L1 | rust-developer | Language codes read strictly: default English, warning at start-up, 400 on PUT; one column per language in the string tables without silent fallback; golden tests over Language::ALL; a translation file without its language fails a test | 2a79fc95, 67406cbe / cbfd2108 | red confirmed (15 failures); GATES OK, 2448 passed; 20 mutants: 12 caught, 8 unviable, 0 missed | Done |
| 1 | L2 | rust-developer | DescribedItem.badges: the stats shown as icons, independent of the language | a7fd9b00 / 67406cbe | red confirmed (17 failures); GATES OK, 2447 passed; 66 mutants: 60 caught, 6 unviable, 0 missed | Done |
| 1 | L3 | frontend-developer | Icons from badges, abbreviations from the class name, English by default; patterns and class names removed | 102ba821 / 9756ff8a | red confirmed (12 failures); 1453 tests, 100%, build OK | Done |
| 2 | L4 | orchestrator | Installer: FillLangs, one list of languages, English by default | f1b7a534 | compiled with ISCC, the setup never run | Done |
| 2 | D1 | orchestrator | Documents, procedure new-language.md, CLAUDE.md, user guide and PDF | a8830fce | n/a | Done |
| 3 | M | orchestrator | Merged result, main included | cdd82dca / 735e32d0 | GATES OK, 2454 passed, 0 failed, 1 ignored; front 1453 tests, 100%, build OK | Done |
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

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
One list of languages per side (Language::ALL, LANGUAGES, FillLangs of the installer); the compiler, vue-tsc or a test points at what a new language misses. English by default for the interface and the items. An unknown code gives English with a warning at start-up, and is refused by PUT /api/settings (400). The status icons come from the backend (DescribedItem.badges): the front end reads no game text any more; same icons as before on 5233 items. Merged into main by 735e32d0, ships in 1.5. Documents: configuration, api, data-model, architecture, frontend, ui-design, overview, business-rules, functional-specification, user guide and PDF, testing, new-language, new-class-or-skills, new-item-type, game-data-update, CLAUDE.md, openapi.yaml. Removed: CLASS_ABBR, CLASS_NAMES, classIndexFromName, the text patterns of itemBadges.ts.
<!-- SECTION:FINAL_SUMMARY:END -->
