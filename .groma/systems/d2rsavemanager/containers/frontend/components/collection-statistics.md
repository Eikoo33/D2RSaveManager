---
type: C4 Component
title: Collection statistics
status: stable
groma:
  id: collection-statistics
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/CollectionStats.vue
    - scanner: vue
      file: frontend/src/components/CollectionBar.vue
    - scanner: vue
      file: frontend/src/components/CollectionProgressChart.vue
    - scanner: typescript
      file: frontend/src/collectionChart.ts
    - scanner: vue
      file: frontend/src/collectionChart.ts
  technology: Vue, SVG
description: Percentages found, last finds and progress over time
---

Three panels above the wall: the number and percentage of entries found, for the whole collection and for each category, as bars; the most recent finds with their date, origin and what dropped them; and the progress chart, the number of entries found over time against the number to find, whose geometry is computed apart from its drawing.
