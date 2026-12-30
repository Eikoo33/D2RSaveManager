---
type: C4 Component
title: Spare copies on the front end
status: stable
groma:
  id: sparecopies
  parent: d2rsavemanager
  code:
    - scanner: typescript
      file: frontend/src/spareCopies.ts
    - scanner: vue
      file: frontend/src/spareCopies.ts
  technology: TypeScript
description: Reads the two lists while a view shows them, gives the values that differ, and puts all the spare copies in the buffer
---
