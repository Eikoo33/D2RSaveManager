---
id: TASK-249
title: Try an item on a character
status: To Do
assignee: []
created_date: '2026-12-29T19:06:27Z'
updated_date: '2026-12-29T22:34:26Z'
labels:
  - backend
  - frontend
dependencies:
  - TASK-258
type: feature
ordinal: 257000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The sheet gives the statistics of a character with the items it wears. To know what another item would change, the user has to move it in the saves, or put it on in the game. The user asks to try an item on a character in the application (2026-12-29). Nothing is written to the saves.

No milestone: the user has not chosen the version yet.

TASK-199 asks for the same comparison in the overlay (2.0). The calculation should serve both, so TASK-199 would only keep its display.

Open points, to ask when the task is launched, with the proposals of the orchestrator:
- Where it starts: from the card of an item ("Try on…", then the character), from an empty or worn slot of the sheet, or both. Proposal: the card of an item first.
- Which characters: active characters only, or the mules and the archived ones too. Proposal: active characters without the mules.
- Which slot for a ring, a one-handed weapon and the two weapon sets. Proposal: the slot is chosen, the set shown being the default.
- What a two-handed weapon does to the shield. Proposal: the shield is taken off in the trial, and the screen says it.
- What is compared: main statistics, resistances, advanced statistics, damage of the skills. Proposal: everything the sheet shows, and only the lines that change.
- How it is shown: a before / after window, or the whole sheet in trial mode with the differences in colour.
- One item at a time, or several (a whole set, charms of the inventory). Proposal: worn items, several at a time, the charms later.
- The mercenary: in this task or later.
- An item whose requirements are not met: refused, or tried with its missing requirements shown. The bonuses of the item itself may count in the requirements: to check in the rules.
- An item never found (reference card of the Collection): in this task or later.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The open points of the description are asked to the user before development
- [ ] #2 An item owned anywhere can be tried on a character at a slot it fits, without any write to the saves
- [ ] #3 The values before and after are shown for each statistic that changes, a gain and a loss being told apart
- [ ] #4 The values after are those the sheet gives once the item is really worn, set bonuses and requirements of the other items included
- [ ] #5 An item the character cannot wear says why, by the rules of the item move
- [ ] #6 Leaving the trial brings back the values of the save
- [ ] #7 business-rules.md, functional-specification.md and the user guide describe the trial
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
