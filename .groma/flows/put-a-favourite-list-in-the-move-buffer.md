---
type: Groma Flow
title: Put favourites in the move buffer
groma:
  id: put-a-favourite-list-in-the-move-buffer
---

From the favourites panel under the move buffer (Transfer tab, Move sub-tab), the player chooses a list, ticks some of its items and puts them in the buffer. The Favourites sub-tab does the same. The backend reads the lists through the last scan, takes the first copy of each ticked entry and adds those items to the buffer after the ones it holds. A ticked entry without a copy is reported as not found. No save is written, so this works while the game runs.

## Steps

| From | To | Action |
| --- | --- | --- |
| [Player](../actors/player.md "player") | [App shell and dialogs](../systems/d2rsavemanager/containers/frontend/components/app-shell.md "app-shell") | Opens the Transfer tab |
| [App shell and dialogs](../systems/d2rsavemanager/containers/frontend/components/app-shell.md "app-shell") | [Item move interface](../systems/d2rsavemanager/containers/frontend/components/item-move-ui.md "item-move-ui") | Shows the Move sub-tab |
| [Item move interface](../systems/d2rsavemanager/containers/frontend/components/item-move-ui.md "item-move-ui") | [Favourites interface](../systems/d2rsavemanager/containers/frontend/components/favourites-ui.md "favourites-ui") | Shows the favourites panel |
| [Favourites interface](../systems/d2rsavemanager/containers/frontend/components/favourites-ui.md "favourites-ui") | [API client](../systems/d2rsavemanager/containers/frontend/components/api-client.md "api-client") | Puts the ticked items in the buffer |
| [API client](../systems/d2rsavemanager/containers/frontend/components/api-client.md "api-client") | [REST API router](../systems/d2rsavemanager/containers/backend/components/rest-api.md "rest-api") | POST /api/favourites/{name}/buffer, with the ids of the ticked entries |
| [REST API router](../systems/d2rsavemanager/containers/backend/components/rest-api.md "rest-api") | [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | Calls the favourites commands |
| [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | [Favourite lists](../systems/d2rsavemanager/containers/backend/components/favourites.md "favourites") | Reads the list, picks the first copy of each ticked entry |
| [Application facade and inbound ports](../systems/d2rsavemanager/containers/backend/components/application-facade.md "application-facade") | [Move buffer](../systems/d2rsavemanager/containers/backend/components/move-buffer.md "move-buffer") | Adds the items |
| [Move buffer](../systems/d2rsavemanager/containers/backend/components/move-buffer.md "move-buffer") | [Data folder JSON stores](../systems/d2rsavemanager/containers/backend/components/json-stores.md "json-stores") | Stores the buffer |
| [Favourites interface](../systems/d2rsavemanager/containers/frontend/components/favourites-ui.md "favourites-ui") | [Move buffer interface](../systems/d2rsavemanager/containers/frontend/components/move-buffer-ui.md "move-buffer-ui") | Shows the buffer |
