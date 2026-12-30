---
type: C4 Component
title: Settings dialog
status: stable
groma:
  id: settings-dialog
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/config.ts
    - scanner: vue
      file: frontend/src/config.ts
    - scanner: vue
      file: frontend/src/components/settings/SettingsDialog.vue
    - scanner: vue
      file: frontend/src/components/settings/LogPanel.vue
    - scanner: vue
      file: frontend/src/components/settings/LogList.vue
  technology: Vue
description: Edits the application settings
---

Folders, languages, mule pattern, scan schedule, display of miscellaneous items; sends the changes to the settings route. The config module reads the settings and the backup settings once and replaces them with the answer of each save, for every view. When the saves folder is given at the start of the application, its field is shown greyed with a hint and is never sent.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/SettingsDialog.vue](../../../../../../frontend/src/components/SettingsDialog.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Saves the settings | TypeScript |
| [frontend/src/components/SettingsDialog.vue](../../../../../../frontend/src/components/SettingsDialog.vue) | [frontend/src/components/DataPanel.vue](../../../../../../frontend/src/components/DataPanel.vue) | Shows the Data tab | Vue |
| [frontend/src/components/settings/SettingsDialog.vue](../../../../../../frontend/src/components/settings/SettingsDialog.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Saves the settings | TypeScript |
| [frontend/src/components/settings/SettingsDialog.vue](../../../../../../frontend/src/components/settings/SettingsDialog.vue) | [frontend/src/components/settings/DataPanel.vue](../../../../../../frontend/src/components/settings/DataPanel.vue) | Shows the Data tab | Vue |
