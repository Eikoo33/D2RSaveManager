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
