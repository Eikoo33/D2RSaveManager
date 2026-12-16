---
type: C4 Component
title: New version banner
status: stable
groma:
  id: new-version-banner
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/UpdateBanner.vue
    - scanner: typescript
      file: frontend/src/updateCheck.ts
    - scanner: vue
      file: frontend/src/updateCheck.ts
  technology: Vue, TypeScript
description: Tells the user that a newer release is published
---

Asks the GitHub API for the latest release of the application, compares its version number with the running one (a pre-release is never newer) and shows a turquoise banner under the header with a link to the release. Dismissing it with ✕ hides that version for good, remembered in the browser.
