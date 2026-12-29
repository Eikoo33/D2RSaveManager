---
type: C4 Component
title: Last input
status: stable
groma:
  id: lastinput
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/lastInput.ts
      symbol: followLastInput
    - scanner: vue
      file: frontend/src/lastInput.ts
description: Remembers whether the last action came from the mouse or from the keyboard, so that a checkbox reached with the Tab key stays visible.
---
