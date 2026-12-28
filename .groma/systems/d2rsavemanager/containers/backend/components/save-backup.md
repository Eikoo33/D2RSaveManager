---
type: C4 Component
title: Save backup
status: stable
groma:
  id: save-backup
  parent: backend
  code:
    - scanner: rust
      file: backend/crates/d2r-app/src/backup.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/backup_scheduler.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/recorded_backups.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/backup_error_reports.rs
      symbol: to_error_report
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/backup_history.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/mode_files.rs
    - scanner: rust
      file: backend/crates/d2r-app/src/backup/older_copies.rs
  technology: Rust, crate d2r-app
description: Copies the saves into a dated backup folder on schedule or on demand
---

Copies new or changed files of the saves folder into one dated folder per game mode of the backup folder (temporary file then rename), at start-up, at game start and stop, every N minutes while the game runs, daily, or on demand. A character keeps a single copy in the backup of the day, then the oldest dated backups beyond the number kept are removed, and the git sync takes over when it is enabled. Each run is recorded in the backup history before its call returns; a deletion asked by the user is refused while a run is in progress.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [backend/crates/d2r-app/src/backup.rs](../../../../../../backend/crates/d2r-app/src/backup.rs) | [backend/crates/d2r-app/src/saves_write_lock.rs](../../../../../../backend/crates/d2r-app/src/saves_write_lock.rs) | Serialises the copy | Rust |
| [backend/crates/d2r-app/src/backup.rs](../../../../../../backend/crates/d2r-app/src/backup.rs) | [backend/crates/d2r-infra/src/fs_backup_target.rs](../../../../../../backend/crates/d2r-infra/src/fs_backup_target.rs) | Copies the saves | BackupTarget port |
| [backend/crates/d2r-app/src/backup.rs](../../../../../../backend/crates/d2r-app/src/backup.rs) | [backend/crates/d2r-app/src/backup/git_sync.rs](../../../../../../backend/crates/d2r-app/src/backup/git_sync.rs) | Commits after a backup | CommitSaves port |
| [backend/crates/d2r-app/src/backup/recorded_backups.rs](../../../../../../backend/crates/d2r-app/src/backup/recorded_backups.rs) | [backend/crates/d2r-app/src/history/backup_history.rs](../../../../../../backend/crates/d2r-app/src/history/backup_history.rs) | Records each backup | Rust |
| [backend/crates/d2r-app/src/backup/backup_scheduler.rs](../../../../../../backend/crates/d2r-app/src/backup/backup_scheduler.rs) | [backend/crates/d2r-app/src/backup/game_process.rs](../../../../../../backend/crates/d2r-app/src/backup/game_process.rs) | Detects game start and stop | Rust |
| [backend/crates/d2r-app/src/backup.rs](../../../../../../backend/crates/d2r-app/src/backup.rs) | [backend/crates/d2r-app/src/backup/collection_copies.rs](../../../../../../backend/crates/d2r-app/src/backup/collection_copies.rs) | Copies the collection with each backup | Rust |
| [backend/crates/d2r-app/src/backup/recorded_backups.rs](../../../../../../backend/crates/d2r-app/src/backup/recorded_backups.rs) | [backend/crates/d2r-app/src/backup/backup_history.rs](../../../../../../backend/crates/d2r-app/src/backup/backup_history.rs) | Records each backup | Rust |
| [backend/crates/d2r-app/src/backup/backup_scheduler.rs](../../../../../../backend/crates/d2r-app/src/backup/backup_scheduler.rs) | [backend/crates/d2r-app/src/game_process.rs](../../../../../../backend/crates/d2r-app/src/game_process.rs) | Detects game start and stop | Rust |
| [backend/crates/d2r-app/src/backup/backup_history.rs](../../../../../../backend/crates/d2r-app/src/backup/backup_history.rs) | [backend/crates/d2r-app/src/history/history_store.rs](../../../../../../backend/crates/d2r-app/src/history/history_store.rs) | Records each backup | Rust |
