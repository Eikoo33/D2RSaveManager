---
type: C4 Component
title: ComparedCards
status: stable
groma:
  id: comparedcards
  parent: d2rsavemanager
  code:
    - scanner: vue
      file: frontend/src/components/common/item-card/ComparedCards.vue
description: Draws two cards side by side, with their matching parts at the same height, or one under the other when there is no room
---

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/common/item-card/ComparedCards.vue](../../../../frontend/src/components/common/item-card/ComparedCards.vue) | [frontend/src/draggableCard.ts](../../../../frontend/src/draggableCard.ts) | Invokes supplied callback: press | vue |
