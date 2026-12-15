---
type: C4 Component
title: Scans view
status: stable
groma:
  id: scans-view
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/ScansView.vue
  technology: Vue
description: History of scans and the saves they changed
---

The Scans tab: each scan with its trigger and duration, and the saves added, changed or removed.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ScansView.vue](../../../../../../frontend/src/components/ScansView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Lists scans | TypeScript |
| [frontend/src/components/ScansView.vue](../../../../../../frontend/src/components/ScansView.vue) | [frontend/src/components/HistoryPager.vue](../../../../../../frontend/src/components/HistoryPager.vue) | Pages the history | Vue |
