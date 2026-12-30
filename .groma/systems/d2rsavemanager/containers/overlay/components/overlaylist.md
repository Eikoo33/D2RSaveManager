---
type: C4 Component
title: Reading of a list of the overlay
status: stable
groma:
  id: overlaylist
  parent: overlay
  code:
    - scanner: typescript
      file: frontend/src/overlayList.ts
      symbol: useOverlayList
    - scanner: vue
      file: frontend/src/overlayList.ts
  technology: TypeScript
description: Reads a list again when the saves change or when the window gets the keyboard, and keeps the reason of a refused action
---
