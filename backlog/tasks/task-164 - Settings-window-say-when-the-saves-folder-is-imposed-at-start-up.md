---
id: TASK-164
title: 'Settings window: say when the saves folder is imposed at start-up'
status: Done
assignee: []
created_date: '2026-12-23T15:58:23Z'
updated_date: '2026-12-23T17:09:18Z'
labels:
  - backend
  - frontend
milestone: m-11
dependencies: []
type: enhancement
ordinal: 172000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found during TASK-130 (settings window): when the saves folder is given at the start of the application (property d2r.saves-dir or variable D2R_SAVES_DIR), it wins over the saved folder (configuration.md). The window still shows an editable field: a change is saved and then has no effect, and nothing says why. The backend does not tell the front end that the folder is imposed. Wanted (user decision, dialog of 2026-12-23): the backend says that the folder is imposed, and the window greys the field and explains it. Open points to ask at the start of the task: the wording of the explanation in English and French; whether the field shows the imposed folder or the saved one; whether a save of the other settings is still allowed (expected: yes).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The answer of the settings tells whether the saves folder is imposed at start-up, in the contract (openapi.yaml), the golden files and data-model.md
- [x] #2 With an imposed folder, the field of the saves folder is disabled, shows the folder in use and a hint explains that it is set at the start of the application
- [x] #3 Without an imposed folder nothing changes in the window
- [x] #4 The other settings can still be saved while the folder is imposed
- [x] #5 configuration.md, api.md, functional-specification.md (EF-REG) and frontend.md describe the behaviour
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | rust-developer | Field `savesDirImposed` in the answer of GET and PUT `/api/settings`, from `VersionedSettings.saves_dir_imposed`, never written to `settings.json`; the two `openapi.yaml`; golden `settings.json` en / fr; log `Saves folder: <dir> (given at the start)`; documents | 2fc4b2d9 | with increment 2 | Done |
| 1 | 2 | rust-developer | While a folder is given at the start: a sent `savesDir` is ignored, a save keeps the folder of the file, and writes the folder given at the start when the file has none or cannot be read; INFO log `Change of the saves folder ignored: it was given at the start`; 8 tests; documents | c5a902da | PASS on c5a902da: `GATES OK`, 3385 passed, 0 failed, 2 ignored, the two openapi.yaml identical, ledgers empty | Done |
| 2 | 3 | frontend-developer | `api.ts` type, field of the saves folder disabled in `SettingsDialog.vue` with its hint (`settings.savesDirImposed`), never counted as a change, never sent; documents | 33b26a87, 4c8a9488, f2a1bb3c / merges of main 92366305, 39aa94c9 | PASS on 92366305 (3901 tests in 160 files) and on 39aa94c9: 3935 tests in 161 files, 100% lines (4797) and branches (3675), ledger empty, build OK | Done |
| 3 | review | doc-reviewer (two) | Wording of configuration.md, api.md, data-model.md, business-rules.md, rules-implementation.md, architecture.md, functional-specification.md, frontend.md, ui-design.md; seven facts sent back to the developer | d4f28ab1 / merge 5d5a5a01 | documents only | Done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Answers of the user at the launch (dialog, 2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | With an imposed folder, the field shows the folder in use (the imposed one), greyed, not editable | user |
| 2026-12-23 | Hint under the field, short: "This folder is set when the application starts. It cannot be changed here." / « Ce dossier est fixé au lancement de l application. Il ne peut pas être changé ici. » | user |
| 2026-12-23 | The other settings can still be saved; the folder saved in the file does not change | user |

Decisions and checks at the end of the task (2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | Correction approved: while a folder is given at the start, the backend no longer overwrites the folder saved in the file | user |
| 2026-12-23 | When the file holds no folder or cannot be read, a save writes the folder given at the start | user |
| 2026-12-23 | The import of a zip is unchanged: it takes the folder of the zip | user |
| 2026-12-23 | The hint replaces the example of a path under the field, linked to the field by `aria-describedby` | developer, shown to the user |
| 2026-12-23 | The greyed field is not faded like the other disabled controls, so that the path stays readable (contrast 7.39) | developer, shown to the user |
| 2026-12-23 | With a folder given at the start, the save does not send `savesDir` | developer, shown to the user |
| 2026-12-23 | The interface text "Only the fields you had not changed were replaced." is left as it is, although a typed folder is replaced when a folder is given at the start | orchestrator, shown to the user |

| Check | Result |
|---|---|
| Rust runner | PASS on c5a902da: `GATES OK`, 3385 passed, 2 ignored; `backend/` identical between c5a902da and the merged head (empty `git diff`) |
| Front runner | PASS on 39aa94c9, head of the branch merged: 3935 tests in 161 files, 100% lines and branches, ledger empty, build OK |
| Facts found by the reviewers | seven: six right and fixed (the folder shown is the one in use, the launch argument beside the variable, the opacity of the disabled controls, the folder written when the file has none, the folder of the zip, the three fields of `versioned`), one without a change (wording of openapi.yaml) |
| doc_links | 0 problems; the two openapi.yaml identical |
| groma | scan and lint after the merge, result in the report of the orchestrator |

Not proved: no check on screen nor with a real server started with the folder given. A page left open during a restart of the backend keeps its state until the settings version differs. A path longer than the field is probably cut. When the given folder is not found, the Change button of the banner leads to the greyed field and its hint. The user guide does not describe the greyed field yet (TASK-147).

Documents modified: configuration.md, api.md, data-model.md, openapi.yaml (two copies), business-rules.md, rules-implementation.md, architecture.md, functional-specification.md (EF-REG-05, RG-REG-01), frontend.md (diagram), ui-design.md, testing.md, settings-window-mockup/README.md. Definition of Done item 3: the user guide is updated by TASK-147.

Follow-up after the merge (2026-12-23): groma lint reported one new finding, `non_blank` of settings.rs beside `not_blank` and `named`. Decision of the user (dialog): one single function. Done by `not_blank` of `d2r_core::text`, commit 8d472816, merged in main; Rust runner PASS (`GATES OK`, 3387 passed, 2 ignored); groma lint 27 findings, 27 accepted, 0 new, 0 stale.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
When the saves folder is given at the start of the application, the settings answer says so (savesDirImposed). The Settings window shows the folder in use, greyed, with a hint, and the other settings are still saved. The backend no longer overwrites the folder saved in the file. Merge commit 5d5a5a01 on main. Ships in release 1.8.
<!-- SECTION:FINAL_SUMMARY:END -->
