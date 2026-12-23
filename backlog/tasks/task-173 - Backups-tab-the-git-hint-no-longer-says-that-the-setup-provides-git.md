---
id: TASK-173
title: 'Backups tab: the git hint no longer says that the setup provides git'
status: In Progress
assignee: []
created_date: '2026-12-23T18:27:35Z'
updated_date: '2026-12-23T18:27:47Z'
labels:
  - frontend
milestone: m-11
dependencies: []
type: bug
ordinal: 181000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while rewriting the user guide (2026-12-23). The text backup.gitHint of locales/en.ts and fr.ts says that git is provided by the Windows setup. It is false: windows-installer.md and ENF-05 say the setup does not install git; the player installs Git for Windows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 backup.gitHint says in English and French that git must be installed by the player (Git for Windows), in short plain words
- [ ] #2 No other text of the interface nor of the backend says that the setup provides git (grep)
- [ ] #3 The documents that quote the hint are updated
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [ ] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [ ] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [ ] #4 groma scan and groma lint run after the merge and reported
- [ ] #5 Final Summary with the merge commit and the release it ships in
<!-- DOD:END -->
