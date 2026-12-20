---
type: C4 Component
title: Settings dialog
status: stable
groma:
  id: settings-dialog
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/SettingsDialog.vue
    - scanner: vue
      file: frontend/src/components/LogPanel.vue
  technology: Vue
description: Edits the application settings
---

Folders, languages, mule pattern, scan schedule, display of miscellaneous items; sends the changes to the settings route.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/SettingsDialog.vue](../../../../../../frontend/src/components/SettingsDialog.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Saves the settings | TypeScript |
| [frontend/src/components/SettingsDialog.vue](../../../../../../frontend/src/components/SettingsDialog.vue) | [frontend/src/components/DataPanel.vue](../../../../../../frontend/src/components/DataPanel.vue) | Shows the Data tab | Vue |
