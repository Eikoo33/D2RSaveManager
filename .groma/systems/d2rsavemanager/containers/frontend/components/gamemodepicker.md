---
type: C4 Component
title: Game mode
status: stable
groma:
  id: gamemodepicker
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/gameMode.ts
    - scanner: vue
      file: frontend/src/gameMode.ts
    - scanner: vue
      file: frontend/src/components/shell/GameModePicker.vue
description: 'The game mode shown: its picker in the header and the texts of a mode without saves'
---

Shows and switches the game mode (kind of game, softcore or hardcore).

- `GameModePicker.vue`: the two selectors of the header and the Switch button; it saves the mode through the settings, follows the mode the status answers and tells the user when another mode than the one asked is shown.
- `gameMode.ts`: `modeName` (the name of a mode in the interface language), `sameMode` and `noSaveInMode`, the sentence the tabs show when the mode shown has no save.
