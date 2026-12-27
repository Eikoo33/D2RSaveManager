---
id: TASK-216
title: 'Magic items: a prefix or suffix shown by its raw key (Tainted)'
status: Done
assignee: []
created_date: '2026-12-27T17:22:01Z'
updated_date: '2026-12-27T17:34:56Z'
labels:
  - backend
  - game-data
milestone: m-12
dependencies: []
type: bug
ordinal: 224000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen on 2026-12-27 by the developer of TASK-211: the magic prefix Tainted of magicprefix.txt of the Expansion (line 709) has no text under that key in the embedded string files. An item of the Expansion that carries it would be named with the raw key, in French too. Reign of the Warlock uses the key TaintedAffix, which has its text (corrompu). User decision of 2026-12-27: bug of release 1.9. Open point for the developer to report before choosing: where the game takes the text of this key in the Expansion (another string file, another key, or the same text as TaintedAffix).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test over magicprefix.txt and magicsuffix.txt of both kinds of game checks that every name part has a text in English and in French; a key really without a text in the game is listed with its reason, never invented
- [x] #2 A magic item of the Expansion with the prefix Tainted is named with a text in English and in French, never with the raw key
- [x] #3 business-rules.md gives where the text of a magic name part comes from, with its source; rules-implementation.md names the code; game-data-update.md the file to refresh
- [x] #4 The golden files that change are reviewed line by line: only names may change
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
| Wave | # | Agent | Content | Commits work / merge | Runner | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | a magic prefix or suffix is looked up like a word of a rare name (item texts, then monsters.json, npcs.json, objects.json); test over magicprefix.txt and magicsuffix.txt of both kinds of game (721 prefixes, 785 suffixes) | 9ec0f5c1 / 81e55b98 | GATES OK, 3674 passed, 2 ignored on 9ec0f5c1 | merged |
| 1 | 2 | doc-reviewer | wording of four documents | 89ab2ed7 / 81e55b98 | documents only | merged |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-27 | Bug of release 1.9 | user |
| 2026-12-27 | The exact key Tainted exists in one embedded file only, monsters.json: Tainted / Corrompu. Nothing is invented | developer |
| 2026-12-27 | The text of the key is kept (« Coiffe Corrompu » in French, a monster name without agreement); the text of TaintedAffix of Reign of the Warlock is not taken, no exception in the code | user |
| 2026-12-27 | The rows without a name (32 prefixes, 6 suffixes) are skipped by the test: they count as no affix | developer |
| 2026-12-27 | Seven names of automagic.txt have no text in the item files (of Shadows, of Despair, of Nightmares, of Ember, of Cinders, of Flames, of Inferno): the application reads only the required level of that table, nothing changed | developer |

| Check | Result |
|---|---|
| Red seen | « Coiffe Tainted », then the list [Tainted] of the test over the tables |
| cargo xtask verify --without-mutants on 9ec0f5c1 | GATES OK, 3674 passed, 2 ignored |
| Golden files | none changes |
| Front end | not touched by the branch |
| openapi.yaml (cmp), doc_links.py | identical, 0 problems |
| groma scan / lint after the merge | created 0, refreshed 135; 30 findings, 30 accepted, 0 new, 0 stale |
| User guide | not concerned |
| In game | not checked: the row is not spawnable in the Expansion |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A magic prefix or suffix without a text in the item files is now read in monsters.json, npcs.json and objects.json, like a word of a rare name: the prefix Tainted of the Expansion is named Tainted / Corrompu. A test over magicprefix.txt and magicsuffix.txt of both kinds of game keeps every key with a text in English and in French; Tainted was the only one without. Documents: business-rules.md (section Name of a magic item), rules-implementation.md, architecture.md, game-data-update.md, new-language.md, testing.md. Merge commit 81e55b98 on main, ships in 1.9.
<!-- SECTION:FINAL_SUMMARY:END -->
