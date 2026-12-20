---
id: TASK-92
title: >-
  Character sheet: button that returns an archived character to the game, moved
  and renamed
status: Done
assignee: []
created_date: '2026-12-19T22:59:43Z'
updated_date: '2026-12-20T07:08:46Z'
labels:
  - frontend
  - docs
milestone: m-10
dependencies: []
type: enhancement
ordinal: 100000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On the sheet of an archived character, the button "Restaurer dans le jeu" / "Restore to the game" (i18n key detail.restore, CharacterDetail.vue) moves the character back to the active characters or mules. It is only reachable from the Items sub-tab of the sheet, in the action bar above the item list, and its label is not clear (it reads like the restore of a backup).

Asked by the user on 2026-12-19, with a screenshot of the sheet of MuleItemXIX (archived mule, Items sub-tab, the button framed in green):

- move the button to the top right of the sheet, or to another place proposed by the orchestrator;
- rename it: "Retour mule active" for a mule, "Retour personnage actif" for a character.

Open points, asked to the user when the task is started:

| Point | Proposal of the orchestrator |
|---|---|
| Place of the button | in the header of the sheet, on the right of the name and badges, visible whatever the sub-tab (Overview, Character, Items) |
| The menu "Déplacer vers…" next to it (moves the character to another archive folder, or archives an active character) | moved with the button to the header, since it is the same family of action and is also reachable only from the Items sub-tab today |
| Exact labels in French | "Retour en mule active" / "Retour en personnage actif", or the user's wording as given |
| Labels in English | "Back to active mules" / "Back to active characters" |
| Look | primary button as today |
| Confirmation and behaviour of the action | unchanged |
| Milestone | to choose |
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open points of the description and the milestone are asked to the user through the question dialog and recorded in the notes before any development
- [x] #2 On the sheet of an archived character, the button that returns it to the game is visible and usable from every sub-tab of the sheet, at the place chosen by the user
- [x] #3 Its label says where the character goes: one wording for a mule (name matching the mule setting), another for a character, in French and in English
- [x] #4 The button is not shown on the sheet of an active character nor on the read-only sheet of a dated backup, as today
- [x] #5 The action itself is unchanged: same move, same messages, same refusals
- [x] #6 frontend-character-sheet.md, ui-design-character-sheet.md, functional-specification.md and the user guide (text, and screenshots that show the action bar) describe the new place and labels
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
Branch `feature/restore-button`, created from `main`; `main` (with TASK-91) merged into it before the final check.

| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 1 | frontend-developer | Button moved from the action bar of Items to the header of the sheet (class `primary restore`, shown for an archived character that is not a backup sheet), labels `detail.backToActiveMules` / `detail.backToActiveCharacters` in en and fr, key `detail.restore` removed; "Move to…" stays in Items; tests; functional specification, frontend-character-sheet.md, ui-design-character-sheet.md | b1c748a9 / merge on the feature branch | 101 files, 1736 tests, 100% lines and branches, build OK | Done |
| 2 | 2 | orchestrator | User guide (Archiving a character), PDF, testing.md; no screenshot shows the sheet of an archived character | 6bdffdc8 | merged result 6bdffdc8: 1736 tests, 100%, build OK | Done |
| 3 | 3 | orchestrator | Screenshots of the header on a copy of the reference saves (1440, 1100 and 900 px, en and fr): one line at 1440, two lines at 1100, the button covers the name at 900 px, accepted by the user | | | Done |
| 3 | 4 | orchestrator | Merge into main (a080ef8d, not pushed on the user's request), groma scan and lint: 29 findings, 29 accepted, 0 new | a080ef8d | | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | Milestone 1.7 (set by the user in the board) | user |
| 2026-12-20 | Place: the header of the sheet, on the right of the name and badges, visible whatever the sub-tab | user |
| 2026-12-20 | The menu "Déplacer vers…" stays in the Items sub-tab: only the button moves | user |
| 2026-12-20 | French labels: "Remettre dans les mules actives" for a mule, "Remettre dans les personnages actifs" for a character | user |
| 2026-12-20 | English labels: "Back to active mules" / "Back to active characters" | user |
| 2026-12-20 | Look (primary button), confirmation and behaviour of the action unchanged | orchestrator |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | The labels are in locales/en.ts and fr.ts, never in the component | user |
| 2026-12-20 | The button stands before the hardcore banner, which stays next to the close button; it takes at most 40% of the header width and its label wraps in a narrow sheet; class restore; the action asks no confirmation today (it only offers to force while the game runs) and is unchanged | developer, reported to the user |

| Date | Decision | By |
| --- | --- | --- |
| 2026-12-20 | At 900 px the button covers the name of the character (the sheet is already squeezed at that width): accepted as it is | user |
| 2026-12-20 | Merged into main without push | user |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged into main by a080ef8d (branch feature/restore-button), shipped in release 1.7. Not pushed yet (user's request).

- On the sheet of an archived character, the button that returns it to the game is in the header, on the right, from every sub-tab; the menu Move to… stays in Items.
- Labels: Back to active mules / Back to active characters; Remettre dans les mules actives / Remettre dans les personnages actifs.
- Checks on the merged result: front end 1736 tests, 100% lines and branches, build OK; backend unchanged; groma scan and lint: 29 findings, 29 accepted, 0 new.
- Known and accepted: at 900 px wide the button covers the name of the character.
<!-- SECTION:FINAL_SUMMARY:END -->
