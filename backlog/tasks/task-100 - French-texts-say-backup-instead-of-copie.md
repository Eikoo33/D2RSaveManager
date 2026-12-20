---
id: TASK-100
title: French texts say backup instead of copie
status: In Progress
assignee: []
created_date: '2026-12-20T21:17:35Z'
updated_date: '2026-12-20T21:31:45Z'
labels:
  - frontend
  - backend
  - docs
milestone: m-10
dependencies: []
type: enhancement
ordinal: 108000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The French texts of the application call a backup of the saves "copie" ("copie des sauvegardes", "copie du 12/12"). The English texts and the documentation say "backup". The French texts must say "backup" too. About 80 French texts are concerned: frontend/src/locales/fr.ts and backend/crates/d2r-core/translations/fr.json.

Decisions of the user (2026-12-20):
- the French word for a backup of the saves is "backup";
- the copy of the collection kept in a backup takes the same word in French ("Restaurer un backup de la collection"), even if English keeps "copy of the collection";
- release 1.7.

The word "copie" stays where it does not name a backup (a character copied in two folders, the "⧉ copies" badge, a copy of a file).

Open questions, to ask when the task is launched:
- the gender and the plural in French ("un backup", "des backups");
- whether the setting label "Dated copies kept per game mode" changes in English too;
- whether the French messages quoted as data in doc/ and in the golden files follow.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No French text of the interface or of the backend calls a backup of the saves "copie"
- [ ] #2 The French texts on the collection kept in a backup say "backup"
- [ ] #3 "copie" stays where it names something else than a backup, each case listed in the task notes
- [ ] #4 The French messages quoted in doc/ and the golden files match the new texts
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
| 2026-12-20 | French: "un backup", "des backups" (masculine, plural in s) | user |
| 2026-12-20 | English follows: the texts that say "copy" for a backup of the saves say "backup" ("Dated backups kept per game mode"); the guide and its screenshot follow | user |
| 2026-12-20 | English follows for the collection too: "backup of the collection" instead of "copy of the collection"; the documentation and the guide follow | user |
| 2026-12-20 | The messages quoted in doc/ are corrected and the golden files regenerated, their diff reviewed line by line | user |

| 2026-12-20 | The French verbs follow: "Faire un backup maintenant", "Faire un backup des sauvegardes automatiquement" | user |
| 2026-12-20 | The trigger of a backup is masculine in the interface ("Quotidien", "Manuel"); the default git message of the backend keeps "Sauvegarde D2R du … (Manuelle)" | user |
<!-- SECTION:NOTES:END -->
