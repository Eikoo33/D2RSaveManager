---
type: C4 Component
title: Data tab
status: stable
groma:
  id: data-tab
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/dataImport.ts
      symbol: importData
    - scanner: vue
      file: frontend/src/dataImport.ts
    - scanner: vue
      file: frontend/src/components/settings/DataPanel.vue
    - scanner: vue
      file: frontend/src/components/settings/DataImportDialog.vue
    - scanner: vue
      file: frontend/src/components/settings/ImportRule.vue
  technology: Vue 3, TypeScript
description: 'The Data tab of the settings: export and import of the data folder'
---

Lets the user export the data of the application as a zip, and import such a zip: a dialog shows what the file holds and what it replaces before the user confirms. dataImport.ts reads the answer of the check and builds the summary.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/DataPanel.vue](../../../../../../frontend/src/components/DataPanel.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Exports and imports the data | REST |
| [frontend/src/components/settings/DataPanel.vue](../../../../../../frontend/src/components/settings/DataPanel.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Exports and imports the data | REST |
