---
id: TASK-164
title: 'Settings window: say when the saves folder is imposed at start-up'
status: In Progress
assignee: []
created_date: '2026-12-23T15:58:23Z'
updated_date: '2026-12-23T16:11:12Z'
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
- [ ] #1 The answer of the settings tells whether the saves folder is imposed at start-up, in the contract (openapi.yaml), the golden files and data-model.md
- [ ] #2 With an imposed folder, the field of the saves folder is disabled, shows the folder in use and a hint explains that it is set at the start of the application
- [ ] #3 Without an imposed folder nothing changes in the window
- [ ] #4 The other settings can still be saved while the folder is imposed
- [ ] #5 configuration.md, api.md, functional-specification.md (EF-REG) and frontend.md describe the behaviour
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
Answers of the user at the launch (dialog, 2026-12-23):

| Date | Decision | By |
|---|---|---|
| 2026-12-23 | With an imposed folder, the field shows the folder in use (the imposed one), greyed, not editable | user |
| 2026-12-23 | Hint under the field, short: "This folder is set when the application starts. It cannot be changed here." / « Ce dossier est fixé au lancement de l application. Il ne peut pas être changé ici. » | user |
| 2026-12-23 | The other settings can still be saved; the folder saved in the file does not change | user |
<!-- SECTION:NOTES:END -->
