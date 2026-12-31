---
id: TASK-250
title: 'Runeword workshop: what can be made with the runes and the bases owned'
status: To Do
assignee: []
created_date: '2026-12-29T19:07:08Z'
updated_date: '2026-12-31T14:58:25Z'
labels:
  - backend
  - frontend
milestone: m-13
dependencies:
  - TASK-258
type: feature
ordinal: 258000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Collection says which runewords were found, not which ones can be made now. The runes and the bases are spread over the characters, the mules and the stashes, so the user has to look for each of them by hand. The user asks for a workshop of the runewords (2026-12-29). Nothing is written to the saves: the runeword itself is made in the game.

No milestone: the user has not chosen the version yet.

TASK-183 (overlay, 2.0) already asks for the runes in stock, the runewords that can be made or are one rune short, and the cube upgrades, shown in the overlay and in the ordinary application. This task covers the ordinary application. When it is launched, TASK-183 is reduced to its display in the overlay and to what is left out here.

Open points, to ask when the task is launched, with the proposals of the orchestrator:
- Where it stands: a tab of its own, or a sub-tab of the Collection. Proposal: a sub-tab of the Collection, near its runewords.
- What is listed: only what can be made, or every runeword sorted by what is missing. Proposal: every runeword in three groups: can be made, one rune short, the others.
- Which runes count: loose runes and the stacks of the materials tab. Proposal: both; a rune already in a socket never counts. Archived characters: to decide.
- Which bases count: exact number of sockets, empty sockets, kind allowed, quality allowed by the game. Bases without sockets, or with another number of sockets: left out, or shown as a possible work of the cube or of Larzuk.
- How the bases are sorted when several fit: ethereal, defense or damage, requirements, bonuses of the base to skills.
- Whether the bases are linked to a character that can wear them.
- Runes shared by several runewords: each runeword is judged alone, or a plan of several is made. Proposal: judged alone.
- Rune upgrades in the cube (three or two of a rune give the next one, with a gem): in this task or later. The recipes table of the game is not embedded yet (criterion of TASK-183).
- Actions: open the owner of a rune or of a base, put them all in the move buffer, or make a favourite list of them.
- Runewords limited to a kind of game or to the ladder: to check in the game tables.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The open points of the description are asked to the user before development
- [ ] #2 The runes in stock are counted over the owners kept by the user decision, for the game mode shown
- [ ] #3 Each runeword of the kind of game shown says whether it can be made now, and otherwise which runes or which base are missing
- [ ] #4 A runeword that needs the same rune twice asks for two of them
- [ ] #5 Only the bases that the game accepts for the runeword are offered
- [ ] #6 Each rune and each base offered says where it is, with a link to its owner
- [ ] #7 The list follows the saves after each scan
- [ ] #8 Each rule has its source in business-rules.md; functional-specification.md and the user guide describe the workshop
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
