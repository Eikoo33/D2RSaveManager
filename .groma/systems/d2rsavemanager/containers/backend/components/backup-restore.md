---
type: C4 Component
title: Restore from a backup
status: stable
groma:
  id: backup-restore
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/restore.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/copies.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/restore_error.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/restore_dto.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/restore_error_reports.rs
      symbol: to_error_report
  technology: Rust
description: Lists the dated backups and restores a character from one of them
---

Lists the dated folders of the copies folder (YYYYMMDD) with their characters and reads a character of a backup read-only. Restoring puts its files back where they were in the backup; the current character of that name is moved, never deleted, into backup/YYYYMMDD/<Name>-HHMMSS of the saves folder. Refused while the game runs, for a name held by several characters or an archive folder named backup; every check comes before the first write and a failed write puts everything back.
