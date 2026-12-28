---
type: C4 Component
title: Order of the answers
status: stable
groma:
  id: answerorder
  parent: d2rsavemanager
  code:
    - scanner: typescript
      file: frontend/src/answerOrder.ts
      symbol: createAnswerOrder
    - scanner: vue
      file: frontend/src/answerOrder.ts
  technology: TypeScript
description: Drops the answer of an older request that arrives after a newer one
---
