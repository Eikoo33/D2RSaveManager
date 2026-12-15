---
type: C4 Container
title: Web interface
status: stable
groma:
  id: frontend
  parent: d2rsavemanager
  technology: Vue 3.5, TypeScript, Vite
description: Single-page interface the player uses in the browser
---

A Vue single-page application, compiled by Vite and served by the backend at its root. It talks only to the REST API: it polls `/api/status` (every 10 s, every 2 s while the game runs) and reloads its views when the snapshot revision changes. Its texts exist in English and French; the item language can differ from the interface language. Tabs: Characters (cards, folders, character and stash sheets), Items (search), Transfer (item move), Backups and Scans.
