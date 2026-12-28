---
type: C4 Component
title: Overlay settings
status: stable
groma:
  id: overlay-settings-panel
  parent: overlay
  code:
    - scanner: vue
      file: frontend/src/components/overlay/OverlaySettings.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayShortcut.vue
    - scanner: typescript
      file: frontend/src/overlayShortcut.ts
    - scanner: vue
      file: frontend/src/overlayShortcut.ts
  technology: Vue
description: The settings of the overlay, its shortcut included, in the place of the search
---
