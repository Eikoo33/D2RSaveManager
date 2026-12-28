---
type: C4 Component
title: Overlay surfaces
status: stable
groma:
  id: overlay-surfaces
  parent: overlay
  code:
    - scanner: vue
      file: frontend/src/components/overlay/OverlaySurface.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayButton.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayTexture.vue
    - scanner: typescript
      file: frontend/src/overlayHeight.ts
      symbol: usePostedHeight
    - scanner: vue
      file: frontend/src/overlayHeight.ts
    - scanner: typescript
      file: frontend/src/overlayOpacity.ts
      symbol: applyOverlayOpacity
    - scanner: vue
      file: frontend/src/overlayOpacity.ts
  technology: Vue
description: The frame, the buttons, the background, the height and the opacity shared by the surfaces of the overlay
---
