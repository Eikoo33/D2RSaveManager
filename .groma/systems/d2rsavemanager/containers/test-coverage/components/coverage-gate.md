---
type: C4 Component
title: Coverage gate
status: stable
groma:
  id: coverage-gate
  parent: test-coverage
  code:
    - scanner: javascript
      file: frontend/scripts/coverage-gate.mjs
    - scanner: vue
      file: frontend/scripts/coverage-gate.mjs
---
