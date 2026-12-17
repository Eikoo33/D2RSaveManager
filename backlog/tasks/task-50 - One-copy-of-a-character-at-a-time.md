---
id: TASK-50
title: One copy of a character at a time
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-16T23:05:58Z'
updated_date: '2026-12-17T08:56:28Z'
labels:
  - backend
  - frontend
milestone: m-4
dependencies: []
references:
  - archiving
  - backup-restore
  - save-scan
  - api-models
  - characters-view
type: feature
ordinal: 58000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
User decision (2026-12-17, while doing TASK-49): there can only be one copy of a character at a time among the saves (the active folder and the archive folders). Two copies of one character would mark every item as a duplicated identifier (TASK-49). The restore from a backup (TASK-14, EF-RST-02) and any other operation must never create a copy of a character in a folder other than the one where the character is present.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A restore puts the character back in the folder where the character is present now, and never creates a second copy in another folder
- [ ] #2 No operation of the application (restore, archive, move between folders) leaves two copies of a character with the same name in two folders
- [ ] #3 An operation that would create a second copy is refused with a message naming the folder where the character is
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
### Findings (2026-12-17)

| Operation | Today | Can it create a second copy? |
|---|---|---|
| Archive move (`archive.rs`) | moves the files; refused when the target folder holds a file of the character (`fileExists`) or, toward the active characters, when an active save has the name regardless of case (`activeHomonym`) | no: a move never adds a copy |
| Restore (`backup/restore.rs`) | into the folder where the character is (RG-RST-02); refused when the name is in several folders (RG-RST-03); the current character set aside in `backup/`, never scanned | no |
| Copies made outside the application | not detected | yes: what TASK-50 signals |

### Increments

| Wave | # | Agent | Content | Commits (work / merge) | Runner | State |
|---|---|---|---|---|---|---|
| 1 | R1 | rust-developer | `CharacterInfo.homonymFolders`: the other folders (`""` for the active characters) holding a save of the same name, regardless of case, computed over every character of the scan; `[]` for the characters of a backup; golden files, `openapi.yaml` | — | — | to do |
| 1 | R2 | rust-developer | archive messages naming the folder: a save of the name in the target folder → "{name} is already in {folder}: move cancelled."; an active homonym → the same with the active characters; a stray file keeps `fileExists`, naming the folder; tests proving that no move nor restore adds a copy | — | — | to do |
| 1 | F1 | frontend-developer | `api.ts` `homonymFolders`; orange badge "⧉ {n} copies" on `CharacterCard` (colour `--duplicate`), tooltip naming the other folders; same badge in the header of the sheet; i18n en / fr | — | — | to do |
| 2 | D1 | orchestrator | documentation: functional-specification (RG-ARC, EF of the characters view), business-rules if needed, data-model, api, openapi.yaml, frontend, ui-design, testing | — | — | to do |
| 2 | D2 | orchestrator | user guide (badge, messages), screenshots if a screen changes, PDF | — | — | to do |
| 2 | V1 | runners | final check of the branch | — | — | to do |
| 3 | M1 | orchestrator | merge into `main` when the user says the task is finished | — | — | to do |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions taken

| Date | Decision | By |
|---|---|---|
| 2026-12-17 | Two copies of one character must not exist (one name, two folders) | user |
| 2026-12-17 | Scope: the current guarantee proven by tests, and the characters present in two folders signalled in the interface | user |
| 2026-12-17 | Detection by name only (regardless of case); a character copied then renamed (Eikard / Eikrop) is left to the ⧉ mark of TASK-49 | user |
| 2026-12-17 | The refusal messages of the archive name the folder where the character is | user |
| 2026-12-17 | Signal: an orange badge "⧉ n copies" on the card of each copy, tooltip naming the other folders | user |
| 2026-12-17 | The other folders are computed by the backend (`CharacterInfo.homonymFolders`), the front end only shows them | orchestrator |
<!-- SECTION:NOTES:END -->
