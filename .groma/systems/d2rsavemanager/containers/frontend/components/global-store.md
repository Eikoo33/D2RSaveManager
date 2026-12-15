---
type: C4 Component
title: Global store
status: stable
groma:
  id: global-store
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/store.ts
    - scanner: vue
      file: frontend/src/store.ts
  technology: TypeScript, Vue reactivity
description: 'Shared state: status, revision, toasts, navigation, mules'
---

Holds the status and its revision, the toasts, the navigation to an owner's sheet, and the mule rule (`isMule`) built from the setting.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/store.ts](../../../../../../frontend/src/store.ts) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Polls the status | TypeScript |
