---
type: C4 Container
title: Overlay interface
status: stable
groma:
  id: overlay
  parent: d2rsavemanager
  technology: Vue 3.5, TypeScript, Vite
description: The page shown in the windows of the overlay, above the game
---

A second Vue page, `overlay.html`, with its own Vite build into the same folder as the web interface, and served by the backend. Each window of the overlay shows one view of it: the band, the search panel, the settings or the card of an item. It reads the REST API of the backend and exchanges messages with its native window. It shares the item card, the texts and the API client of the web interface.
