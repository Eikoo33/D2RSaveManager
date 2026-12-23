---
id: TASK-170
title: 'Item badges: their words follow the item language'
status: Done
assignee: []
created_date: '2026-12-23T17:50:31Z'
updated_date: '2026-12-23T18:02:01Z'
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
- [x] #1 With an interface in one language and the items in another, the words of every badge of an item are in the item language, in every list that shows badges (general Items tab, sheets, favourites, buffer, transfer)
- [x] #2 The tooltip (title) and the accessible name of a badge are in the item language too, counts included (sockets), with the plural rule of the item language
- [x] #3 With the same language for both, nothing changes
- [x] #4 frontend.md (two languages, badges) says which language the badges use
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
| 1 | 1 | frontend-developer | `tItemCount` in `i18n.ts` (the counted text in the item language, sharing the plural rule of `tCount`); the words, titles and counts of `itemBadges.ts` read with `tItem` and `tItemCount`; documents | 251c8a36 | PASS on 251c8a36: 3982 tests in 162 files, 100% lines (4848) and branches (3708), ledger empty, build OK | Done |
| 2 | review | doc-reviewer | Wording of frontend.md, new-language.md, new-item-quality-or-field.md; six facts sent back to the developer | 73fd5a04 / merge a487c087 | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The words of the badges must follow the item language (reported as a defect) | user |
| 2026-12-23 | Left in the interface language, as labels of the interface: the tooltips "In the buffer" and "In: {lists}", the duplicate id, "N copies", the place, the owner, the titles of the groups, the filters and their labels | developer, shown to the user |
| 2026-12-23 | A text whose number is always 2 or more is read with `t()` (`badge.homonymCopies`, `items.copies`, `itemMove.title`, `itemMove.done`, `quests.summary.untouched`); frontend.md lists these keys and their reason | developer |

| Check | Result |
|---|---|
| Final runner | PASS on 251c8a36: 3982 tests in 162 files, 100% lines and branches, ledger empty, build OK; the commit after it holds documents only |
| Criterion 1 | only two lists show these badges: the results of the general Items tab and the Items tab of a sheet; the favourites, the buffer and the transfer show none |
| Facts found by the reviewer | six, all right and fixed (tItemCount in the tree of architecture.md, the uses of tItem, the fallback of a skill tree badge, the counted texts always plural, the heading "Four functions", the same icons in every item language) |
| Backend | not touched by the task |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge, result in the report of the orchestrator |

Not proved: no look in a real browser. Left open: the count of the copies of a runeword (`runeword.copies` of `RunewordPanel`) is a sentence of the interface that holds the category of the item, in the item language: the two languages can mix there.

Documents modified: frontend.md, functional-specification.md (EF-OBJ-04, EF-LANG-01), new-language.md, new-item-quality-or-field.md, architecture.md, testing.md, CLAUDE.md (two languages). Definition of Done item 3: nothing to change in the user guide.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The words, the tooltip and the counts of the status badges of an item are read in the item language, not in the interface language. A new function tItemCount applies the plural rule of the item language. Merge commit a487c087 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
