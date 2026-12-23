---
id: TASK-178
title: 'Overlay study: can a run be recognised from the save writes'
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:26Z'
updated_date: '2026-12-23T22:24:05Z'
labels:
  - backend
milestone: m-13
dependencies: []
references:
  - doc/design/overlay-v1-mockup/README.md
type: spike
ordinal: 186000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The user wants the run counter of a session guessed from the saves, since nothing is read from the game. Nobody knows yet whether a save write tells a game exit from a periodic save. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The study says what changes in a .d2s between two writes of the same session and between two games, from reference saves or copies
- [ ] #2 It says whether a game exit can be told from a periodic save, with which fields and how reliably
- [ ] #3 It ends with a recommendation the user validates: automatic count, proposed count to confirm, or manual count only
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | read-only study: fields of a .d2s that change between two writes and between two games (d2r-save parser, reference saves), what the scan already knows of a write; findings and recommendation written into the notes of the task, no feature code | none (notes only) | not needed | in progress |
| 2 | 2 | orchestrator | conclusion put to the user by the question dialog | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read-only study by a developer, 2026-12-23. No file of the repository changed. Origin of each fact: [C] seen in the code, tests or documents of the repository; [O] seen in the bytes of the reference saves; [G] general knowledge of the format or of the game, not verified here.

Conclusion: the repository cannot settle the question. Each reference character exists at one moment only (17 files, one version each in git), so no pair shows what changes between two writes. No known field of a `.d2s` says "the game was just left".

Fields of the `.d2s` (`read_character_section`, `skip_npcs`, `read_stats` of `d2r-save` `character.rs`)

| Field | Offset v104-105 | Offset v97-103 | Read by the crate | Changes when | Evidence |
|---|---|---|---|---|---|
| File size | 0x08 | 0x08 | skipped (`graft.rs` fixes it) | with the content | [C] [O] |
| Checksum | 0x0C | 0x0C | skipped (`d2s_checksum` exists) | with any byte | [C] [O] right in the 14 files |
| Creation date | 0x1C | 0x2C | skipped | never: 0 in the 14 files | [O] |
| Last save date | 0x20 | 0x30 | yes, `last_save_time`, in seconds, used by no production code | expected at each write | [C] [O], frequency [G] |
| Play time | 0x24 | 0x34 | skipped | never: `FFFFFFFF` in the 14 files | [O] |
| Town per difficulty, 3 bytes | 0x98 | 0xA8 | skipped | change of act or difficulty | [O], meaning [G] |
| Map seed | 0x9B | 0xAB | skipped | open question | [C] named, [O] differs per character |
| Current life, mana, stamina | section `gf` | section `gf` | decoded then dropped | probably at each write in game | [O], frequency [G] |

What the backend observes today

| Topic | Fact |
|---|---|
| Triggers | `STARTUP`, `SCHEDULED` (10 min by default), `MANUAL`, `CHANGE`, `LIVE` (game running: check every 2 s by default, scan only when a file changed) |
| Method | regular polling, no file-system watching; `quick_fingerprint` compares path, date and size of the `.d2s` and `.d2i` only |
| Kept between scans | parsed saves (`ParseCache`, the old version replaced), the `Snapshot` with `last_modified`, one signature per save, up to 2000 scans in `history/scans.json` |
| Hook for an observer | `RecordedScans::after_each_scan`, assembled in `recorded_scans` of `facade.rs`; it only gets the new `Snapshot`, so the observer keeps the last values itself |
| Pitfall 1 | the last write can be seen late: `live_check_if_due` only scans while the game runs, so a write just before the game closes waits for the next scheduled scan |
| Pitfall 2 | two writes between two checks count as one |
| Pitfall 3 | the application writes saves too (archive, restore): those must not count |
| Online characters | handled nowhere by the project; their runs would be invisible [G] |

Candidate rules

| Rule | Signal | Expected reliability | Main weakness |
|---|---|---|---|
| (a) map seed changes | field to add to the parser | probably poor: offline, the map would stay the same at equal difficulty [G] | would miss every run at the same difficulty |
| (b) every new save date | nothing to add | weak alone | periodic saves of a long game count as runs |
| (b') gap between writes shorter than the automatic period | nothing to add | medium if the period is fixed, unknown otherwise | writes on events |
| (c) D2R process start and stop | nothing to add | good for sessions, none for runs | |
| (d) manual button | nothing to add | the user's | forgotten clicks |
| (e) files written together at exit (`.d2i`, `.map`, `.ma0`, `.ctl`, `.key`) | widen the list of watched files | unknown, the most promising if one file is written at exit only | that file also written during a game |

Missing evidence: a capture during play with an offline character: three games in a row at the same difficulty, one game longer than 15 minutes, one game left in less than a minute, one game in another difficulty, one game cut with Alt+F4, one visit to a mule; for each, the time of entering and leaving, and after each write a copy of the `.d2s` and `.d2i` with the date and size of every file of the folder. A throw-away script outside the repository would read the saves folder every second and copy what changed: it reads the real saves, so it needs the user's explicit agreement.

Recommendation of the developer: a proposed count the user corrects (+1 / -1), if the capture validates rule (e) or (b'); the manual count is delivered in every case; no automatic count for now. Confidence before the capture: low to medium.

Work seen for TASK-184: session in memory with manual count; routes and contract; parser fields if rule (a); watched files if rule (e); observer on `after_each_scan` with mules excluded; a last check when the game closes; events to log (session started, run proposed with its reason, count corrected).

Decisions of the user, 2026-12-23

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The user accepts a capture during play, with a throw-away script that only reads the saves folder and copies what changed | user |
| 2026-12-23 | If detection works: a proposed count the user corrects (+1 / -1); the manual button always exists | user |
| 2026-12-23 | A visit to a mule does not count as a run | user |
| 2026-12-23 | One counter per character | user |
| 2026-12-23 | The capture is put on hold: the user first wants a first wave with the overlay, the search and the card | user |

State: the capture script exists outside the repository (C:\Users\Public\overlay-study\capture\capture.ps1) and is not validated yet: its test on a fake folder stopped on an error of the test harness (console key reading with a redirected input) before any change was detected.
<!-- SECTION:NOTES:END -->
