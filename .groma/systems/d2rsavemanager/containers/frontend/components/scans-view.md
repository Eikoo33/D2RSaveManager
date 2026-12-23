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
    - scanner: vue
      file: frontend/src/components/ScanHistory.vue
    - scanner: typescript
      file: frontend/src/scans.ts
    - scanner: vue
      file: frontend/src/scans.ts
    - scanner: vue
      file: frontend/src/components/ScanSettings.vue
    - scanner: vue
      file: frontend/src/components/ScanState.vue
  technology: Vue
description: History of scans and the saves they changed
---

The Scans tab: the state of the last scan with the button to scan now, the scan schedule settings, and the history, each scan with its trigger and duration and the saves added, changed or removed. A box above the history hides the unchanged scans; the server does the filtering, the box is remembered in the browser, and the state block keeps showing the real last scan.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ScansView.vue](../../../../../../frontend/src/components/ScansView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Lists scans | TypeScript |
| [frontend/src/components/ScansView.vue](../../../../../../frontend/src/components/ScansView.vue) | [frontend/src/components/HistoryPager.vue](../../../../../../frontend/src/components/HistoryPager.vue) | Pages the history | Vue |
