---
id: TASK-177
title: 'Overlay: study document and remaining measurements'
status: In Progress
assignee: []
created_date: '2026-12-23T22:10:21Z'
updated_date: '2026-12-30T19:15:59Z'
labels:
  - docs
  - backend
milestone: m-13
dependencies: []
references:
  - doc/design/overlay-v1-mockup/README.md
type: docs
ordinal: 185000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The study of TASK-148 lives in a French working note outside git. Its results, its measurements and the architecture chosen must be a document of the repository before any code, and five measurements were cut short. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 doc/design/ holds the overlay study in English: technology comparison with licences, architecture (processes, windows, keyboard, single tray icon), measured memory and start-up, the table of the 23 mockup states, risks
- [ ] #2 The document is indexed in llm.md and doc/index.md and reviewed by doc-reviewer
- [ ] #3 Measured and written in the document: memory of a hidden window with the low memory level, with the suspended page, and after destroying then recreating the panel
- [ ] #4 Measured and written: whether two windows share state through BroadcastChannel and local storage
- [ ] #5 The two keyboard anomalies of the prototype log are explained or reproduced by a test window that never takes the keyboard
- [ ] #6 No measurement window is opened on the user's desktop without their go-ahead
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
| 1 | 1 | rust-developer | English study document in doc/design/overlay-study.md, from the French working note; indexed in llm.md and doc/index.md; doc_links check | | not needed (documents only) | in progress |
| 1 | 2 | doc-reviewer | wording of the document | | | to do |
| 2 | 3 | orchestrator, with the user's go-ahead | remaining measurements with the throw-away lab program: low memory level, suspended page, destroy and recreate, BroadcastChannel, keyboard anomalies | | | waits for the go-ahead |
| 2 | 4 | rust-developer | measurements written into the document | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-23 | The keyboard anomaly of the band (it took the keyboard at three moments of the in-game test) is explained and fixed in TASK-179; this task keeps the anomaly of the open panel that loses then takes the keyboard again | orchestrator |
| 2026-12-23 | The suspension of a hidden page cannot be measured: `wry` does not support it on Windows; criterion 3 keeps the low memory level and the destroy-then-recreate measurements | finding of the developer |

Increment 1 and 2 done: document written (commits cdca6915, 83fa3aa2, efa25644 on wt/t177), reviewed by doc-reviewer (19 passages), merged into feature/overlay (b92f2fed); doc_links 0 problem. Remaining: the measurements, which wait for the user's go-ahead.

**Merge into `main` (2026-12-30).** The user asked for it before the waves 5 to 8. `feature/overlay` is merged into `main` by `7db080dce`, version 2.0.0-beta.

| Check | Result |
|---|---|
| Rust, at `4b9e57358` (the backend did not change after it), without mutations | GATES OK, 4856 passed, 3 ignored |
| Front end, at `7d165359a` (the code did not change after it) | green, 6298 tests, 223 files |
| groma scan and lint, at `7db080dce` | map unchanged, 35 findings, 35 accepted, 0 new |

The task stays open until the second trial in the game.
<!-- SECTION:NOTES:END -->
