---
id: TASK-81
title: 'Installer: choose the data folder during the installation'
status: To Do
assignee: []
created_date: '2026-12-18T22:30:32Z'
updated_date: '2026-12-18T22:31:19Z'
labels:
  - installer
  - backend
  - docs
milestone: m-9
dependencies: []
type: feature
ordinal: 89000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User request (2026-12-18). The data folder (settings.json, histories, logs, move buffer, favourite lists, set-aside versions, lock) is fixed to %USERPROFILE%\.d2r-save-manager: the installer reads and writes it there (the function of the .iss that returns ExpandConstant('{%USERPROFILE}\.d2r-save-manager')), and it can only be moved by hand with D2R_SETTINGS_FILE or --d2r.settings-file. Wanted: a page of the installer lets the user choose the data folder, the current one proposed by default; the application installed (launch at logon, shortcuts, --quit of the installer and of the uninstaller) then uses the folder chosen. To decide with the user before the first increment (question dialog): how the application finds the folder chosen (an argument --d2r.settings-file in the logon entry and the shortcuts, a user environment variable D2R_SETTINGS_FILE, or a small pointer file next to the executable); what happens to an existing data folder when another folder is chosen at an update (moved, copied, left in place, or the choice refused); whether the choice is offered again at each update or only at the first installation; which folders are refused (inside the saves folder, inside the installation folder, a path that cannot be written). Pitfalls known: --quit finds the instance by its data folder, so every stop made by the installer and the uninstaller must name the folder chosen; the installer rewrites settings.json line by line (IsSetupKey); the uninstaller asks about the data folder; never run the setup on the user's machine without their consent. Events to log: the data folder in use at start-up.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The open questions of the description are answered by the user and recorded in the decisions table before the first increment
- [ ] #2 A page of the installer proposes the data folder, with the current folder (or %USERPROFILE%\.d2r-save-manager at a first installation) as its default, and refuses the folders decided as forbidden with a message
- [ ] #3 After the installation, the application launched at logon and by the shortcuts reads and writes its settings, histories and logs in the folder chosen
- [ ] #4 The installer and the uninstaller stop the running instance of the folder chosen (--quit with its settings file), and the uninstaller asks about that folder
- [ ] #5 A silent installation accepts the folder on its command line and keeps the default without it
- [ ] #6 windows-installer.md, configuration.md, storage.md, the user guide (installation, settings and data) and release.md if the build changes describe the choice; build.sh still builds the setup
- [ ] #7 The installer looks for an existing data folder (the one of the previous installation, or %USERPROFILE%\.d2r-save-manager) and proposes it as the default of the page
- [ ] #8 When a later installation chooses another folder than the existing one, the installer proposes to move the data and the settings to the new folder; accepted: every file of the old folder (settings.json, histories, logs, move buffer, favourite lists, set-aside versions) is in the new one and the application uses it; declined: the old folder is left untouched and the application starts in the new one
- [ ] #9 The move is made with the application stopped, loses no file, replaces nothing already present in the new folder without asking, and leaves the old folder as it was if it fails, with a message
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
- [ ] #6 The setup is tried only with the user's consent, on their machine or on a test account
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
| Date | Decision | By |
|---|---|---|
| 2026-12-18 | The installer checks what exists; when the folder chosen at a later installation differs from the existing one, it proposes to the user to move the data and the settings to the new folder | user |
<!-- SECTION:NOTES:END -->
