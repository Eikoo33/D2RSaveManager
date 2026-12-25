---
id: TASK-189
title: 'Overlay: try the tests of the real windows on the GitHub CI'
status: To Do
assignee: []
created_date: '2026-12-25T20:13:05Z'
labels:
  - backend
milestone: m-13
dependencies:
  - TASK-179
type: spike
ordinal: 197000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The four files of d2r-overlay that only call tao, wry, global-hotkey and Win32 on real windows (native.rs, desktop.rs, main.rs, and take_foreground of win32.rs) are in the coverage ledger: their test native_windows opens WebView2, takes Ctrl+Space and the keyboard, so it is ignored on the machine of the user. The user accepted the four ledger lines on 2026-12-25 and asked whether these tests could run on a GitHub runner instead, where nobody plays. Not known yet: whether windows-latest has WebView2, whether Windows grants the foreground there without a gesture of a user. What blocks today: the coverage gate is the same locally and on the CI, so a file covered only on the CI would differ from the local gate; the CI only runs on main and at a release, while the overlay stays on feature/overlay until 2.0 (an exception to that rule is the user's decision). Open points to ask at the start: where the trial runs (a temporary workflow on feature/overlay, or after the merge into main), and whether the local gate keeps the ledger lines when the CI covers the files.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A trial run on a windows-latest runner says whether native_windows passes there: WebView2 present or not, windows created, shortcut taken, foreground granted or refused
- [ ] #2 The result is written in doc/design/overlay-study.md, with what works and what does not
- [ ] #3 If the tests pass on the CI: they run there at each CI run, and the coverage gate accepts a file covered on the CI only without failing locally
- [ ] #4 If they pass: the ledger lines of the files covered on the CI are removed or marked, with the user's approval, and testing.md says where each file is covered
- [ ] #5 If they do not pass: the four ledger lines stay, and the reason is written next to them in testing.md
- [ ] #6 No test opens a window, takes a shortcut or the keyboard on the machine of the user
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
