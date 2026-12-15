---
type: Groma Flow
title: Move an item between saves
groma:
  id: move-an-item-between-saves
---

From the Transfer tab, the player picks items and a destination; the backend previews the move, then executes it: it reads the saves again, checks the place, grafts the item bytes and replaces the files together. Refused while the game runs.

## Steps

| From | To | Action |
| --- | --- | --- |
| [Player](../actors/player.md "player") | [App shell and dialogs](../systems/d2rsavemanager/containers/frontend/components/app-shell.md "app-shell") | Opens the Transfer tab |
| [App shell and dialogs](../systems/d2rsavemanager/containers/frontend/components/app-shell.md "app-shell") | [Item move interface](../systems/d2rsavemanager/containers/frontend/components/item-move-ui.md "item-move-ui") | Shows the move view |
| [Item move interface](../systems/d2rsavemanager/containers/frontend/components/item-move-ui.md "item-move-ui") | [API client](../systems/d2rsavemanager/containers/frontend/components/api-client.md "api-client") | Previews, then moves |
| [API client](../systems/d2rsavemanager/containers/frontend/components/api-client.md "api-client") | [REST API router](../systems/d2rsavemanager/containers/backend/components/rest-api.md "rest-api") | POST /api/items/move/preview, /api/items/move |
| [REST API router](../systems/d2rsavemanager/containers/backend/components/rest-api.md "rest-api") | [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | Runs the move |
| [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | [Saves write lock](../systems/d2rsavemanager/containers/backend/components/saves-write-lock.md "saves-write-lock") | Takes the write lock |
| [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | [Item move](../systems/d2rsavemanager/containers/backend/components/item-move.md "item-move") | Previews and executes |
| [Item move](../systems/d2rsavemanager/containers/backend/components/item-move.md "item-move") | [Item placement rules](../systems/d2rsavemanager/containers/backend/components/placement-rules.md "placement-rules") | Checks the destination |
| [Item move](../systems/d2rsavemanager/containers/backend/components/item-move.md "item-move") | [Item byte graft](../systems/d2rsavemanager/containers/backend/components/item-graft.md "item-graft") | Grafts the item bytes |
| [Item move](../systems/d2rsavemanager/containers/backend/components/item-move.md "item-move") | [Save store ports](../systems/d2rsavemanager/containers/backend/components/save-store-ports.md "save-store-ports") | Replaces the save files |
