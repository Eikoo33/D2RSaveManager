---
type: Groma Flow
title: Search an item from the overlay
groma:
  id: search-an-item-from-the-overlay
---

The player opens the overlay above the game, types a text and chooses an item. The search finds the items of the saves and the entries of the catalogue. The card of the chosen item opens in its own window, beside the panel.

## Steps

| From | To | Action |
| --- | --- | --- |
| [Player](../actors/player.md "player") | [Overlay windows](../systems/d2rsavemanager/containers/d2r-overlay/components/overlay-windows.md "overlay-windows") | Presses the shortcut above the game |
| [Overlay windows](../systems/d2rsavemanager/containers/d2r-overlay/components/overlay-windows.md "overlay-windows") | [Overlay rules](../systems/d2rsavemanager/containers/d2r-overlay/components/overlay-rules.md "overlay-rules") | Asks what the shortcut does |
| [Overlay windows](../systems/d2rsavemanager/containers/d2r-overlay/components/overlay-windows.md "overlay-windows") | [Overlay window bridge](../systems/d2rsavemanager/containers/overlay/components/overlay-window-bridge.md "overlay-window-bridge") | Tells the page that the panel is open |
| [Overlay search panel](../systems/d2rsavemanager/containers/overlay/components/overlay-search-panel.md "overlay-search-panel") | [API client](../systems/d2rsavemanager/containers/frontend/components/api-client.md "api-client") | Searches the typed text |
| [API client](../systems/d2rsavemanager/containers/frontend/components/api-client.md "api-client") | [REST API router](../systems/d2rsavemanager/containers/backend/components/rest-api.md "rest-api") | GET /api/items and /api/catalogue |
| [REST API router](../systems/d2rsavemanager/containers/backend/components/rest-api.md "rest-api") | [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | Asks for the matches |
| [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | [Reads and item search](../systems/d2rsavemanager/containers/backend/components/reads-and-search.md "reads-and-search") | Finds the items in the snapshot |
| [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | [Collection tracking](../systems/d2rsavemanager/containers/backend/components/collection.md "collection") | Finds the catalogue entries |
| [Overlay search panel](../systems/d2rsavemanager/containers/overlay/components/overlay-search-panel.md "overlay-search-panel") | [Overlay window bridge](../systems/d2rsavemanager/containers/overlay/components/overlay-window-bridge.md "overlay-window-bridge") | Asks for the card of the chosen item |
| [Overlay window bridge](../systems/d2rsavemanager/containers/overlay/components/overlay-window-bridge.md "overlay-window-bridge") | [Overlay windows](../systems/d2rsavemanager/containers/d2r-overlay/components/overlay-windows.md "overlay-windows") | Sends the message openCard |
| [Overlay windows](../systems/d2rsavemanager/containers/d2r-overlay/components/overlay-windows.md "overlay-windows") | [Overlay rules](../systems/d2rsavemanager/containers/d2r-overlay/components/overlay-rules.md "overlay-rules") | Asks where the card goes |
| [Overlay windows](../systems/d2rsavemanager/containers/d2r-overlay/components/overlay-windows.md "overlay-windows") | [Web server](../systems/d2rsavemanager/containers/backend/components/web-server.md "web-server") | Loads the page of the card |
| [Overlay page](../systems/d2rsavemanager/containers/overlay/components/overlay-page.md "overlay-page") | [Overlay item card](../systems/d2rsavemanager/containers/overlay/components/overlay-item-card.md "overlay-item-card") | Shows the view of the card |
| [Overlay item card](../systems/d2rsavemanager/containers/overlay/components/overlay-item-card.md "overlay-item-card") | [API client](../systems/d2rsavemanager/containers/frontend/components/api-client.md "api-client") | Reads the copies of the item |
| [Overlay item card](../systems/d2rsavemanager/containers/overlay/components/overlay-item-card.md "overlay-item-card") | [Item display](../systems/d2rsavemanager/containers/frontend/components/item-display.md "item-display") | Shows the text of the item |
