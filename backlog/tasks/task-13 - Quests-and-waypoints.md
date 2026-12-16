---
id: TASK-13
title: Quests and waypoints
status: Done
assignee: []
created_date: '2026-12-16T19:00:10Z'
updated_date: '2026-12-16T19:34:44Z'
labels:
  - backend
  - frontend
  - game-data
milestone: m-8
dependencies: []
type: feature
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Quests and Waypoints tab of a character (state, rewards to collect, waypoints, quest icons, summary and legend), save format of the quests and waypoints, open in-game checks; merged into `main` (419daf9).

> Working file of the feature (branch `feature/quests`, created from `main` on 2026-12-15). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to `doc/functional/roadmap/archive/`.

**State (2026-12-15): Q1 to Q9 done and merged into `feature/quests`; final check of the merged branch green (backend `GATES OK`, 2148 tests; front end 1054 tests, 100% lines and branches, build OK). Left: the in-game checks of the open questions, the user guide (screenshots), then the merge into `main` when the user says the feature is finished.**

### Goal

User's request (2026-12-15): the state of the quests of a character, in a new tab of its sheet.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| # | Increment | Owner | State |
|---|---|---|---|
| Q1 | `d2r-save`: read the 27 quest words of each difficulty and the 39 waypoint bits (`Character.quests`, `Character.waypoints`), `anya_scrolls` derived from them | rust-developer | done (fa81c77, runner: GATES OK, 104 mutants of `character.rs`, none missed) |
| Q2 | `d2r-core`: string tables `quests.json` / `levels.json` (reduced) and quest / waypoint names by language, `quest_names` module | rust-developer | done (8a91435, ab24764; runner: GATES OK, 2122 tests; mutants of `quest_names.rs`: none missed) |
| Q3 | `d2r-core`: state and reward of a quest from its word (rules above), `quest_status` module, `RG-QUE-01` | rust-developer | done (d9e07c2, runner: GATES OK, 2130 tests, mutants: none missed) |
| Q4 | `d2r-app` / `d2r-http`: `CharacterDetail.quests` (`models/quests.rs`, `Snapshot.quests`), golden files, `openapi.yaml` | rust-developer | done (2ab9c9f; runner: GATES OK, 2148 tests; mutants of the diff: 6 caught, 7 unviable, none missed) |
| Q5 | Front end: Quests tab (grid by act, three difficulty columns, quests with their icon then waypoints), i18n, not for mules; `QuestsPanel`, `questIcons.ts` | frontend-developer | done (59d81fc; runner: 1054 tests, 100% lines and branches, build OK) |
| Q6 | `d2r-core` `quest_status`: reward `personalize` for Betrayal of Harrogath | rust-developer | done (37d7d4c; runner: GATES OK, 2142 tests; mutants of `quest_status.rs`: none missed) |
| Q7 | Front end: label of `personalize`, quests and waypoints side by side on a wide window | frontend-developer | done (1359954; runner: 1054 tests, 100% lines and branches, build OK) |
| Q8 | Golden files and `openapi.yaml` (enum `personalize`), after Q4 and Q6 | rust-developer | done (17aa273: `a5q4` of Eikar, Lydia and Archive-Lydia `personalize`; checked with Q4) |
| Q9 | Front end: tab renamed "Quests and Waypoints" / "Quêtes et points de passage" | frontend-developer | done (593561e; checked on the merged branch) |
| Q10 | Front end: quest icons 36 px, both tables framed | frontend-developer | done (ec27d11; runner: 1054 tests, 100% lines and branches, build OK) |
| Q11 | Front end: right column of the tab, summary (rewards to collect, unfinished quests by difficulty) and detail of a clicked quest; `QuestDetails`, `RG-QUE-02` | frontend-developer | done (113f94a; runner on the merged branch: 1071 tests, 100% lines and branches, build OK) |
| Q12 | Front end: legend of the marks, framed, in the right column below the summary / detail | frontend-developer | done (2bd1906; runner: 1075 tests, 100% lines and branches, build OK) |
| Q13 | Front end: narrower difficulty columns, quest and waypoint names wrapping instead of being cut | frontend-developer | done (e9da8c3; checked on the merged branch) |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

- **Detail** (user decision, 2026-12-15, among "state + rewards", "state only", "done or not"): for each quest of each difficulty, its state (done, started, not started) and the rewards not collected yet.
- **Layout** (user decision, 2026-12-15, among a three-column grid and a difficulty selector): a new **Quests** tab of the character sheet, one row per quest grouped by act, one column per difficulty (Normal, Nightmare, Hell).
- **Waypoints** (user decision, 2026-12-15): shown too, in the same tab, under the quests, with the same grid (one row per waypoint grouped by act, one column per difficulty).
- **Not for mules** (user decision, 2026-12-15: "we do not show the quests and waypoints for the mules"): the Quests tab is not offered on the sheet of a mule (name matching `muleRegex`, `isMule` of `store.ts`); the API serves `quests` for every character, the choice is the front end's (orchestrator choice).
- **No signal outside the sheet** (user decision, 2026-12-15): the information is only in the new tab (no marker in the character list nor in the overview).
- **Save format** (orchestrator choice, 2026-12-15; source: [dschu012/d2s](https://github.com/dschu012/d2s) `src/d2/versions/default_header.ts` and `types.ts`, [krisives/d2s-format](https://github.com/krisives/d2s-format); checked on the reference saves):
  - quests section `Woo!`: marker, 6 bytes (version, size), then 96 bytes per difficulty (Normal, Nightmare, Hell). In a difficulty block, one little-endian 16-bit word per quest, at the byte offsets: act I 2, 4, 6, 8, 10, 12; act II 18 … 28; act III 34 … 44; act IV 50, 52, 54; act V 70, 72, 74, 76, 78, 80 (order of the game: act IV is The Fallen Angel, Terror's End, Hell's Forge);
  - bits of a quest word: 0 completed (reward received), 1 requirements met (reward not collected yet), 2 quest received, 12 closed, 13 done in the current game; bit 7 of Prison of Ice: Anya's scroll read (already used by the statistics);
  - waypoints section `WS`: marker, 6 bytes, then 24 bytes per difficulty: 2 bytes, then a 39-bit field read from the least significant bit of the first byte (bit 0 Rogue Encampment … bit 38 Worldstone Keep Level 2, order of the d2s library).
- **Quest state** (orchestrator choice, 2026-12-15, to be confirmed in the game): `done` if bit 0 or bit 1 is set; `started` if the word is not 0 otherwise; `notStarted` if the word is 0.
- **Rewards** (orchestrator choice, 2026-12-15, to be confirmed in the game): a quest whose bit 1 is set and bit 0 is clear has a reward to collect: `imbue` for Tools of the Trade (Charsi), `socket` for Siege on Harrogath (Larzuk), `personalize` for Betrayal of Harrogath (Anya, decision below), `pending` for the others; Prison of Ice done (bit 0) with bit 7 clear: `scroll` (Anya's scroll of resistance not read). Akara's respecialisation: not decided (no source; see the open questions).
- **Names** (orchestrator choice, 2026-12-15): from the game's string tables `quests.json` (quest titles, keys `qstsa<act>q<n>`) and `levels.json` (area names, matched on their `enUS` value, the key differing for some areas: `Kurast Docktown`, `Rigid Highlands`…) of D2ItemToolkit (`data/d2r/strings/`, MIT, like the other string tables), reduced to the 27 quests and 39 areas used, `enUS` / `frFR`, in the interface language (`ui`), surrounding spaces trimmed.
- **Quest icons** (user request, 2026-12-15: "show the quest icons too"): each quest row shows the icon of its quest log. Images (orchestrator choice): the game's quest icons from [diablo2.io](https://diablo2.io/quests/) (`/styles/zulu/theme/images/items/<file>_graphic.png`, 100 × 100 PNG), like the skill icons of the mercenary, in `frontend/src/assets/quests/<id>.png` named after the quest `id` of the API. The site numbers them in the order of the game's quest log, not of the save: the file of each quest is taken from its quest page (`a1q3` Tools of the Trade ← `act1q5`, `a1q4` ← `act1q3`, `a1q5` ← `act1q4`; `a3q1` Lam Esen's Tome ← `act3q4`, `a3q2` ← `act3q3`, `a3q3` ← `act3q2`, `a3q4` ← `act3q1`; `a4q2` Terror's End ← `act4q3`, `a4q3` Hell's Forge ← `act4q2`; act V `act5-<n>`; the others under the same number).
- **API** (orchestrator choice, 2026-12-15): `CharacterDetail.quests: QuestAct[]` (5 acts, empty for a save whose sections were not read):
  - `QuestAct { act: 1–5, quests: QuestLine[], waypoints: WaypointLine[] }`;
  - `QuestLine { id, name, difficulties: QuestStatus[3] }`, `id` the stable key `a<act>q<n>` (`a1q1` … `a5q6`);
  - `QuestStatus { state: 'done' | 'started' | 'notStarted', reward: 'pending' | 'imbue' | 'socket' | 'scroll' | null }`;
  - `WaypointLine { name, active: boolean[3] }`.

### Open questions

- Meaning of the other bits (for example Eikar, Nightmare, Sisters' Burial Grounds `0x000C`: bits 2 and 3 without bit 0 nor 1, shown as started; most likely a quest started then skipped, as Blood Raven can be; bit 15 set on many words of the reference saves: Tools of the Trade `0x804A`, Siege on Harrogath `0x9021`), and Akara's respecialisation: to check with the user in the game.

- **Display** (frontend developer's choices, 2026-12-15, recorded in `ui-design.md`): two tables in the style of the statistics, quests then waypoints (side by side when the tab is wide enough, stacked otherwise, Q7: each table at least 340 px and at most 620 px, `flex-wrap`), acts as gold Georgia headings; quest row: 24 px icon and name, then one centred cell per difficulty: ✔ done, ◐ started (muted), empty not started, a ★ next to the state for a reward to collect, in the warning yellow `#ffcc66` (`--gold` meaning selected / active); state and reward in words in the `title` / `aria-label` only; waypoints ✔ when active; no quests read: "Quêtes illisibles pour ce personnage" / "Quests unreadable for this character".

- **Anya's reward named** (user decision, 2026-12-15, after the screenshot of Eikar's tab): Betrayal of Harrogath (index 24, `a5q4`) with bit 1 set and bit 0 clear gives the reward `personalize` (Anya personalizes an item; to be confirmed in the game), shown as "Personnalisation d'Anya disponible" / "Anya's personalization available"; the API enum of `QuestStatus.reward` gains `personalize`.
- **Side by side on a wide window** (user decision, 2026-12-15): the quests table and the waypoints table side by side when the tab is wide enough for both, stacked otherwise. Threshold kept by the user (2026-12-15, among keeping it, compact waypoints, stacked only): each table at least 340 px, side by side from a tab of 696 px (a window of about 1,670 px with the character list open), so that the names stay readable.

- **Tab name** (user request, 2026-12-15: "rename the tab to 'Quests and waystone', in the interface language"): "Quests and Waypoints" / "Quêtes et points de passage" (orchestrator choice: the game's word for a waystone is *Waypoint* / *Point de passage*, already used by the second table).

- **Right column of the tab** (user decision, 2026-12-15, among "summary + detail on click", "summary only", "detail on click only"): on the quests tab, the column on the right of the sheet (the item card elsewhere) shows by default a **summary**: the rewards to collect, then the unfinished quests (started, not started), grouped by difficulty; a click on a quest row selects it and shows its **detail** there: the reward of the quest and the person who gives it, its state and reward in each difficulty; a way back to the summary. Developer's choices (2026-12-15): a difficulty where no quest is started nor done fits on one line ("27 quêtes non commencées"), listed in full as soon as one is; the selection is forgotten when the tab or the character changes; quest rows focusable, Enter / Space select, the chosen quest again goes back to the summary; quest icon 64 px in the detail.
- **Reward of each quest** (orchestrator choice, 2026-12-15, deduced from the game, to be checked by the user): texts of the front end (`quests.rewardOf.<id>`), see `business-rules.md`.
- **Quest icons 36 px** (user decision, 2026-12-15, among 32, 36 and 48 px; 24 px before).
- **Framed tables** (user request, 2026-12-15): the quests table and the waypoints table each in a frame, in the style of the existing panels (`.panel`). With the larger icons and the frame, each table's flex basis became 360 px plus the frame (Q10), then 340 px again with the narrower columns of Q13: side by side from a tab of 748 px, a window of about 1,720 px with the character list open.

- **Legend** (user request, 2026-12-15: "add a legend"; placement and wording: orchestrator choice): in the right column of the tab, below the summary or the detail of a chosen quest, in its own frame titled "Légende" / "Legend" (user decision, 2026-12-15: "on the right, below the detail, and frame it"; first placed above the tables), with the marks in their colours: ✔ done (waypoint: activated), ◐ started, ○ not started (the mark of the summary just above; the tables show nothing for that state), ★ reward to collect; the marks are decorative there (`aria-hidden`), the text says them; not shown without quests read.

- **Names no longer cut** (user decision, 2026-12-15, among "narrower columns + two lines", "narrower columns only", "higher threshold"): side by side, the quest names were cut ("Le cimetière des S…"); the difficulty columns shrink to the width of their marks and header, and a name still too long wraps onto a second line instead of being cut. Developer's choices (Q13): difficulty columns 64 px (the widest header, "Cauchemar", plus the marks), names wrapping with the icon kept centred on the left; at a tab of 748 px no name needs more than two lines, at a window of 1,800 px only a few long French names take two.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: published in release 1.4, merge commit 419daf9. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
