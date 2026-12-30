---
id: TASK-186
title: 'Overlay wave 8: finish (screens, measurements, user guide, release 2.0)'
status: To Do
assignee: []
created_date: '2026-12-23T22:11:06Z'
updated_date: '2026-12-30T19:16:05Z'
labels:
  - backend
  - frontend
  - installer
  - docs
milestone: m-13
dependencies:
  - TASK-182
  - TASK-185
references:
  - doc/design/overlay-v1-mockup/README.md
type: feature
ordinal: 194000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Last wave before the merge of feature/overlay into main for 2.0. Part of the overlay above the game (study and decisions: TASK-148). The overlay is the executable d2r-overlay.exe (Rust, tao, wry / WebView2) showing a dedicated page of the Vue front end; it reads nothing from the game and never moves an item while the game runs. Work goes to the long-lived branch feature/overlay; main only gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The overlay places itself correctly with several screens and with the Windows display scaling
- [ ] #2 Memory and start-up are measured with the real pages and written in the documentation; frame rate is checked in game with a counter
- [ ] #3 The user guide describes the overlay, with its screenshots and its PDF
- [ ] #4 A manual procedure describes the test of the overlay above the game in the three display modes
- [x] #5 feature/overlay is merged into main after the final green of the runners
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-29 | Release 2.0 holds the waves 1 to 8 | user |
| 2026-12-29 | The moment of the merge of the overlay into main, before or after the waves 5 to 8, is decided when release 1.10 is out. The three ways are compared in the notes of TASK-258 and TASK-259 | user |

**Merge into `main` (2026-12-30).** The user asked for it before the waves 5 to 8. `feature/overlay` is merged into `main` by `7db080dce`, version 2.0.0-beta.

| Check | Result |
|---|---|
| Rust, at `4b9e57358` (the backend did not change after it), without mutations | GATES OK, 4856 passed, 3 ignored |
| Front end, at `7d165359a` (the code did not change after it) | green, 6298 tests, 223 files |
| groma scan and lint, at `7db080dce` | map unchanged, 35 findings, 35 accepted, 0 new |

| Date | Decision | By |
|---|---|---|
| 2026-12-30 | The overlay is merged into `main` now, before the waves 5 to 8. Each next wave has its own branch, created from `main` | user |
| 2026-12-30 | `feature/overlay` is deleted on GitHub once the user has pushed `main` | user |
| 2026-12-30 | The milestone 1.11, empty, is removed: `main` is at 2.0-beta | user |
<!-- SECTION:NOTES:END -->
