---
type: C4 Component
title: History pager
status: stable
groma:
  id: history-pager
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/pagedHistory.ts
      symbol: usePagedHistory
    - scanner: vue
      file: frontend/src/pagedHistory.ts
    - scanner: typescript
      file: frontend/src/polling.ts
      symbol: usePolling
    - scanner: vue
      file: frontend/src/polling.ts
    - scanner: vue
      file: frontend/src/components/common/HistoryPager.vue
  technology: Vue
description: Paging of the backup and scan histories
---

Pages a history list; shared by the Backups and Scans tabs.
