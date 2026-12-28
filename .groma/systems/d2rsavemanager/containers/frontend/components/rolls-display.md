---
type: C4 Component
title: Rolls display
status: stable
groma:
  id: rolls-display
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/common/item-card/RollsList.vue
    - scanner: vue
      file: frontend/src/components/common/item-card/RollsPanel.vue
    - scanner: typescript
      file: frontend/src/rolls.ts
    - scanner: vue
      file: frontend/src/rolls.ts
  technology: Vue
description: 'The rolls of an item on its card: value, range and place in the range'
---
