# Restore from a backup

Working file of the feature (branch `feature/restore-backup`, started on 2026-12-16). Entry of the [roadmap](../roadmap.md) ("Restore from a backup").

## Decisions (user, 2026-12-16)

- **Where**: the **Backups** tab gets two sub-tabs: **Restore** (« Restauration », new) and **Settings** (« Paramétrage »), which holds everything the tab shows today (settings, next copy, history of the copies, git).
- **Browsing** (Restore sub-tab): the list of the dated backup folders (`<copies folder>/AAAAMMJJ`, `EF-COP-01`); a click shows the characters of that backup; a click on a character opens its sheet **read-only** (the tabs of the character sheet: overview, character, mercenary, items…; no move, no buffer) with a **Restore** button.
- **Scope**: characters only (all the files of a character, `RG-ARC-01`); the shared stash (`.d2i`) is not restored.
- **Where the restored character goes, "in its place"**: if a character of that name exists in the saves (active, or in an archive folder), the backup version is copied into **the folder where it is** (active or that archive folder), after the current one is set aside; if none exists, (orchestrator choice, to confirm by use) into the folder it had in the backup (active, or its archive folder, created if missing).
- **The current one set aside, never overwritten**: its files are **moved** into `<saves folder>/backup/AAAAMMJJ/<Name>-HHMMSS/` (date and time of the restore, local); the user can roll back by hand. The `backup` folder of the saves folder is **never shown nor scanned** (neither a character location nor an archive folder); (orchestrator choice) its name is reserved: refused as an archive folder name, case ignored.
- **Copy from the backup**: the backup itself is never modified (`RG-COP-02`); the files are copied with safe writing (temporary file then rename) and the original dates kept; all or nothing: on an error, what was copied is removed and the current one moved back.
- **Game running**: the restore is refused while `D2R.exe` runs, without a way to force it (like the item move, `RG-DEP-10`).

## Increments

To be planned.
