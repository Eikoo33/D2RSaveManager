---
type: C4 Component
title: FloatingCards
status: stable
groma:
  id: floatingcards
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/floatingCards.ts
    - scanner: vue
      file: frontend/src/floatingCards.ts
---

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/floatingCards.ts](../../../../../../frontend/src/floatingCards.ts) | [frontend/src/hoverCards.ts](../../../../../../frontend/src/hoverCards.ts) | Invokes supplied callbacks: anchor, opener | typescript |
| [frontend/src/floatingCards.ts](../../../../../../frontend/src/floatingCards.ts) | [frontend/src/sheetCards.ts](../../../../../../frontend/src/sheetCards.ts) | Invokes supplied callbacks: anchor, bar, opener, origin | typescript |
