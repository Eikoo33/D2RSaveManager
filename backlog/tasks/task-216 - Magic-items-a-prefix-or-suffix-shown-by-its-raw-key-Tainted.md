---
id: TASK-216
title: 'Magic items: a prefix or suffix shown by its raw key (Tainted)'
status: To Do
assignee: []
created_date: '2026-12-27T17:22:01Z'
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
- [ ] #1 A test over magicprefix.txt and magicsuffix.txt of both kinds of game checks that every name part has a text in English and in French; a key really without a text in the game is listed with its reason, never invented
- [ ] #2 A magic item of the Expansion with the prefix Tainted is named with a text in English and in French, never with the raw key
- [ ] #3 business-rules.md gives where the text of a magic name part comes from, with its source; rules-implementation.md names the code; game-data-update.md the file to refresh
- [ ] #4 The golden files that change are reviewed line by line: only names may change
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
