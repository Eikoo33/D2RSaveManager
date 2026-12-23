---
type: C4 Component
title: Backups view
status: stable
groma:
  id: backups-view
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/BackupView.vue
    - scanner: vue
      file: frontend/src/components/BackupRestore.vue
    - scanner: vue
      file: frontend/src/components/BackupSettings.vue
    - scanner: vue
      file: frontend/src/components/BackupHistory.vue
    - scanner: typescript
      file: frontend/src/backups.ts
    - scanner: vue
      file: frontend/src/backups.ts
    - scanner: vue
      file: frontend/src/components/BackupSheet.vue
    - scanner: vue
      file: frontend/src/components/BackupState.vue
  technology: Vue
description: Backup settings and history, and the restore of a character from a backup
---

The Backups tab, in two sub-tabs. Settings (shown first): folder, schedule and git options, the last run and the repository, the manual backup button and the history of runs. Restore: the dated backups, the characters of one of them, the read-only sheet of a character and its Restore button.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/BackupView.vue](../../../../../../frontend/src/components/BackupView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Configures and runs backups | TypeScript |
| [frontend/src/components/BackupView.vue](../../../../../../frontend/src/components/BackupView.vue) | [frontend/src/components/HistoryPager.vue](../../../../../../frontend/src/components/HistoryPager.vue) | Pages the history | Vue |
