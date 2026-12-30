---
type: C4 Component
title: Overlay page
status: stable
groma:
  id: overlay-page
  parent: overlay
  code:
    - scanner: vue
      file: frontend/src/components/overlay/OverlayApp.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayStage.vue
    - scanner: typescript
      file: frontend/src/overlay.ts
    - scanner: vue
      file: frontend/src/overlay.ts
    - scanner: typescript
      file: frontend/src/overlayViews.ts
    - scanner: vue
      file: frontend/src/overlayViews.ts
    - scanner: typescript
      file: frontend/src/overlayFakeShell.ts
    - scanner: vue
      file: frontend/src/overlayFakeShell.ts
  technology: Vue
description: 'Root of the page of the overlay: each window shows the view of its address'
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/overlay/OverlayApp.vue](../../../../../../frontend/src/components/overlay/OverlayApp.vue) | [frontend/src/components/overlay/OverlayPanel.vue](../../../../../../frontend/src/components/overlay/OverlayPanel.vue) | Shows the band and the search | Vue |
| [frontend/src/components/overlay/OverlayApp.vue](../../../../../../frontend/src/components/overlay/OverlayApp.vue) | [frontend/src/components/overlay/OverlayCard.vue](../../../../../../frontend/src/components/overlay/OverlayCard.vue) | Shows an item card | Vue |
| [frontend/src/components/overlay/OverlayApp.vue](../../../../../../frontend/src/components/overlay/OverlayApp.vue) | [frontend/src/components/overlay/OverlaySettings.vue](../../../../../../frontend/src/components/overlay/OverlaySettings.vue) | Shows the settings | Vue |
| [frontend/src/components/overlay/OverlayApp.vue](../../../../../../frontend/src/components/overlay/OverlayApp.vue) | [frontend/src/overlayShell.ts](../../../../../../frontend/src/overlayShell.ts) | Listens to its window | TypeScript |
| [frontend/src/components/overlay/OverlayApp.vue](../../../../../../frontend/src/components/overlay/OverlayApp.vue) | [frontend/src/statusPolling.ts](../../../../../../frontend/src/statusPolling.ts) | Polls the status | TypeScript |
