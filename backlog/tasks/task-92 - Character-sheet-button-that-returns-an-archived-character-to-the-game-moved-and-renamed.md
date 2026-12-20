---
id: TASK-92
title: >-
  Character sheet: button that returns an archived character to the game, moved
  and renamed
status: To Do
assignee: []
created_date: '2026-12-19T22:59:43Z'
updated_date: '2026-12-20T06:22:54Z'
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
- [ ] #1 The open points of the description and the milestone are asked to the user through the question dialog and recorded in the notes before any development
- [ ] #2 On the sheet of an archived character, the button that returns it to the game is visible and usable from every sub-tab of the sheet, at the place chosen by the user
- [ ] #3 Its label says where the character goes: one wording for a mule (name matching the mule setting), another for a character, in French and in English
- [ ] #4 The button is not shown on the sheet of an active character nor on the read-only sheet of a dated backup, as today
- [ ] #5 The action itself is unchanged: same move, same messages, same refusals
- [ ] #6 frontend-character-sheet.md, ui-design-character-sheet.md, functional-specification.md and the user guide (text, and screenshots that show the action bar) describe the new place and labels
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
