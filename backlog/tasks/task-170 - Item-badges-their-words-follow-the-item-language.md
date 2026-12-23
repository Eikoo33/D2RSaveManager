---
id: TASK-170
title: 'Item badges: their words follow the item language'
status: In Progress
assignee: []
created_date: '2026-12-23T17:50:31Z'
updated_date: '2026-12-23T17:50:36Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 178000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reported by the user (2026-12-23): in the lists, the words of the status badges of an item (ethereal, sockets, resistances, damage…) do not follow the language of the items. Cause read in the code: itemBadges.ts builds the words and some titles with t() and tCount(), which use the interface language, while the title of a statistic badge is the line of the properties sent by the backend, already in the item language. Rule of the project (two languages): what describes an item follows itemLanguage (tItem).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With an interface in one language and the items in another, the words of every badge of an item are in the item language, in every list that shows badges (general Items tab, sheets, favourites, buffer, transfer)
- [ ] #2 The tooltip (title) and the accessible name of a badge are in the item language too, counts included (sockets), with the plural rule of the item language
- [ ] #3 With the same language for both, nothing changes
- [ ] #4 frontend.md (two languages, badges) says which language the badges use
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
