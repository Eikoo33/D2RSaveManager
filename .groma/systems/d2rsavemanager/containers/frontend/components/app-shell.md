---
type: C4 Component
title: App shell and dialogs
status: stable
groma:
  id: app-shell
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/App.vue
    - scanner: typescript
      file: frontend/src/main.ts
    - scanner: vue
      file: frontend/src/main.ts
    - scanner: typescript
      file: frontend/src/dialogs.ts
    - scanner: vue
      file: frontend/src/dialogs.ts
    - scanner: typescript
      file: frontend/src/dropdown.ts
      symbol: useDropdown
    - scanner: vue
      file: frontend/src/dropdown.ts
    - scanner: vue
      file: frontend/src/components/common/DialogHost.vue
    - scanner: typescript
      file: frontend/src/onDemand.ts
      symbol: onDemand
    - scanner: vue
      file: frontend/src/onDemand.ts
    - scanner: typescript
      file: frontend/src/views.ts
      symbol: views
    - scanner: vue
      file: frontend/src/views.ts
    - scanner: vue
      file: frontend/src/components/common/ViewFailed.vue
    - scanner: vue
      file: frontend/src/components/common/ViewLoading.vue
    - scanner: vue
      file: frontend/src/components/shell/AboutDialog.vue
    - scanner: typescript
      file: frontend/src/statusPolling.ts
      symbol: useStatusPolling
    - scanner: vue
      file: frontend/src/statusPolling.ts
  technology: Vue, TypeScript
description: Header, tabs, status polling and the dialog host
---

Mounts the application, shows the header with its tabs, the status and the buttons (rescan, user guide, settings, about), polls the status and reloads the views when the revision changes, and hosts the confirmation and message dialogs the views open.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/CharactersView.vue](../../../../../../frontend/src/components/CharactersView.vue) | Shows the Characters tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | Shows the Items tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/MoveView.vue](../../../../../../frontend/src/components/MoveView.vue) | Shows the Transfer tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/BackupView.vue](../../../../../../frontend/src/components/BackupView.vue) | Shows the Backups tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/ScansView.vue](../../../../../../frontend/src/components/ScansView.vue) | Shows the Scans tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/SettingsDialog.vue](../../../../../../frontend/src/components/SettingsDialog.vue) | Opens the settings | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/store.ts](../../../../../../frontend/src/store.ts) | Refreshes the status | Vue reactivity |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/i18n.ts](../../../../../../frontend/src/i18n.ts) | Translates the interface | TypeScript |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/TransferView.vue](../../../../../../frontend/src/components/TransferView.vue) | Shows the Transfer tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/CollectionView.vue](../../../../../../frontend/src/components/CollectionView.vue) | Shows the Collection tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/characters/CharactersView.vue](../../../../../../frontend/src/components/characters/CharactersView.vue) | Shows the Characters tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/items/ItemsView.vue](../../../../../../frontend/src/components/items/ItemsView.vue) | Shows the Items tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/transfer/move/MoveView.vue](../../../../../../frontend/src/components/transfer/move/MoveView.vue) | Shows the Transfer tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/backups/BackupView.vue](../../../../../../frontend/src/components/backups/BackupView.vue) | Shows the Backups tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/scans/ScansView.vue](../../../../../../frontend/src/components/scans/ScansView.vue) | Shows the Scans tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/settings/SettingsDialog.vue](../../../../../../frontend/src/components/settings/SettingsDialog.vue) | Opens the settings | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/transfer/TransferView.vue](../../../../../../frontend/src/components/transfer/TransferView.vue) | Shows the Transfer tab | Vue |
| [frontend/src/App.vue](../../../../../../frontend/src/App.vue) | [frontend/src/components/collection/CollectionView.vue](../../../../../../frontend/src/components/collection/CollectionView.vue) | Shows the Collection tab | Vue |
