---
id: TASK-50
title: One copy of a character at a time
status: Done
assignee:
  - '@claude'
created_date: '2026-12-16T23:05:58Z'
updated_date: '2026-12-17T09:22:22Z'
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
- [x] #1 A restore puts the character back in the folder where the character is present now, and never creates a second copy in another folder
- [x] #2 No operation of the application (restore, archive, move between folders) leaves two copies of a character with the same name in two folders
- [x] #3 An operation that would create a second copy is refused with a message naming the folder where the character is
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Runners green on the merged result: cargo xtask verify (100% lines and branches, gates), npm run test:coverage and npm run build
- [x] #2 Documentation of the category up to date (doc/, llm.md, CLAUDE.md), the documents modified listed in the report
- [x] #3 User guide, its screenshots and its PDF updated when the change is visible to the user
- [x] #4 groma scan and groma lint run after the merge and reported
- [x] #5 Final Summary with the merge commit and the release it ships in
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
| 1 | R1 | rust-developer | `CharacterInfo.homonymFolders`: the other folders (`""` for the active characters, first, then the archive folders in the order of the scan) holding a save of the same name, regardless of case; `scan/homonyms.rs` `mark_homonyms`, called by `SaveLibrary::refresh_locked` after `scan_saves`; `[]` for the characters of a backup; 32 golden files (Lydia, active and in `Archive`, of the golden saves: `["Archive"]` / `[""]`), `openapi.yaml` | b784bcb / 54779ef | GATES OK, 2316 tests | done |
| 1 | R2 | rust-developer | `ArchiveError::AlreadyInFolder { name, folder }` replaces `ActiveHomonym`, `FileExists` carries the folder; `check_target` lists the target folder and compares regardless of case; texts `error.archive.alreadyInFolder`, `alreadyActive`, `fileExists`, `fileExistsActive`; code unchanged (`FILE_EXISTS`, 409); test of every move between three folders, twice: the number of saves of a name never changes | d150d8b / fb1838a | GATES OK, 2315 tests | done |
| 1 | F1 | frontend-developer | `api.ts` `homonymFolders`; `HomonymBadge` (orange ⧉ "{n} copies", tooltip "Also in: {folders}", keys `badge.homonymCopies`, `badge.homonymFolders`) on `CharacterCard` (after the partial badge) and in the header of `CharacterDetail` | 3688e1e / d7f7dc6 | 1284 tests, 100%, build OK | done |
| 2 | D1 | orchestrator | documentation: functional-specification (RG-ARC-02 messages, RG-ARC-06, EF-PERS-01), data-model, api, architecture, frontend, ui-design; testing after V1 | — | — | done |
| 2 | D2 | orchestrator | user guide (badge, refusal of a move, troubleshooting entry), PDF regenerated; screenshots unchanged (no homonym in the saves of the screenshots) | — | — | done |
| 2 | V1 | runners | final check of the branch | — | GATES OK, 2320 Rust tests, openapi.yaml copies identical; 1284 front tests, 100%, build OK | done |
| 3 | M1 | orchestrator | merge into `main` (user: "oui, fusionner et pousser", 2026-12-17), push, branch deleted | — / 6df09fb | merged tree identical to the verified branch; groma scan: 2 components created (homonyms, homonymbadge), lint: the same 27 findings | done |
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
| 2026-12-17 | A save of the name in an archive target folder is refused with the message naming the folder (before: the file name), checked before another file of the character | developer, in the frame of the user decision |
| 2026-12-17 | The golden file `error-move-file-exists` keeps its name and now shows the case "already in the active characters" | developer, accepted by the orchestrator |

### Checks

| Check | Result |
|---|---|
| `groma scan` / `groma lint` after the merge of R2 | `.groma/` unchanged; 27 possible duplicates, the same as before the branch |
| Restore, case-insensitive | already proven by `the_backup_takes_the_place_of_the_current_character_wherever_it_is` and `a_character_in_several_folders_of_the_saves_is_not_restored` |
| Restore, stray file of another case in the target folder | not detected by the fake disk (`exists` is case-sensitive there); Windows detects it, and no save copy is added |
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
No operation of the application adds a second copy of a character: a move between folders is refused when the target folder holds the name, regardless of case, with a message naming that folder (RG-ARC-02); a restore goes where the character is and refuses several copies (RG-RST-02, RG-RST-03); a test walks every move between three folders. Copies made outside the application are signalled: `CharacterInfo.homonymFolders` and an orange "⧉ n copies" badge on the card and the sheet, tooltip naming the other folders (RG-ARC-06). Merged into `main` by 6df09fb, runners green (2320 Rust tests, 1284 front tests, 100%); ships in release 1.5. Not covered: a character copied then renamed (left to the ⧉ mark of TASK-49); the fake disk of the restore tests does not see a stray file of another case.
<!-- SECTION:FINAL_SUMMARY:END -->
