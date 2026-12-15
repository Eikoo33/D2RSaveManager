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
  technology: Vue
description: Backup settings, manual backup and its history
---

The Backups tab: folder, schedule and git options, the last run and the repository, the manual backup button and the history of runs.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/BackupView.vue](../../../../../../frontend/src/components/BackupView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Configures and runs backups | TypeScript |
| [frontend/src/components/BackupView.vue](../../../../../../frontend/src/components/BackupView.vue) | [frontend/src/components/HistoryPager.vue](../../../../../../frontend/src/components/HistoryPager.vue) | Pages the history | Vue |
