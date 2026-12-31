---
id: TASK-160
title: Floating item card that folds to a compact card
status: Done
assignee: []
created_date: '2026-12-23T13:34:15Z'
updated_date: '2026-12-23T14:01:43Z'
labels:
  - frontend
  - docs
milestone: m-11
dependencies: []
priority: medium
type: enhancement
ordinal: 168000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request of 2026-12-23: on the floating cards it would be useful to fold the information to get a smaller card. Proposal chosen by the user (dialog with three mockups): the compact card. A button in the head of the card, beside the pin, folds it: the compact card keeps the image, the name, the base and the quality line, and hides the place (owner, location, size), the characteristics and requirements, the properties and the box of the favourite lists. The same button unfolds it. The fold is per card: a new card always opens unfolded. Applies to every floating card built on the shared base (character sheet, Move and Favourites sub-tabs of the Transfer tab, Collection wall if it uses the same card). The docked card of the Items tab is not concerned.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A floating card has a fold button in its head; folded, it shows only the image, the name, the base and the quality line, with the pin and the close button
- [x] #2 The same button unfolds the card; its label and tooltip say what it does, in English and in French, and it works with the keyboard
- [x] #3 The fold is kept per card while the card is open (after a drag of the card, a refresh of its item, a pin); a new card opens unfolded
- [x] #4 A folded card stays inside the page and keeps its place; unfolding it keeps it inside the page
- [x] #5 The look and the behaviour are described in ui-design.md, frontend.md and functional-specification.md
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | frontend-developer | Fold button (drawn chevron) in `CardTools`, state `folded` in the card of `useFloatingCards`, prop `compact` of `ItemTooltip`, texts `itemCard.fold` / `itemCard.unfold`, documents | a757fdf0, 466258bb / merge of main 1658b0cc | PASS on 1658b0cc: 3683 tests in 154 files, 100% lines (4581) and branches (3525), build OK | Done |
| 2 | review | doc-reviewer (three) | Wording of functional-specification, frontend (with frontend-character-sheet and frontend-item-move), ui-design (with architecture) | 01f99944 | documents only | Done |
| 3 | 2 | frontend-developer | Runes of a runeword kept in the folded card; six facts of the review corrected | bc89204e / merge of main b5ccfc3e, merge 5024c13a | PASS on b5ccfc3e: 3704 tests in 155 files, 100% lines (4598) and branches (3536), ledger empty, build OK | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Form: a compact card (picture, name, base, quality line), not a card with foldable blocks | user |
| 2026-12-23 | The fold is per card; a new card opens unfolded | user |
| 2026-12-23 | The runes of a runeword stay visible in the folded card (criterion 1 widened by this decision) | user |
| 2026-12-23 | The card of an entry of the Collection wall (another component) gets no fold | user |
| 2026-12-23 | The button is a drawn chevron of 14 px at the left of the pin; the folded card keeps its width and its band of 35 px at least; the lines unidentified, ethereal and sockets are hidden with the rest | developer, shown to the user |
| 2026-12-23 | Each click on the button lets the card go up again when it would pass the bottom of the window | developer |

| Check | Result |
|---|---|
| Final runner | PASS on b5ccfc3e (same tree as the merge 5024c13a): 3704 tests in 155 files, 100% lines and branches, ledger empty, build OK |
| Backend | not touched by the task |
| Screenshots on a test server (build of bc89204e), 1440 x 900 | Transfer, card of an amulet of the shared stash: unfolded with the chevron, the pin and the cross; folded to its picture, name, base and quality line |
| Not checked | a folded runeword on screen; the heights (about 160 px for one cell, 245 px for four) are computed from the CSS; Enter and Space on the button (native button, not simulated in the tests); the band of the unfolded card now keeps 96 px for three buttons, so a long place wraps more often at 268 px |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge: 29 findings, 29 accepted, 0 new, 0 stale |

Documents modified: functional-specification.md (EF-PERS-12, EF-DEP-04, EF-COL-07), frontend.md, frontend-item-move.md, frontend-character-sheet.md, ui-design.md, architecture.md, testing.md.

Definition of Done item 3 left unchecked: the user guide, its screenshots and its PDF follow in TASK-147.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A floating item card (Transfer, Favourites, character sheet) has a fold button at the left of its pin. Folded, it shows its picture, its name, the runes of a runeword, its base name and its quality line; the same button unfolds it. The fold is kept per card while it is open. Docked cards and the card of the Collection wall do not fold. Merge commit 5024c13a on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
