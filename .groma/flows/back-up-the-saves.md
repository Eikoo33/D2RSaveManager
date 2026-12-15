---
type: Groma Flow
title: Back up the saves
groma:
  id: back-up-the-saves
---

A timer (or the Backups tab, or the icon menu) starts a backup: the new or changed saves are copied into a dated folder, then, with the git option, committed and pushed; the run is recorded in the backup history.

## Steps

| From | To | Action |
| --- | --- | --- |
| [Job timers](../systems/d2rsavemanager/containers/backend/components/job-timers.md "job-timers") | [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | Runs the backup job |
| [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | [Save backup](../systems/d2rsavemanager/containers/backend/components/save-backup.md "save-backup") | Backs up the saves |
| [Save backup](../systems/d2rsavemanager/containers/backend/components/save-backup.md "save-backup") | [Saves write lock](../systems/d2rsavemanager/containers/backend/components/saves-write-lock.md "saves-write-lock") | Holds the lock while copying |
| [Save backup](../systems/d2rsavemanager/containers/backend/components/save-backup.md "save-backup") | [File system adapters](../systems/d2rsavemanager/containers/backend/components/file-system-adapters.md "file-system-adapters") | Copies into <backupDir>/YYYYMMDD |
| [Save backup](../systems/d2rsavemanager/containers/backend/components/save-backup.md "save-backup") | [Git sync](../systems/d2rsavemanager/containers/backend/components/git-sync.md "git-sync") | Commits the saves |
| [Git sync](../systems/d2rsavemanager/containers/backend/components/git-sync.md "git-sync") | [Git process](../systems/d2rsavemanager/containers/backend/components/git-process.md "git-process") | Runs git add, commit, push |
| [Git process](../systems/d2rsavemanager/containers/backend/components/git-process.md "git-process") | [Git](../externals/git.md "git") | Executes git |
| [Git](../externals/git.md "git") | [Saves git remote](../externals/saves-git-remote.md "saves-git-remote") | Pushes the commit |
| [Save backup](../systems/d2rsavemanager/containers/backend/components/save-backup.md "save-backup") | [Histories](../systems/d2rsavemanager/containers/backend/components/histories.md "histories") | Records the run |
