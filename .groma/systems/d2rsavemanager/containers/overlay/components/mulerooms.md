---
type: C4 Component
title: Room of the mules
status: stable
groma:
  id: mulerooms
  parent: overlay
  code:
    - scanner: typescript
      file: frontend/src/muleRooms.ts
    - scanner: vue
      file: frontend/src/muleRooms.ts
  technology: TypeScript
description: Reads the sheet of each mule of every folder, and gives the room left in it
---
