---
type: C4 Component
title: Overlay window bridge
status: stable
groma:
  id: overlay-window-bridge
  parent: overlay
  code:
    - scanner: typescript
      file: frontend/src/overlayShell.ts
    - scanner: vue
      file: frontend/src/overlayShell.ts
    - scanner: typescript
      file: frontend/src/overlayOrders.ts
    - scanner: vue
      file: frontend/src/overlayOrders.ts
  technology: Vue
description: The messages between a page of the overlay and its native window
---
