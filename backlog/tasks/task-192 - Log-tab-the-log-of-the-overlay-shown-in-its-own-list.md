---
id: TASK-192
title: 'Log tab: the log of the overlay shown in its own list'
status: In Progress
assignee: []
created_date: '2026-12-26T07:12:07Z'
updated_date: '2026-12-30T19:16:03Z'
labels:
  - backend
  - frontend
milestone: m-13
dependencies:
  - TASK-179
type: feature
ordinal: 200000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The overlay writes its own log file, logs/d2r-overlay.log, in the data folder. The Log tab of the application reads the file of the backend only, though it offers the category overlay. The user wants the Log tab to also read the log of the overlay, in another list than the log of the application (user decision of 2026-12-26, answer to the open point of TASK-179 "log of the overlay in the Log tab"). Open points to ask when the task is launched: how the user goes from one list to the other (sub-tab, selector), whether the filters of level and text apply to the list of the overlay, whether the export of the logs holds the file of the overlay. Work goes to the branch feature/overlay; main gets it for 2.0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The Log tab shows the lines of the log of the overlay in a list separate from the log of the application
- [x] #2 The list of the overlay is empty, with a message, when the overlay never wrote a log
- [x] #3 The route that serves the log of the overlay is documented in api.md and openapi.yaml, with its golden files
- [ ] #4 The requirement EF-JRN-01 and the user guide describe the list of the overlay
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
| Wave | # | Agent | Content | Waits for | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|---|
| A | 1 | rust-developer | The route of the log also serves the log of the overlay, with the same filters of level and text; the export of the data holds the file of the overlay; contract, golden files, documents | | `b19558a3` / `c6620c48` | GATES OK, 3649 passed, 3 ignored | done |
| A | 2 | frontend-developer | Log tab: two sub-tabs, Application and Overlay; same filters, the filter of category hidden for the overlay; message of an empty list | 1 | `dd63c6ec` / `8335d49e` | 4450 tests in 175 files, 100%, build green | done |
| A | 1b | rust-developer | With increment 11 of TASK-180: the logs are read and exported during a rotation | 1 | `e590f897` / `5268e5c0` | GATES OK, 3714 passed, 3 ignored | done |
| B | 3 | orchestrator | Wording reviewed by doc-reviewer before each merge; merged result on `feature/overlay`: Rust 3716 passed, 3 ignored, front 4557 tests in 177 files; groma scan and lint (`4f1d3c5c`) | 1, 2 | `5b7f1ec5` | see TASK-180, increments 12 and 8 | done |
| C | 4 | developers | User guide: the Log tab and its two sub-tabs, the table of what the export holds, `data-tab.png`, the PDF; at the end of the feature | 3 | | | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions:

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | The task is started in parallel with TASK-180, on the branch `feature/overlay` | user |
| 2026-12-26 | Two sub-tabs in the Log tab: Application and Overlay, one list at a time | user |
| 2026-12-26 | The filters of level and of text apply to the list of the overlay; the filter of category is hidden for the overlay, which has one category | user |
| 2026-12-26 | The export of the data holds the file `d2r-overlay.log` | user |

Decisions and remarks after the delivery:

| Date | Decision | By |
|---|---|---|
| 2026-12-26 | The Log tab stays as delivered: the filter starts on Information, the chosen sub-tab is not remembered | user |
| 2026-12-26 | The export of the data works during a rotation of the logs (increment 1b) | user |
| 2026-12-26 | An export that holds the log of the overlay is refused by the older versions: accepted | user |

Not checked: the Log tab was not tried against the real backend. Open points kept for the user: an unreadable log of the overlay fails the export while the import skips it; two rare cases of the export documented and not fixed.

| 2026-12-26 | The export of the data succeeds without the log of the overlay when it cannot be read (increment t180-15, `ca2139fd` / `fbdd7c23`, GATES OK 3718 passed, 3 ignored). | user |

**Merge into `main` (2026-12-30).** The user asked for it before the waves 5 to 8. `feature/overlay` is merged into `main` by `7db080dce`, version 2.0.0-beta.

| Check | Result |
|---|---|
| Rust, at `4b9e57358` (the backend did not change after it), without mutations | GATES OK, 4856 passed, 3 ignored |
| Front end, at `7d165359a` (the code did not change after it) | green, 6298 tests, 223 files |
| groma scan and lint, at `7db080dce` | map unchanged, 35 findings, 35 accepted, 0 new |

The task stays open until the second trial in the game.
<!-- SECTION:NOTES:END -->
