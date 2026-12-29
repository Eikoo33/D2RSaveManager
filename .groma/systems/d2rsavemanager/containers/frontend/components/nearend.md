---
type: C4 Component
title: NearEnd
status: stable
groma:
  id: nearend
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/nearEnd.ts
      symbol: useNearEnd
    - scanner: vue
      file: frontend/src/nearEnd.ts
description: Loads the next rows of a list a little before the user reaches its end.
---
