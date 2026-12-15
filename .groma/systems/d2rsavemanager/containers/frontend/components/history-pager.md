---
type: C4 Component
title: History pager
status: stable
groma:
  id: history-pager
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/HistoryPager.vue
  technology: Vue
description: Paging of the backup and scan histories
---

Pages a history list; shared by the Backups and Scans tabs.

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/HistoryPager.vue](../../../../../../frontend/src/components/HistoryPager.vue) | [frontend/src/components/BackupView.vue](../../../../../../frontend/src/components/BackupView.vue) | Invokes supplied callbacks: update:page, update:size | vue |
| [frontend/src/components/HistoryPager.vue](../../../../../../frontend/src/components/HistoryPager.vue) | [frontend/src/components/ScansView.vue](../../../../../../frontend/src/components/ScansView.vue) | Invokes supplied callbacks: update:page, update:size | vue |
