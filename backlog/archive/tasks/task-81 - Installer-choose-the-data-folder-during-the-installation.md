---
id: TASK-81
title: 'Installer: choose the data folder during the installation'
status: Done
assignee: []
created_date: '2026-12-18T22:30:32Z'
updated_date: '2026-12-19T08:17:39Z'
labels:
  - installer
  - backend
  - docs
milestone: m-9
dependencies: []
modified_files:
  - CLAUDE.md
  - backend/crates/d2r-server/src/config.rs
  - backend/crates/d2r-server/src/startup.rs
  - doc/development/development.md
  - doc/development/release.md
  - doc/functional/functional-specification.md
  - doc/functional/user-guide.md
  - doc/index.md
  - doc/installation/windows-installer.md
  - doc/procedures/installer-manual-test.md
  - doc/technical/configuration.md
  - doc/technical/storage.md
  - installer/windows/D2RSaveManager.iss
  - llm.md
  - frontend/public/user-guide.pdf
type: feature
ordinal: 89000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request (2026-12-18). The data folder (settings.json, histories, logs, move buffer, favourite lists, set-aside versions, lock) is fixed to %USERPROFILE%\.d2r-save-manager: the installer reads and writes it there (the function of the .iss that returns ExpandConstant('{%USERPROFILE}\.d2r-save-manager')), and it can only be moved by hand with D2R_SETTINGS_FILE or --d2r.settings-file. Wanted: a page of the installer lets the user choose the data folder, the current one proposed by default; the application installed (launch at logon, shortcuts, --quit of the installer and of the uninstaller) then uses the folder chosen. To decide with the user before the first increment (question dialog): how the application finds the folder chosen (an argument --d2r.settings-file in the logon entry and the shortcuts, a user environment variable D2R_SETTINGS_FILE, or a small pointer file next to the executable); what happens to an existing data folder when another folder is chosen at an update (moved, copied, left in place, or the choice refused); whether the choice is offered again at each update or only at the first installation; which folders are refused (inside the saves folder, inside the installation folder, a path that cannot be written). Pitfalls known: --quit finds the instance by its data folder, so every stop made by the installer and the uninstaller must name the folder chosen; the installer rewrites settings.json line by line (IsSetupKey); the uninstaller asks about the data folder; never run the setup on the user's machine without their consent. Events to log: the data folder in use at start-up.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The open questions of the description are answered by the user and recorded in the decisions table before the first increment
- [ ] #2 A page of the installer proposes the data folder, with the current folder (or %USERPROFILE%\.d2r-save-manager at a first installation) as its default, and refuses the folders decided as forbidden with a message
- [ ] #3 After the installation, the application launched at logon and by the shortcuts reads and writes its settings, histories and logs in the folder chosen
- [ ] #4 The installer and the uninstaller stop the running instance of the folder chosen (--quit with its settings file), and the uninstaller asks about that folder
- [ ] #5 A silent installation accepts the folder on its command line and keeps the default without it
- [x] #6 windows-installer.md, configuration.md, storage.md, the user guide (installation, settings and data) and release.md if the build changes describe the choice; build.sh still builds the setup
- [ ] #7 The installer looks for an existing data folder (the one of the previous installation, or %USERPROFILE%\.d2r-save-manager) and proposes it as the default of the page
- [ ] #8 When a later installation chooses another folder than the existing one, the installer proposes to move the data and the settings to the new folder; accepted: every file of the old folder (settings.json, histories, logs, move buffer, favourite lists, set-aside versions) is in the new one and the application uses it; declined: the old folder is left untouched and the application starts in the new one
- [ ] #9 The move is made with the application stopped, loses no file, replaces nothing already present in the new folder without asking, and leaves the old folder as it was if it fails, with a message
- [ ] #10 The folder chosen is given to the application by the user environment variable D2R_SETTINGS_FILE, set by the installer and removed by the uninstaller; the application started right after the installation already uses it
- [ ] #11 The page of the data folder is shown at every installation, updates included, filled with the current folder
- [ ] #12 The installer refuses, with a message: a folder inside the saves folder of the game, a folder inside the installation folder, a relative path or a path that cannot be written, and an existing folder that holds files but no settings.json
- [ ] #13 When the move is accepted: settings.json is merged (the keys of the old folder are kept with their values, and only the keys that the old one lacks are added from the new one), and every other file of the old folder is copied to the new folder
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
- [x] #6 The setup is tried only with the user's consent, on their machine or on a test account
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
| Wave | # | Agent | Content | Commits work / merge | Runner result | State |
|---|---|---|---|---|---|---|
| 1 | 1 | general-purpose | Page of the data folder in the .iss (default, refusals, move with merge of settings.json and conflicts asked once, old folder deleted after the copy), variable D2R_SETTINGS_FILE, --quit and launch with the folder chosen, /DATADIR, windows-installer.md, configuration.md, storage.md | 47936fc2 / 1d344f56 | compiled with ISCC without a warning, never run | Done |
| 1 | 2 | rust-developer | Line Data folder logged at start-up (category server), configuration.md | 096c79ab | GATES OK, 2667 passed, 1 ignored | Done |
| 2 | 3 | general-purpose | Variable kept when the data are kept, root of a drive refused, no move in a silent installation | e3fb49d2 | compiled with ISCC without a warning, never run | Done |
| 2 | 4 | general-purpose | user-guide.md, functional-specification.md (EF-INS-01 to 04, RG-INS-01 to 03, ENF-05), header comment of config.rs | 5d26c08f | | Done |
| 3 | 5 | general-purpose and orchestrator | Procedure doc/procedures/installer-manual-test.md (29 cases) indexed in llm.md and doc/index.md, CLAUDE.md, user guide PDF | 9316c855 | | Done |
| 3 | 6 | orchestrator | main merged into the branch (293f3a52): GATES OK 2666 passed 2 ignored; merge into main 74b19754; groma 28 findings 28 accepted | 74b19754 | green | Done |
| 4 | 7 | user | Setup built with build.sh and tried on a test Windows account with installer-manual-test.md, before release 1.6 | | | To do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The installer checks what exists; when the folder chosen at a later installation differs from the existing one, it proposes to the user to move the data and the settings to the new folder | user |

| 2026-12-18 | The application finds the folder chosen through the user environment variable D2R_SETTINGS_FILE (rather than a file next to the executable or an argument of the launches) | user |
| 2026-12-18 | The page is shown at every installation, updates included | user |
| 2026-12-18 | Refused: inside the saves of the game, inside the installation folder, relative or not writable, existing folder with files but no settings.json | user |
| 2026-12-18 | Move accepted: settings.json merged (old keys kept, only the new ones added), every other data copied to the new folder | user |
| 2026-12-18 | Read by the orchestrator, to confirm at the start of the task: the files are copied, so the old folder stays in place; a file of the same name already in the new folder (history, favourite list) needs a rule | orchestrator |
| 2026-12-18 | Pitfall of the environment variable: a process already running (Explorer, hence the shortcuts) only sees it after a new session; the launch made by the installer must pass the folder itself | orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-19 | Move accepted: the old data folder is deleted once the copy succeeded (a real move), replacing the reading of 2026-12-18 that left it in place | user |
| 2026-12-19 | A file of the same name already in the new folder (settings.json apart, which is merged): the installer lists the conflicts and asks once for all, replace by the files of the old folder or keep those of the new one | user |

| Date | Decision | By |
|---|---|---|
| 2026-12-19 | Uninstallation: the variable D2R_SETTINGS_FILE is kept when the user keeps the data, removed only when the data folder is deleted (replaces: removed in every case) | user |
| 2026-12-19 | Silent installation with /DATADIR different from the folder in use: never a move, no parameter for it | user |
| 2026-12-19 | The root of a drive is refused as a data folder | user |
| 2026-12-19 | The variable is always set, even for the default folder; the logon entry and the shortcut carry no argument, only the final launch and the --quit of the setup pass the settings file; a failed move lets the installation go on with the old folder | developer, accepted by the orchestrator |
| 2026-12-19 | Category of the line Data folder at start-up: server, the data folder being known by the assembly only | developer, accepted by the orchestrator |

| Date | Decision | By |
|---|---|---|
| 2026-12-19 | The branch is merged into main without the setup having been run; the manual test is done later, before release 1.6, and the task stays open until then | user |

State on 2026-12-19: the script of the setup compiles with ISCC but was never executed; build.sh was not run on the merged result; none of the behaviours of the acceptance criteria 2 to 13 is proven. They are checked with doc/procedures/installer-manual-test.md.

| Date | Decision | By |
|---|---|---|
| 2026-12-19 | The setup 1.6.0-beta, built with build.sh from main, was tried by the user, who found it functional; the trial covered part of installer-manual-test.md and the task is closed on that basis | user |

State at the closing (2026-12-19): build.sh builds the setup on the merged result (installer/dist/D2RSaveManager-setup-1.6.0-beta.exe). The acceptance criteria 2 to 5 and 7 to 13 are left unchecked: the cases tried by the user were not listed, so none of them is recorded as proven one by one. The remaining cases of doc/procedures/installer-manual-test.md can still be run before the release.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Windows installer has a page that chooses the data folder (the folder in use or the default proposed, forbidden folders refused, /DATADIR for a silent installation), offers to move the data when the folder changes (settings.json merged, conflicts asked once, old folder deleted after the copy), gives the folder to the application through the user variable D2R_SETTINGS_FILE, kept by the uninstaller with the data, and passes it to every --quit and to the final launch. The server logs its data folder at start-up. Requirements EF-INS-01 to 04 and RG-INS-01 to 03; manual test procedure doc/procedures/installer-manual-test.md. Runners green on the merged branch (GATES OK, 2666 passed, 2 ignored); setup built and tried by the user, partially, and found functional. Merge commit 74b19754, ships in release 1.6.
<!-- SECTION:FINAL_SUMMARY:END -->
