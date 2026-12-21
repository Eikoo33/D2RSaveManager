---
id: TASK-14
title: Restore from a backup
status: Done
assignee: []
created_date: '2026-12-16T19:00:12Z'
updated_date: '2026-12-16T19:34:44Z'
labels:
  - backend
  - frontend
milestone: m-4
dependencies: []
type: feature
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Backups tab in two sub-tabs (Settings first, Restore), dated backups and their characters, read-only sheet, restore of a character with the current one set aside in `backup/YYYYMMDD/<Name>-HHMMSS`, `backup` folder hidden and excluded from the copies and git, routes `/api/backup/copies`; merged into `main` (96ef00b).

Working file of the feature (branch `feature/restore-backup`, started on 2026-12-16). Entry of the roadmap (Backlog board) ("Restore from a backup").
<!-- SECTION:DESCRIPTION:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
### Increments

| Wave | # | Content | State |
|---|---|---|---|
| 1 | B1 | d2r-core: `backup` not an archive folder, reserved name; golden error | done |
| 1 | B3 | d2r-app: `backup/copies.rs` (list, day validation, `BackupSnapshots`), `models/restore.rs` | done |
| 1 | B4 | port `copy_new_file` (FakeDisk, FsSaveStore) | done (merged 9276cae) |
| 1 | B9 | golden replay with a copies folder (`<BACKUP_DIR>`) | done |
| 1 | F1 | api.ts: types and functions | done |
| 1 | F2 | Backups tab: sub-tabs Restore / Settings (`BackupSettings.vue`) | done |
| 1 | F3 | `CharacterCard.vue` extracted from `CharactersView` | done |
| 2 | B2 | daily copy and git skip `<saves>/backup` (RG-COP-06) | done |
| 2 | B5 | restore use case `backup/restore.rs` | done |
| 2 | F4 | `CharacterDetail` read-only backup mode | done |
| 3 | B6 | inbound port, facade wiring | done |
| 3 | F5 | `BackupRestore.vue` | done |
| 4 | B7 | HTTP routes, openapi, goldens | done |
| 5 | B8 | end-to-end test on a copy | done |
| 6 | F6 | Settings sub-tab first and opened by default (user request) | done |
| 6 | F7 | restore outcome on two larger success-green lines (user request) | done |
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
### Decisions (user, 2026-12-16)

- **Where**: the **Backups** tab gets two sub-tabs: **Settings** (« Paramétrage »), which holds everything the tab shows today (settings, next copy, history of the copies, git), then **Restore** (« Restauration », new); Settings comes first and opens by default (user request, 2026-12-16, after F5).
- **Browsing** (Restore sub-tab): the list of the dated backup folders (`<copies folder>/AAAAMMJJ`, `EF-COP-01`); a click shows the characters of that backup; a click on a character opens its sheet **read-only** (the tabs of the character sheet: overview, character, mercenary, items…; no move, no buffer) with a **Restore** button.
- **Scope**: characters only (all the files of a character, `RG-ARC-01`); the shared stash (`.d2i`) is not restored.
- **Where the restored character goes, "in its place"**: if a character of that name exists in the saves (active, or in an archive folder), the backup version is copied into **the folder where it is** (active or that archive folder), after the current one is set aside; if none exists, (orchestrator choice, to confirm by use) into the folder it had in the backup (active, or its archive folder, created if missing).
- **The current one set aside, never overwritten**: its files are **moved** into `<saves folder>/backup/AAAAMMJJ/<Name>-HHMMSS/` (date and time of the restore, local); the user can roll back by hand. The `backup` folder of the saves folder is **never shown nor scanned** (neither a character location nor an archive folder), unless it holds `.d2s` files at its top level (a user archive folder, see below); (orchestrator choice) its name is reserved: refused as an archive folder name, case ignored.
- **Several characters of that name** (active and archived, or in two archive folders; user decision, 2026-12-16): the restore is **refused** ("impossible, on bloque"), with a message naming where they are.
- **`<saves>/backup` excluded from the daily copies and from git** (user decision, 2026-12-16): every dated folder is a full copy, the set-aside version would otherwise be copied again every day; the replaced version is already in the backup of the day and in the git history.
- **An existing archive folder named `backup`** (any case) with `.d2s` files at its top level (user decision, 2026-12-16): the restore is refused, with a message asking to rename it; until then it stays visible as an archive folder.
- **Copy from the backup**: the backup itself is never modified (`RG-COP-02`); the files are copied with safe writing (temporary file then rename) and the original dates kept; all or nothing: on an error, what was copied is removed and the current one moved back.
- **Game running**: the restore is refused while `D2R.exe` runs, without a way to force it (like the item move, `RG-DEP-10`).
- **Orchestrator proposals approved by the user (2026-12-16)**:
  - `backup` (any case) is hidden only when it holds no `.d2s` file at its top level: a user archive folder of that name stays visible (and blocks the restore, see above); creating a folder of that name stays refused;
  - an unreadable dated folder (or one of its archive folders) counts 0 characters instead of failing the whole list of the copies;
  - `xtask compare --writes` keeps a real backup run: after the error goldens that need an empty copies folder, a golden `backup-dir-restored` sets the folder back (`<BACKUP_DIR>` substituted in request bodies too);
  - the Settings sub-tab keeps what was typed and not saved while switching sub-tabs (`KeepAlive`).

### API (planned)

- `GET /api/backup/copies`: `BackupCopy[]` `{ day: "20261216", date: "2026-12-16", characterCount }`, newest first (folders of 8 digits forming a valid date); `[]` when the copies folder does not exist; 400 without a copies folder.
- `GET /api/backup/copies/{day}/characters`: `CharacterInfo[]` of that backup (`folder` / `archived` describe its place in the backup); 404 unknown or invalid day.
- `GET /api/backup/copies/{day}/character?folder=&name=`: the existing `CharacterDetail`, read-only decided by the front end.
- `POST /api/backup/copies/{day}/restore` `{ folder?, name }`: `RestoreResult { name, folder, replaced, setAside: "backup/20261216/Lydia-143012" | null, files }`; errors `GAME_RUNNING` (409, no force), `BAD_REQUEST` (no copies folder, folder name, reserved `backup`), `NOT_FOUND` (day, character, saves folder), `FILE_EXISTS` (stray file, set-aside folder exists), `IO_ERROR` (interrupted, everything put back). No new error code.
- Backups read by a separate one-slot cache (`BackupSnapshots`, its own parse cache), never the live `SaveLibrary`; `backup` (any case) is not an archive folder unless it holds `.d2s` files at its top level, reserved as a folder name; the daily copy skips `<saves>/backup`; new port method `SaveWriter::copy_new_file` (never overwrites, keeps the date, `.tmp` then rename).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Delivered: merged into main after release 1.4, to be published in 1.5, merge commit 96ef00b. Its decisions are in the implementation notes and its increments in the implementation plan, taken from its former working file (doc/functional/roadmap/archive/, removed when the roadmap moved to Backlog.md on 2026-12-16).
<!-- SECTION:FINAL_SUMMARY:END -->
