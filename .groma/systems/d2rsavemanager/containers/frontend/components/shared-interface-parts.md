---
type: C4 Component
title: Shared interface parts
status: stable
groma:
  id: shared-interface-parts
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/PopWindow.vue
    - scanner: vue
      file: frontend/src/components/ViewSelector.vue
    - scanner: vue
      file: frontend/src/components/CardTools.vue
    - scanner: vue
      file: frontend/src/components/SlottedText.vue
    - scanner: vue
      file: frontend/src/components/LegendRow.vue
    - scanner: vue
      file: frontend/src/components/ExternalIcon.vue
    - scanner: vue
      file: frontend/src/components/BinIcon.vue
    - scanner: typescript
      file: frontend/src/focusTrap.ts
      symbol: trapFocus
    - scanner: vue
      file: frontend/src/focusTrap.ts
    - scanner: typescript
      file: frontend/src/escape.ts
    - scanner: vue
      file: frontend/src/escape.ts
    - scanner: typescript
      file: frontend/src/links.ts
    - scanner: vue
      file: frontend/src/links.ts
    - scanner: typescript
      file: frontend/src/refusal.ts
      symbol: keepRefusal
    - scanner: vue
      file: frontend/src/refusal.ts
    - scanner: typescript
      file: frontend/src/wholeRows.ts
      symbol: useWholeRows
    - scanner: vue
      file: frontend/src/wholeRows.ts
  technology: Vue 3, TypeScript
description: 'Small building blocks that several screens share: the window over a page, joined view buttons, card tools, legend rows and icons'
---

Pieces of interface without a domain of their own, used by the tabs, the sheets and the dialogs. PopWindow is the window that opens over a page, with its veil, its title strip and its foot; the focus trap keeps the keyboard inside it, and the escape module tells which window or floating card the Escape key closes first. ViewSelector is the row of joined buttons that chooses one view among a few. CardTools holds the fold, pin and close buttons of a card. SlottedText puts links or bold words inside a translated sentence. LegendRow, the external-link and bin icons are small drawings reused as they are. The module of refusals keeps the message of a refused action in the window that ran it, wholeRows tells how many rows a list shows whole, and links holds the addresses of the public repository.

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/PopWindow.vue](../../../../../../frontend/src/components/PopWindow.vue) | [frontend/src/components/DialogHost.vue](../../../../../../frontend/src/components/DialogHost.vue) | Invokes supplied callback: close | vue |
| [frontend/src/components/PopWindow.vue](../../../../../../frontend/src/components/PopWindow.vue) | [frontend/src/components/SettingsDialog.vue](../../../../../../frontend/src/components/SettingsDialog.vue) | Invokes supplied callback: close | vue |
